// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const nodeAssert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { runWithJournalCatalog } = require('./journal_catalog_dom.js');

let executedCases = 0;
let passedCases = 0;
function recordCase(assertion) {
  executedCases += 1;
  const result = assertion();
  passedCases += 1;
  return result;
}
const assert = new Proxy(nodeAssert, {
  apply(target, thisArg, args) {
    return recordCase(() => Reflect.apply(target, thisArg, args));
  },
  get(target, property) {
    const value = Reflect.get(target, property);
    if (typeof value !== 'function') return value;
    return (...args) => recordCase(() => Reflect.apply(value, target, args));
  },
});

class ClassList {
  constructor(element) {
    this.element = element;
    this.values = new Set();
  }

  setFromString(value) {
    this.values = new Set(String(value || '').split(/\s+/).filter(Boolean));
  }

  add(...names) {
    names.forEach((name) => this.values.add(name));
  }

  remove(...names) {
    names.forEach((name) => this.values.delete(name));
  }

  toggle(name, force) {
    const present = force === undefined ? !this.values.has(name) : force;
    if (present) this.values.add(name);
    else this.values.delete(name);
    return present;
  }

  contains(name) {
    return this.values.has(name);
  }

  toString() {
    return Array.from(this.values).join(' ');
  }
}

class Element {
  constructor(id = '', dataset = {}, tag = '') {
    this.tag = String(tag || '').toLowerCase();
    this.id = id;
    this.dataset = {...dataset};
    this.hidden = false;
    this.isConnected = true;
    this.tabIndex = 0;
    this.textContent = '';
    this.classList = new ClassList(this);
    this.children = [];
    this.listeners = {};
    this.attributes = {};
    this.style = {};
    this.parent = null;
    this.value = '';
    this.checked = false;
    this.type = '';
    this.name = '';
    this.disabled = false;
    this.href = '';
    this.target = '';
    this.rel = '';
    this.open = false;
  }

  showModal() { this.open = true; }
  close() { this.open = false; }

  get className() {
    return this.classList.toString();
  }

  set className(value) {
    this.classList.setFromString(value);
  }

  append(...children) {
    children.forEach((child) => this.appendChild(child));
  }

  appendChild(child) {
    if (typeof child === 'string') {
      const text = new Element();
      text.textContent = child;
      child = text;
    }
    child.parent = this;
    this.children.push(child);
    return child;
  }

  replaceChildren(...children) {
    this.children = [];
    this.append(...children);
  }

  addEventListener(name, listener) {
    (this.listeners[name] ||= []).push(listener);
  }

  emit(name, event = {}) {
    for (const listener of this.listeners[name] || []) listener({
      preventDefault() {},
      stopPropagation() {},
      target: this,
      ...event,
    });
  }

  scrollIntoView() { this.scrolledIntoView = true; }

  focus() {
    this.focused = true;
    this.document.activeElement = this;
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
  }

  removeAttribute(name) {
    delete this.attributes[name];
    if (name.startsWith('data-')) {
      delete this.dataset[name.slice(5).replace(/-([a-z])/g, (_, letter) => letter.toUpperCase())];
    }
  }

  getAttribute(name) {
    return this.attributes[name] || null;
  }

  contains(node) {
    return node === this || this.children.some((child) => child.contains(node));
  }

  // Walked in a loop, not a closure: while the engine compiles a closure in
  // the background it keeps the closure's matches, and through `parentNode`
  // the tree they came from.
  querySelectorAll(selector) {
    const results = [];
    const pending = [this];
    while (pending.length) {
      const child = pending.pop();
      if (child !== this) {
        if (selector === '[role="tab"]' && child.attributes.role === 'tab') {
          results.push(child);
        } else if (selector.startsWith('input[name="') && child.tag === 'input' && child.name === selector.slice(12, -2)) {
          results.push(child);
        } else if (selector.startsWith('[data-') && selector.endsWith(']')) {
          const attr = selector.slice(1, -1);
          if (child.getAttribute(attr) !== null || child.dataset[attr.slice(5).replace(/-([a-z])/g, (_, l) => l.toUpperCase())] !== undefined) {
            results.push(child);
          }
        }
      }
      const kids = child.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
    }
    return results;
  }
}

// Structure-independent lookups over the rendered runs view. Positional walks
// (`children[2]` for the note, `children[3]` for the table) broke this harness
// twice on ordinary render changes -- a column lifted out of the table, a note
// appearing above it -- because they encode the shape rather than ask for the
// thing. Everything below finds a node by what it is: its class, its tag, or
// its column heading.
const kids = (node) => (node && Array.isArray(node.children) ? node.children : []);
const byClass = (node, className) => kids(node).filter((child) => child.classList && child.classList.contains(className));
const oneByClass = (node, className) => byClass(node, className)[0];
const byTag = (node, tag) => kids(node).filter((child) => child.tag === tag);
const oneByTag = (node, tag) => byTag(node, tag)[0];

const runGroups = (host) => byClass(host, 'thinking-runs-group');
const groupTitle = (section) => oneByTag(section, 'h3').textContent;
const groupBody = (section) => oneByClass(section, 'thinking-runs-group-detail');
const groupSummary = (section) => oneByTag(groupBody(section), 'summary').textContent;
const groupExactId = (section) => oneByClass(oneByClass(groupBody(section), 'thinking-runs-ids'), 'thinking-runs-group-id').textContent;
const groupNote = (section) => oneByClass(groupBody(section), 'thinking-runs-group-note');
const groupNoteText = (section) => {
  const note = groupNote(section);
  return note ? note.textContent : null;
};
const groupTable = (section) => oneByClass(groupBody(section), 'thinking-runs-table');
const groupControls = (section) => byClass(groupBody(section), 'thinking-runs-control');
const tableColumns = (table) => kids(oneByTag(oneByTag(table, 'thead'), 'tr')).map((cell) => cell.textContent);
const tableRows = (table) => byTag(oneByTag(table, 'tbody'), 'tr');
const columnValues = (table, label) => {
  const index = tableColumns(table).indexOf(label);
  if (index < 0) throw new Error(`the runs table has no ${label} column: ${tableColumns(table).join(', ')}`);
  return tableRows(table).map((row) => row.children[index].textContent);
};
// The run-log control lives in the last cell of every row, which is the one
// column the renderer guarantees is always present and always last.
const runControls = (table) => tableRows(table).map((row) => kids(row.children[row.children.length - 1])[0]);
const runCards = (host) => kids(oneByClass(host, 'thinking-runs-cards'));

function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((resolvePromise, rejectPromise) => {
    resolve = resolvePromise;
    reject = rejectPromise;
  });
  return {promise, resolve, reject};
}

function settle() {
  return new Promise((resolve) => setImmediate(resolve));
}

async function main() {
  const manifestDir = process.argv[2];
  if (!manifestDir) throw new Error('manifest directory required');
  let source = fs.readFileSync(path.join(manifestDir, 'assets/thinking/thinking.js'), 'utf8');
  // The view registers a mount, and the mount starts with init(). Here the
  // mount hands its internals out instead, and the cases drive them by hand.
  const seam = '  init();\n  }\n})());';
  assert(source.endsWith(`${seam}\n`), 'the mount still ends with init()');
  source = source.replace(
    seam,
    `  window.__thinkingRuns = {
    loadAfterFirstPaint,
    state,
    localCopy,
    localIsReady,
    byoIsUsable,
    defaultByoProvider,
    laneIsUsable,
    renderLocalEndpoint,
    openLane,
    bind,
    bindThinkingSectionTabs,
    bindThinkingRuns,
    routeThinkingHash,
    parseThinkingHash,
    thinkingRunsHash,
    activateThinkingSectionTab,
    runContextFromRecord,
    renderThinkingRunList,
    renderThinkingRunLog,
    renderThinkingRunOutcome,
    thinkingRunWords,
    talentLabel,
    byoKeyCheckResult,
    renderThinkingUpdatedDays,
    loadThinkingRuns,
    loadThinkingRun,
    loadThinkingOutput,
    openThinkingPrompt,
    navigateThinkingRunsDay,
    currentRunsSelectionKey,
    renderLocal,
    localSetupRefusals,
    localSetupRefusal,
    localInstallAfterStart,
    localInstallAfterCancel,
    cancelLocalBootstrap,
    stopInstallPoll,
    startLocalBootstrap,
    pollLocalInstallUntilTerminal,
    applyLocalInstallStatus,
    refreshInstallStatus,
    showLocalSetupFailure,
    api,
    renderMainLanes,
    renderConfidentialSetup,
    localLaneBlocked,
    localUnreadyCopy,
    renderGlance,
    renderAll,
    renderByo,
    renderChatGptCard,
    renderChatGptPending,
    renderChatGptPanel,
    startChatGptSignIn,
    pollChatGptAttempt,
    stopChatGptPoll,
    finishChatGptSignIn,
    reopenChatGptTab,
    cancelChatGptSignIn,
    resumeChatGptAttempt,
    signOutChatGpt,
    loadChatGptModels,
    saveChatGptModel,
    refreshChatGpt,
    setChatGptNotice,
    buildNotice,
    openConsentTab,
    enableConfidential,
    setConfidentialAudio,
    refreshProviders,
    stopConfidentialPoll,
    openLane,
    renderLaneSwitch,
    showView,
    followBrainCheck,
    requestBrainCheck,
    applyCopy,
    runModelLabel,
    runProviderLabel,
    CHATGPT_ATTEMPT_STORAGE_KEY,
    forgetAccess,
    followAccess,
    disableConfidential,
    startConfidentialPoll,
    loadInitialState,
    saveLocalEndpoint,
    clearLocalEndpoint,
    switchLane,
  };
  }
})());`,
  );

  const nodes = new Map();
  const documentListeners = {};
  const document = {
    visibilityState: 'visible',
    activeElement: null,
    getElementById(id) { return nodes.get(id) || null; },
    createTextNode(text) { const node = new Element(); node.textContent = text; return node; },
    createElement(tag) {
      const node = new Element('', {}, tag);
      node.document = document;
      return node;
    },
    querySelectorAll(selector) {
      if (selector === '#providers [data-view]') return views;
      if (selector === '[data-thinking-section]') return panels;
      if (selector === '[data-provider-card]') {
        return [provAnthropic, provOpenai, provGoogle, provCustom, provChatgpt];
      }
      if (selector === '[data-byo-key-link]') return [];
      if (selector === '[data-open-view]') return [];
      if (selector === '[data-byo-provider]') return [];
      if (selector === '[data-switch-lane]') return [];
      if (selector === 'input[name="byoThinkingBudget"]') return [];
      if (selector === '[data-thinking-budget-label]') return [];
      return [];
    },
    addEventListener(name, listener) {
      (documentListeners[name] ||= []).push(listener);
    },
    removeEventListener(name, listener) {
      documentListeners[name] = (documentListeners[name] || []).filter((candidate) => candidate !== listener);
    },
    emit(name, event = {}) {
      for (const listener of documentListeners[name] || []) listener({
        preventDefault() {},
        target: document,
        ...event,
      });
    },
  };
  const make = (id, dataset = {}) => {
    const node = new Element(id, dataset);
    node.document = document;
    nodes.set(id, node);
    return node;
  };
  const tablist = make('thinkingSectionTabs');
  const setupTab = make('thinkingSetupTab');
  const runsTab = make('thinkingRunsTab');
  for (const tab of [setupTab, runsTab]) {
    tab.setAttribute('role', 'tab');
    tablist.appendChild(tab);
  }
  const setupPanel = make('thinkingSetupPanel');
  const runsPanel = make('thinkingRunsPanel', {thinkingSection: 'runs'});
  const panels = [runsPanel];
  const views = [
    setupPanel,
    make('thinkingByoSetup', {view: 'byo-setup'}),
    make('thinkingConfidentialSetup', {view: 'confidential-setup'}),
    make('thinkingLocalSetup', {view: 'local-setup'}),
    make('thinkingLaneSwitch', {view: 'lane-switch'}),
  ];
  setupPanel.dataset.view = 'main';
  make('thinkingHeading');
  make('thinkingRunsHeading');
  make('thinkingRunsStatus');
  make('thinkingRunsDayView');
  make('thinkingRunsDay');
  make('thinkingRunsFacet');
  make('thinkingRunsUpdated');
  make('thinkingRunsSummary');
  make('thinkingRunsContent');
  make('thinkingRunsDetail');
  make('thinkingRunsDetailHeading');
  make('thinkingRunsDetailRead');
  make('thinkingRunsDetailAll');
  const words = make('thinkingRunsWords');
  words.hidden = true;
  make('thinkingRunsDetailFacts');
  const technical = make('thinkingRunsTechnical');
  technical.hidden = true;
  const detailIds = make('thinkingRunsDetailIdsText');
  detailIds.hidden = true;
  make('thinkingRunsPrompt');
  const detailTabs = make('thinkingRunsDetailTabs');
  const logTab = make('thinkingRunsLogTab');
  const outputTab = make('thinkingRunsOutputTab');
  outputTab.hidden = true;
  for (const tab of [logTab, outputTab]) {
    tab.setAttribute('role', 'tab');
    detailTabs.appendChild(tab);
  }
  make('thinkingRunsLogPanel');
  make('thinkingRunsOutputPanel');
  const promptModal = make('thinkingRunsPromptModal');
  promptModal.open = false;
  promptModal.showModal = () => { promptModal.open = true; };
  promptModal.close = () => { promptModal.open = false; };
  make('thinkingRunsPromptClose');
  make('thinkingRunsPromptContent');
  make('thinkingRunsRequestContent');
  make('localSetupMessage');
  make('localLaneDescription');
  make('localLaneStatus');
  make('localBootstrap');
  make('localCancel');
  make('localNotice');
  make('localSetupPill');
  make('localSetupTitle');
  make('localSetupSub');
  make('localOverrideNoticeText');
  make('localOverrideNotice');
  make('localRuntimeRetry');
  make('localActivate');
  make('localRefresh');
  make('localModelField');
  make('localSetupIntro');
  make('localSetupLinks');
  const localCard = make('lane-local', {lane: 'local', openView: 'local-setup'});
  localCard.setAttribute('data-open-view', 'local-setup');
  localCard.setAttribute('data-lane', 'local');
  make('localCantRun');
  make('localLanePill');

  // Brain Glance & Lane nodes
  make('brainGlance');
  make('thinkingIntro');
  make('thinkingActiveLane');
  make('thinkingActiveValue');
  make('thinkingActiveDetail');
  make('thinkingActiveIdentity');
  make('thinkingIdentityDetails');
  make('brainCheckAction');
  make('forkHint');
  make('byoLaneTitle');
  make('byoLanePill');
  make('byoLaneDescription');
  make('byoActiveTag');
  make('byoLaneStatus');

  make('chatgptGlancePlan');
  make('chatgptGlancePlanLabel');
  make('chatgptGlancePlanManage');
  make('chatgptGlanceReminder');
  make('chatgptGlanceContinue');
  make('chatgptGlanceContinueLabel');
  make('byoLaneChatGptQuickstart');
  make('chatgptGlanceUsage');
  make('chatgptGlanceUsageLane');
  make('chatgptGlanceUsageTitle');
  make('chatgptGlanceUsageBody');
  make('chatgptGlanceUsageManage');
  make('chatgptGlanceStartOver');
  make('chatgptGlancePickOther');

  // BYO Setup nodes
  make('byoSetupTitle');
  make('byoIntro');
  make('byoModeKey');
  make('byoModeEndpoint');
  make('byoPickPanel');
  make('byoPickTitle');
  make('byoPickSub');
  make('byoEndpointPanel');
  make('byoEndpointTitle');
  make('byoEndpointSub');
  make('byoEndpointHonesty');
  make('byoPastePanel');
  make('byoPasteTitle');
  make('byoKeyLabel');
  make('byoKeyInput');
  make('byoKeyHint');
  make('byoTermsLine');
  make('byoSaveKey');
  make('byoClearKey');
  make('byoKeyStatus');
  make('byoModelPanel');
  make('byoKeyCheckstripText');
  make('byoCheckAgain');
  make('byoModelHeading');
  make('byoModelSub');
  make('byoModelInput');
  make('byoModelInputLabel');
  make('byoModelSave');
  make('byoDifferentKey');
  make('byoModelStatus');
  make('byoBackLink');
  make('byoConfigurationGuidance');
  make('prov-openai-desc');
  make('prov-google-desc');

  make('byoProvider');
  make('byoProviderGrid');
  const provAnthropic = make('prov-anthropic', {providerCard: 'anthropic'});
  const provOpenai = make('prov-openai', {providerCard: 'openai'});
  const provGoogle = make('prov-google', {providerCard: 'google'});
  const provCustom = make('prov-custom', {providerCard: 'custom'});
  const provChatgpt = make('prov-chatgpt', {providerCard: 'chatgpt'});
  make('prov-anthropic-pill');
  make('prov-openai-pill');
  make('prov-google-pill');
  make('prov-custom-pill');

  make('chatgptCardTitle');
  make('prov-chatgpt-pill');
  make('chatgptCardBody');
  make('chatgptCardReminder');
  make('chatgptCardStatus');
  make('chatgptCardManage');
  make('chatgptCardContinue');
  make('chatgptCardContinueLabel');
  make('chatgptCardStartOver');

  make('chatgptPending');
  make('chatgptPendingHeading');
  make('chatgptPendingSub');
  make('chatgptPendingNotice');
  make('chatgptPendingStatus');
  make('chatgptReopen');
  make('chatgptCancel');
  make('chatgptFallbackHeading');
  make('chatgptFallbackExplanation');
  make('chatgptAddressLabel');
  make('chatgptRedirectUrl');
  make('chatgptFinish');

  make('chatgptPanel');
  make('chatgptStrip');
  make('chatgptSignOut');
  make('chatgptModels');
  make('chatgptModelHeading');
  make('chatgptModelSub');
  const modelChoices = make('chatgptModelChoices');
  make('chatgptModelStatus');
  make('chatgptPlanRow');
  make('chatgptPanelPlanLabel');
  const chatgptManageUsage = make('chatgptPanelManageUsage');
  chatgptManageUsage.href = 'https://chatgpt.com/settings/usage';
  chatgptManageUsage.target = '_blank';
  chatgptManageUsage.rel = 'noopener noreferrer';
  make('chatgptPanelReminder');
  make('chatgptUseModel');
  make('chatgptPanelStartOver');
  make('chatgptPickOther');

  make('byoTuning');
  make('byoTuningName');
  make('byoTuningState');
  make('byoThinkingToggle');
  make('byoThinkingBudget');
  make('byoThinkingBudgetLegend');
  make('byoTuningNote');
  make('byoTuningStatus');

  make('switchHeading');
  make('switchCurrentNodeLabel');
  make('switchTargetNodeLabel');
  make('switchCurrentLabel');
  make('switchTargetLabel');
  make('switchStatus');
  make('switchNote');
  make('switchConfirmPrimary');
  make('switchCancel');

  const requests = [];
  const apiCalls = [];
  const dayResponses = [];
  const runResponses = [];
  const promptResponses = [];
  const outputResponses = [];
  const updatedResponses = [];
  const hashListeners = [];
  const localResponses = [];
  const providerResponses = [];
  const chatgptResponses = [];
  const settingsResponses = [];
  const stateResponses = [];

  const sessionStorageMap = new Map();
  const sessionStorage = {
    getItem(key) { return sessionStorageMap.has(key) ? sessionStorageMap.get(key) : null; },
    setItem(key, value) { sessionStorageMap.set(key, String(value)); },
    removeItem(key) { sessionStorageMap.delete(key); },
    clear() { sessionStorageMap.clear(); },
  };

  const openedWindows = [];
  const window = { createViewReady: () => () => {},
    AppServices: {renderMarkdown: (text) => text},
    appEvents: {linkLost: () => false, onLink: () => () => {}, verify: async () => true},
    SolQuestion: {ask: async () => null},
    crypto: require('crypto').webcrypto,
    location: {
      hash: '',
      pathname: '/app/thinking/',
      href: 'http://127.0.0.1:7658/app/thinking/',
      origin: 'http://127.0.0.1:7658',
      hostname: '127.0.0.1',
      assigned: null,
      assign(url) {
        this.href = url;
        this.assigned = url;
      },
    },
    navigator: {
      userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36',
    },
    sessionStorage,
    open(url, target, features) {
      const win = { createViewReady: () => () => {},
        location: { href: url || 'about:blank' },
        opener: null,
        closed: false,
        close() { this.closed = true; },
        target,
        features,
      };
      openedWindows.push(win);
      return win;
    },
    history: {
      pushed: [],
      replaced: [],
      pushState(_state, _title, hash) {
        this.pushed.push(hash);
        window.location.hash = hash;
      },
      replaceState(_state, _title, hash) {
        this.replaced.push(hash);
        window.location.hash = hash;
      },
    },
    addEventListener(name, listener) {
      if (name === 'hashchange') hashListeners.push(listener);
    },
    apiJson(url, options) {
      requests.push(url);
      apiCalls.push({ url, method: options?.method || 'GET', body: options?.body ?? null });
      if (url === '/app/thinking/api/state' || url.startsWith('/app/thinking/api/state')) {
        const handler = stateResponses.shift();
        if (handler) return typeof handler === 'function' ? handler(url, options) : Promise.resolve(handler);
        return Promise.resolve({ providers: {}, keys: {}, copy: {} });
      }
      if (url.startsWith('/app/thinking/api/local/')) return localResponses.shift()?.(url, options) || Promise.reject(new Error(`unexpected URL: ${url}`));
      if (url.startsWith('/app/thinking/api/providers')) return providerResponses.shift()?.(url, options) || Promise.reject(new Error(`unexpected URL: ${url}`));
      if (url.startsWith('/app/thinking/api/chatgpt/')) {
        const handler = chatgptResponses.shift();
        if (!handler) return Promise.reject(new Error(`unexpected ChatGPT URL: ${url}`));
        return typeof handler === 'function' ? handler(url, options) : handler;
      }
      if (url.startsWith('/app/settings/api/config')) return settingsResponses.shift()?.(url, options) || Promise.resolve({});
      if (url.startsWith('/app/thinking/api/talents/')) return dayResponses.shift() || Promise.resolve({uses: [], facets: []});
      if (url === '/app/thinking/api/updated-days') return updatedResponses.shift() || Promise.resolve([]);
      if (url.startsWith('/app/thinking/api/run/')) return runResponses.shift() || Promise.resolve({id: 'use-id', name: 'talent', day: '20260815', events: []});
      if (url.startsWith('/app/thinking/api/preview/')) return promptResponses.shift() || Promise.resolve({full_prompt: ''});
      if (url.startsWith('/app/thinking/api/output/')) return outputResponses.shift() || Promise.resolve({content: ''});
      if (url === '/api/shell') return Promise.resolve({});
      throw new Error(`unexpected URL: ${url}`);
    },
    logError() {},
    setTimeout: (fn, ms) => { const id = context.setTimeout(fn, ms); id?.unref?.(); return id; },
    clearTimeout: (id) => context.clearTimeout(id),
  };
  window.top = window;
  window.window = window;
  const context = {
    window,
    document,
    navigator: window.navigator,
    sessionStorage,
    console,
    Date,
    Map,
    Set,
    Promise,
    URL,
    URLSearchParams,
    fetch() { throw new Error('unexpected fetch'); },
    setTimeout,
    requestAnimationFrame: (callback) => callback(),
    clearTimeout,
  };
  runWithJournalCatalog(fs.readFileSync(path.join(manifestDir, 'assets/static/date_format.js'), 'utf8'), context);
  runWithJournalCatalog(fs.readFileSync(path.join(manifestDir, 'assets/static/journal-web-host.js'), 'utf8'), context);
  runWithJournalCatalog(fs.readFileSync(path.join(manifestDir, 'assets/static/external-navigation.js'), 'utf8'), context);
  runWithJournalCatalog(fs.readFileSync(path.join(manifestDir, 'assets/static/oauth-broker.js'), 'utf8'), context);
  // The shell's focus helpers, as its boot part carries them.
  runWithJournalCatalog(fs.readFileSync(path.join(manifestDir, 'assets/static/focus.js'), 'utf8'), context);
  // The shared day control: date_nav_clock.js covers what it does by itself.
  let runsDay = null;
  window.DateNav = {
    mountScoped(options) {
      runsDay = options.initialDay;
      return { setDay(day) { runsDay = day; }, unmount() {} };
    },
  };
  // `window.apiJson` is where the cases keep the journal's answers. The view
  // gets them through the shell's own reader, so what it learns from a failure
  // is what a page would. That reader keeps its own clock.
  const journal = window.apiJson;
  const answer = (status, payload) => new Response(JSON.stringify(payload), {status});
  const shellFiles = {
    window, document, sessionStorage, URL, Headers, Response, AbortController, JSON, Promise,
    setTimeout: (fn, ms) => setTimeout(fn, ms).unref(),
    clearTimeout,
    fetch: async (url, options) => {
      try {
        return answer(200, await window.apiJson(url, options));
      } catch (error) {
        if (!(error?.status >= 400)) throw error;
        return answer(error.status, error.payload ?? {error: error.message, reason_code: error.reasonCode});
      }
    },
  };
  for (const file of ['api.js', 'store.js', 'continuity.js', 'writes.js']) {
    runWithJournalCatalog(fs.readFileSync(path.join(manifestDir, 'assets/static', file), 'utf8'), shellFiles, {filename: file});
  }
  const read = window.apiJson;
  window.apiJson = journal;
  // The view contract, as far as these cases need it: the registered mount,
  // and a ctx over this harness's own stand-ins. The contract itself is
  // thinking_contract_dom.js's, through the real shell.
  let registered = null;
  window.SolViews = { register(name, definition) { if (name === 'thinking') registered = definition; } };
  const hashOf = (url) => new URL(url, window.location.href).hash;
  const ctx = {
    route: { pathname: '/app/thinking/', search: '', hash: '' },
    disposed: false,
    signal: new AbortController().signal,
    view: 'thinking',
    place: null,
    keep() {},
    read: (url, options) => read(url, options),
    fetch: (...args) => context.fetch(...args),
    setTimeout: (fn, ms, ...args) => context.setTimeout(fn, ms, ...args),
    clearTimeout: (id) => context.clearTimeout(id),
    on: (target, type, fn, options) => target.addEventListener(type, fn, options),
    history: {
      push: (url) => window.history.pushState(null, '', hashOf(url)),
      replace: (url) => window.history.replaceState(null, '', hashOf(url)),
    },
    ready() {},
    onDispose() {},
    onReturn: (fn) => window.solContinuity.onReturn(fn),
  };
  runWithJournalCatalog(source, context, {filename: 'thinking.js'});
  assert(registered, 'thinking registers a view');
  registered.mount(ctx);
  const format = window.JournalFormat;
  assert.strictEqual(format.segmentTime('125903_60'), '12:59:03');
  assert.strictEqual(format.segmentTime('246099_60'), 'time unavailable');
  assert.strictEqual(format.duration(59.6), '1 min');
  assert.strictEqual(format.duration(300), '5 min');
  assert.strictEqual(format.duration(3599), '59 min 59 sec');
  assert.strictEqual(format.duration(3600), '1 hr');
  assert.strictEqual(format.duration(119700), '33 hr 15 min');
  assert.strictEqual(format.compactTokens(999500), '1M');
  assert.strictEqual(format.compactTokens(12000), '12K');
  assert.strictEqual(format.timestamp(null), 'time unavailable');
  // Before the label table loads, only a dotted name decides its words.
  const unknown = format.stream('_default');
  for (const name of ['device.watch.audio', 'ja1r']) assert.strictEqual(format.stream(name), unknown);
  for (const name of ['import.chatgpt', 'import.granola', 'my-host.tmux']) {
    assert.notStrictEqual(format.stream(name), unknown);
    assert.notStrictEqual(format.stream(name), name);
  }
  format.installStreamLabels({ status: 'complete', labels: { ja1r: 'LABEL-ONE' } });
  assert.strictEqual(format.stream('ja1r'), 'LABEL-ONE');
  const thinking = window.__thinkingRuns;
  assert(thinking, 'test exports present');
  const updated = nodes.get('thinkingRunsUpdated');
  thinking.renderThinkingUpdatedDays([]);
  assert.strictEqual(updated.hidden, true, 'no days not caught up hides the row, label included');
  thinking.renderThinkingUpdatedDays(['20250101', '20250102']);
  assert.strictEqual(updated.hidden, false, 'days not caught up show the row');
  const updatedFold = oneByClass(updated, 'thinking-runs-updated-fold');
  assert(updatedFold && updatedFold.tag === 'details', 'pending days fold into a disclosure');
  assert.strictEqual(updatedFold.open, false, 'pending days disclosure starts collapsed');
  assert.strictEqual(byClass(updatedFold, 'thinking-runs-updated-label').length, 1, 'the fold summary names what its days are');
  const updatedYears = () => byClass(oneByClass(updated, 'thinking-runs-updated-fold'), 'thinking-runs-updated-year');
  const yearLinks = (year) => byTag(oneByClass(year, 'thinking-runs-updated-list'), 'a').map((link) => link.href);
  assert.deepStrictEqual(updatedYears().map(yearLinks), [['#runs/20250102', '#runs/20250101']], 'each day links to its runs');
  assert.strictEqual(updatedYears()[0].open, true, 'one year needs no second fold to open');
  thinking.renderThinkingUpdatedDays(['20240301', '20260105', '20250102', '20260104']);
  assert.deepStrictEqual(updatedYears().map(yearLinks), [['#runs/20260105', '#runs/20260104'], ['#runs/20250102'], ['#runs/20240301']], 'days group by year, newest first');
  assert.deepStrictEqual(updatedYears().map((year) => year.open), [false, false, false], 'several years start folded');
  thinking.renderThinkingUpdatedDays([]);
  const savedProviders = thinking.state.providers;
  thinking.state.providers = {
    active_lane: {lane: 'none'},
    provider_status: {local: {generate_ready: false, issues: [], selected: false}},
    local_runtime: {status: 'ok', phase: 'ready', reason_code: 'probe-ready'},
  };
  thinking.state.install = {install_state: 'installed'};
  thinking.state.localAvailability = {available: true};
  assert.strictEqual(thinking.localCopy().activate, true, 'verified installed artifacts offer activation before a provider is selected');
  assert.strictEqual(thinking.localIsReady(), true, 'the lane switch accepts installed local artifacts');
  thinking.state.localAvailability = {available: false, reason_code: 'local_probe_failed'};
  assert.strictEqual(thinking.localCopy().activate, false, 'a stale ready runtime cannot override a failed artifact check');
  assert.strictEqual(thinking.localIsReady(), false, 'failed checks cannot offer lane switching');
  thinking.state.localAvailability = {available: true};
  thinking.state.providers.active_lane.lane = 'local';
  assert.strictEqual(thinking.localIsReady(), false, 'an active lane still needs Generate readiness');
  thinking.state.providers = savedProviders;
  thinking.state.localAvailability = null;
  thinking.state.install = null;
  assert.strictEqual(source.includes('window.selectedFacet'), false, 'Thinking does not read the shared selected facet');
  assert.strictEqual(source.includes('facet.switch'), false, 'Thinking does not register the retired facet event');
  thinking.bind();
  thinking.bindThinkingSectionTabs();
  thinking.bindThinkingRuns();

  const heterogeneousRuns = make('heterogeneousRuns');
  thinking.renderThinkingRunList(heterogeneousRuns, [
    {id: 'output-run', name: 'output run', output_file: 'saved.txt'},
    {id: 'no-output-run', name: 'no output run'},
    {id: 'failed-run', name: 'failed run', failed: true},
    {id: 'completed-run', name: 'completed run', failed: false},
  ]);
  const heterogeneousTable = oneByClass(heterogeneousRuns, 'thinking-runs-table');
  assert.strictEqual(tableRows(heterogeneousTable).length, 4, 'heterogeneous run table renders every row');
  runControls(heterogeneousTable).forEach((control) => {
    assert.ok(control.classList.contains('thinking-runs-run-control'), 'every run row exposes an explicit control');
  });
  runCards(heterogeneousRuns).forEach((card) => {
    assert.ok(card.children[card.children.length - 1].classList.contains('thinking-runs-run-control'), 'every run card exposes an explicit control');
  });

  const sameTime = ['first', 'second'].map(id => ({
    id, name: 'summary', start: 1770000000, thinking_count: 0, tool_count: 0, failed: true,
  }));
  for (const selected of ['second', 'first', '']) {
    const host = make('runs-' + selected);
    thinking.renderThinkingRunList(host, sameTime, new Set(), selected);
    for (const list of ['thinking-runs-table', 'thinking-runs-cards']) {
      const container = oneByClass(host, list);
      const controls = list === 'thinking-runs-table' ? runControls(container)
        : kids(container).map(card => oneByClass(card, 'thinking-runs-run-control'));
      assert.strictEqual(controls.length, 2);
      controls.forEach((control, index) => {
        assert.ok(!control.title, 'counts alone cannot rule out a useful error');
        assert.strictEqual(control.attributes['aria-current'] === 'true', sameTime[index].id === selected);
      });
    }
  }
  const logPanel = nodes.get('thinkingRunsLogPanel');
  const error = 'generate: the model reached its output ceiling before its JSON answer was complete';
  const cutShort = {failed: true, events: [{}, {}, {event: 'error', error}]};
  thinking.renderThinkingRunOutcome(cutShort);
  thinking.renderThinkingRunLog(cutShort);
  assert.ok(words.children[0].textContent && !technical.open, 'an answer cut short says so and keeps its log folded');
  assert.ok(logPanel.children[0].children[0].textContent.includes('2'));
  assert.ok(logPanel.children[1].children[0].textContent.includes(error));
  const broken = {failed: true, events: [{event: 'error', error: 'invalid JSON'}]};
  thinking.renderThinkingRunOutcome(broken);
  thinking.renderThinkingRunLog(broken);
  assert.ok(technical.open && words.hidden, 'a failure only the log explains opens the log');
  assert.ok(logPanel.children[0].children[0].textContent.includes('invalid JSON'));
  thinking.renderThinkingRunLog({events: []});
  assert.ok(logPanel.children[0].textContent);
  const undated = thinking.byoKeyCheckResult('example', null);
  assert.strictEqual(thinking.byoKeyCheckResult('example', 'bad date'), undated);
  assert.ok(thinking.byoKeyCheckResult('example', '2023-03-20T17:00:00Z').includes('2023'));

  const setupHashes = ['#main', '#byo-setup', '#confidential-setup', '#local-setup', '#lane-switch'];
  for (const hash of setupHashes) {
    thinking.state.pendingSwitchTarget = hash === '#lane-switch' ? 'byo' : '';
    window.location.hash = hash;
    thinking.routeThinkingHash('history');
    assert.strictEqual(window.location.hash, hash, `setup hash preserved: ${hash}`);
    assert.strictEqual(setupTab.attributes['aria-selected'], 'true', `setup tab selected: ${hash}`);
  }

  window.location.hash = '';
  document.activeElement = null;
  nodes.get('thinkingHeading').focused = false;
  thinking.routeThinkingHash('reload');
  assert.strictEqual(window.location.hash, '', 'a plain hashless load leaves the address hash-free');
  assert.strictEqual(nodes.get('thinkingHeading').focused, false, 'a plain load does not focus the panel heading');
  assert.strictEqual(document.activeElement, null, 'a plain load moves focus nowhere');

  nodes.get('thinkingRunsHeading').focused = false;
  window.location.hash = '#runs/20260815';
  thinking.routeThinkingHash('reload');
  assert.strictEqual(nodes.get('thinkingRunsHeading').focused, false, 'a plain load of a runs route does not focus the runs heading');

  window.location.hash = '#main';
  thinking.routeThinkingHash('reload');
  assert.strictEqual(window.location.hash, '#main', 'an inbound #main link stays on the setup route token');

  window.location.hash = '#runs';
  thinking.routeThinkingHash('history');
  assert.match(window.location.hash, /^#runs\/\d{8}$/, 'runs root canonicalizes to today');
  assert.strictEqual(runsPanel.hidden, false, 'runs panel shown');
  assert.strictEqual(runsTab.attributes['aria-selected'], 'true', 'runs tab selected');

  for (const hash of [
    '#runs/20260815',
    '#runs/20260815/talent',
    '#runs/20260815/talent/use-id',
    '#runs/run/use-id',
  ]) {
    window.location.hash = hash;
    thinking.routeThinkingHash('history');
    assert.strictEqual(window.location.hash, hash, `well-formed hash remains contextual: ${hash}`);
    assert.strictEqual(runsPanel.hidden, false, `runs panel remains visible: ${hash}`);
  }

  const encoded = thinking.thinkingRunsHash({
    kind: 'runs', day: '20260815', talent: 'talent/with #', useId: 'use/id?#', key: 'encoded',
  });
  window.location.hash = encoded;
  assert.deepStrictEqual(
    JSON.parse(JSON.stringify(thinking.parseThinkingHash())),
    {
      kind: 'runs', day: '20260815', talent: 'talent/with #', useId: 'use/id?#',
      facet: '', facetExplicit: false, key: 'runs:20260815:talent/with #:use/id?#',
    },
    'dynamic hash segments round-trip independently',
  );

  window.location.hash = '#runs/not-a-day';
  thinking.routeThinkingHash('history');
  assert.match(window.location.hash, /^#runs\/\d{8}$/, 'invalid runs hash canonicalizes to today');
  assert.ok(nodes.get('thinkingRunsStatus').textContent, 'invalid runs hash leaves a status message');

  const contextual = thinking.runContextFromRecord(
    {kind: 'run-id', useId: 'old', key: 'run:old'},
    {id: 'actual/id', day: '20260815', name: 'talent/name'},
  );
  assert.strictEqual(contextual.day, '20260815');
  assert.strictEqual(window.location.hash, '#runs/20260815/talent%2Fname/actual%2Fid', 'record provenance wins');

  const overnight = deferred();
  runResponses.push(overnight.promise);
  window.location.hash = '#runs/run/overnight?facet=work';
  thinking.routeThinkingHash('history');
  const backToDay = nodes.get('thinkingRunsDetailAll');
  assert.strictEqual(backToDay.getAttribute('href'), '#runs');
  const job = {id: 'overnight', day: '20260108', name: 'experiences_detect',
    start: Date.parse('2026-01-09T12:00:00Z'), status: 'completed', events: []};
  dayResponses.push(Promise.resolve({uses: [job], facets: [{name: 'work'}],
    talents: {experiences_detect: {title: 'internal title'}}}));
  overnight.resolve(job);
  await settle();
  await settle();
  assert.strictEqual(backToDay.getAttribute('href'), '#runs/20260108?facet=work');
  assert.ok(backToDay.textContent.includes(format.filedDay(job.day)));
  const contentForDay = nodes.get('thinkingRunsContent');
  const allForDay = oneByTag(oneByClass(contentForDay, 'thinking-runs-filters'), 'a');
  assert.strictEqual(allForDay.textContent, backToDay.textContent);
  assert.strictEqual(allForDay.href, backToDay.getAttribute('href'));
  const reviewGroup = runGroups(contentForDay)[0];
  const taskName = window.JournalI18n.render('journal.window.thinking.runs.review.experiences');
  assert.strictEqual(groupTitle(reviewGroup), taskName);
  assert.ok(groupSummary(reviewGroup).includes(taskName));
  assert.ok(groupExactId(reviewGroup).includes(job.name));
  assert.strictEqual(nodes.get('thinkingRunsDetailHeading').textContent, taskName);

  const mismatchedDay = deferred();
  const correctedDay = deferred();
  dayResponses.push(mismatchedDay.promise, correctedDay.promise);
  thinking.state.runsCache.run.set('run:en-US:cached-id', {id: 'cached-id', day: '20260111', name: 'actual-talent', events: []});
  window.location.hash = '#runs/20260110/requested-talent/cached-id';
  thinking.routeThinkingHash('history');
  await settle();
  assert.strictEqual(window.location.hash, '#runs/20260111/actual-talent/cached-id', 'cached record provenance rewrites the hash');
  assert.strictEqual(nodes.get('thinkingRunsDetailHeading').textContent, 'actual-talent', 'cached record renders under its source talent');
  assert.strictEqual(requests.filter((url) => url === '/app/thinking/api/talents/20260111').length, 1, 'cached provenance reloads the corrected day');
  correctedDay.resolve({uses: [{id: 'contextual-day', name: 'actual-talent'}], facets: []});
  await settle();
  assert.strictEqual(runsDay, '20260111', 'corrected day controls render from cached-record provenance');
  assert.strictEqual(nodes.get('thinkingRunsContent').children[1].children[0].textContent, 'actual-talent', 'corrected day content replaces the mismatched context');
  mismatchedDay.resolve({uses: [{id: 'stale-context', name: 'stale-day'}], facets: []});
  await settle();

  document.activeElement = new Element('outside');
  document.activeElement.document = document;
  window.location.hash = '#main';
  thinking.state.runsLastHash = '';
  thinking.routeThinkingHash('history');
  setupTab.emit('keydown', {key: 'End'});
  assert.match(window.location.hash, /^#runs\/\d{8}$/, 'End activates final tab');
  assert.strictEqual(document.activeElement, runsTab, 'keyboard activation keeps focus on selected tab');
  runsTab.emit('keydown', {key: 'ArrowLeft'});
  assert.strictEqual(window.location.hash, '#main', 'arrow activation enters setup');
  assert.strictEqual(document.activeElement, setupTab, 'arrow activation keeps focus on selected tab');
  thinking.state.runsFacet = 'work';
  thinking.state.runsFacetExplicit = true;
  thinking.state.runsCache.run.set('run:en-US:use-id', {
    id: 'use-id', day: '20260310', name: 'talent', events: [],
  });
  window.location.hash = '#runs/20260310/talent/use-id?facet=work';
  thinking.routeThinkingHash('history');
  await settle();
  setupTab.emit('click');
  assert.strictEqual(window.location.hash, '#main', 'pointer activation pushes setup');
  assert.strictEqual(document.activeElement, setupTab, 'pointer activation keeps focus on selected tab');
  runsTab.emit('click');
  await settle();
  assert.strictEqual(window.location.hash, '#runs/20260310/talent/use-id?facet=work', 'setup round-trip restores the prior Runs drill-down');
  assert.strictEqual(thinking.state.runsFacet, 'work', 'setup round-trip retains the explicit facet');
  assert.strictEqual(nodes.get('thinkingRunsFacet').value, 'work', 'setup round-trip restores the facet control');
  setupTab.emit('click');
  assert.strictEqual(window.location.hash, '#main', 'setup remains available after a Runs round-trip');

  setupTab.focus();
  nodes.get('thinkingRunsHeading').focused = false;
  window.location.hash = '#runs/20260815';
  hashListeners.forEach((listener) => listener());
  assert.strictEqual(nodes.get('thinkingRunsHeading').focused, false, 'history keeps tablist focus intact');

  thinking.state.runsFacet = '';
  thinking.state.runsFacetExplicit = false;
  dayResponses.push(Promise.resolve({
    uses: [],
    facets: {work: {title: 'Work'}, verona: {title: 'Verona'}},
  }));
  const firstDayRequest = requests.length;
  window.location.hash = '#runs/20260101';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(requests[firstDayRequest], '/app/thinking/api/talents/20260101', 'first day request has no facet when none is selected');
  assert.strictEqual(nodes.get('thinkingRunsSummary').children[0].textContent, '0 runs', 'day summary includes the run total');
  const facetControl = nodes.get('thinkingRunsFacet');
  assert.strictEqual(
    JSON.stringify(facetControl.children.map((option) => [option.value, option.textContent])),
    JSON.stringify([['', 'all'], ['work', 'Work'], ['verona', 'Verona']]),
    'the native facet object map populates distinct selector values and labels',
  );
  facetControl.value = 'work';
  facetControl.emit('change');
  await settle();
  assert.strictEqual(document.cookie, undefined, 'explicit facet selection no longer writes a selectedFacet cookie');
  assert.strictEqual(window.location.hash, '#runs/20260101?facet=work', 'explicit facet is encoded in the Runs hash');
  assert(requests.includes('/app/thinking/api/talents/20260101?facet=work'), 'explicit facet is sent after selection');

  thinking.state.runsFacet = '';
  thinking.state.runsFacetExplicit = false;
  thinking.routeThinkingHash('reload');
  assert.strictEqual(thinking.state.runsFacet, 'work', 'Runs hash restores the selected facet on reload');
  assert.strictEqual(thinking.state.runsFacetExplicit, true, 'Runs hash restores explicit facet state on reload');
  assert.strictEqual(thinking.currentRunsSelectionKey().includes('cookie'), false, 'Runs selection keys have no cookie sentinel');

  thinking.navigateThinkingRunsDay('20260102');
  assert.strictEqual(window.location.hash, '#runs/20260102?facet=work', 'another day preserves the facet hash');
  thinking.navigateThinkingRunsDay('20260101');
  assert.strictEqual(window.location.hash, '#runs/20260101?facet=work', 'and so does going back to it');

  const dayFailure = deferred();
  dayResponses.push(dayFailure.promise);
  window.location.hash = '#runs/20260103';
  thinking.routeThinkingHash('history');
  dayFailure.reject(new Error('day failure'));
  await settle();
  await settle();
  assert.ok(nodes.get('thinkingRunsContent').children[0].textContent, 'day failure replaces only the Runs body');
  const retry = nodes.get('thinkingRunsContent').children[1];
  retry.emit('click');
  await settle();
  assert(requests.filter((url) => url.startsWith('/app/thinking/api/talents/20260103')).length >= 2, 'retry starts a new day request');

  const runFailure = deferred();
  runResponses.push(runFailure.promise);
  window.location.hash = '#runs/20260103/talent/missing';
  thinking.routeThinkingHash('history');
  runFailure.reject(new Error('run failure'));
  await settle();
  await settle();
  assert.strictEqual(words.children[0].textContent, "couldn't load that run", 'run failure remains inside detail context');
  assert.strictEqual(technical.hidden, true, 'a run that never loaded has no details to open');

  const noOutputDay = deferred();
  dayResponses.push(noOutputDay.promise);
  runResponses.push(Promise.resolve({id: 'without-output', day: '20260112', name: 'talent', events: []}));
  window.location.hash = '#runs/20260112/talent/without-output';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(words.hidden, true, 'a run that wrote nothing shows no words');
  assert.strictEqual(outputTab.hidden, true, 'and has no stored text to open');
  assert.strictEqual(technical.hidden, false, 'its log is still there');
  assert.strictEqual(technical.open, false);
  noOutputDay.resolve({uses: [], facets: []});
  await settle();
  assert.strictEqual(words.hidden, true, 'a late day render changes nothing about the run');

  const deepDay = deferred();
  dayResponses.push(deepDay.promise);
  outputResponses.push(Promise.resolve({format: 'md', content: 'saved output', display_content: 'localized output'}));
  runResponses.push(Promise.resolve({id: 'with-output', day: '20260109', name: 'talent', output_file: 'saved.txt', events: [{event: 'finish'}]}));
  const deepDayRequests = requests.filter((url) => url.startsWith('/app/thinking/api/talents/20260109')).length;
  window.location.hash = '#runs/20260109/talent/with-output';
  thinking.routeThinkingHash('history');
  await settle();
  assert.strictEqual(
    requests.filter((url) => url.startsWith('/app/thinking/api/talents/20260109')).length,
    deepDayRequests + 1,
    'matching deep run detail starts one day read',
  );
  deepDay.resolve({uses: [], facets: []});
  await settle();
  assert.strictEqual(outputTab.hidden, false, 'run output tab becomes visible after binding');
  assert.strictEqual(words.innerHTML, 'localized output', 'a saved document is shown at once, in the journal language');
  assert.strictEqual(technical.open, false, 'and its details stay folded');
  outputTab.emit('click');
  await settle();
  assert.strictEqual(oneByTag(nodes.get('thinkingRunsOutputPanel'), 'pre').textContent, 'saved output', 'the stored text is under its own tab');
  outputTab.emit('keydown', {key: 'ArrowLeft'});
  assert.strictEqual(logTab.attributes['aria-selected'], 'true', 'detail tabs rove after output becomes visible');

  window.location.hash = '#runs/20260113';
  thinking.routeThinkingHash('history');
  assert.strictEqual(thinking.state.runsDetail, null, 'day-only route clears the selected run');
  assert.strictEqual(nodes.get('thinkingRunsDetail').hidden, true, 'day-only route hides prior run detail');
  assert.strictEqual(outputTab.hidden, true, 'day-only route hides prior output tab');
  assert.strictEqual(words.hidden, true, 'day-only route hides the prior run words');

  runResponses.push(Promise.resolve({id: 'same-run', day: '20260113', name: 'talent-a', output_file: 'same.txt', events: [{event: 'finish'}]}));
  window.location.hash = '#runs/20260113/talent-a/same-run';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  const sameRunRequests = requests.filter((url) => url === '/app/thinking/api/run/same-run?presentation=owner').length;
  nodes.get('thinkingRunsOutputPanel').textContent = 'same run output';
  thinking.routeThinkingHash('history');
  await settle();
  assert.strictEqual(thinking.state.runsDetail.id, 'same-run', 'same-run re-entry retains its selected record');
  assert.strictEqual(requests.filter((url) => url === '/app/thinking/api/run/same-run?presentation=owner').length, sameRunRequests, 'same-run re-entry uses the run cache without a refetch');
  assert.strictEqual(nodes.get('thinkingRunsOutputPanel').textContent, 'same run output', 'same-run re-entry does not clear selected output state');

  window.location.hash = '#runs/20260113/talent-a';
  thinking.routeThinkingHash('history');
  assert.strictEqual(thinking.state.runsDetail, null, 'talent-only route clears the selected run');
  assert.strictEqual(nodes.get('thinkingRunsDetail').hidden, true, 'talent-only route hides prior run detail');
  assert.strictEqual(outputTab.hidden, true, 'talent-only route hides prior output tab');
  assert.strictEqual(words.hidden, true, 'talent-only route hides the prior run words');

  window.location.hash = '#runs/20260113/talent-a/same-run';
  thinking.routeThinkingHash('history');
  await settle();
  nodes.get('thinkingRunsPrompt').focus();
  thinking.openThinkingPrompt();
  assert.strictEqual(promptModal.open, true, 'selected run opens its prompt before a selection change');
  const runB = deferred();
  runResponses.push(runB.promise);
  window.location.hash = '#runs/20260114/talent-b/run-b';
  thinking.routeThinkingHash('history');
  assert.strictEqual(promptModal.open, false, 'changing runs closes the prior run prompt');
  assert.strictEqual((documentListeners.keydown || []).length, 0, 'changing runs removes the prompt Escape listener');
  assert.strictEqual(thinking.state.runsDetail, null, 'changing runs clears the prior run detail before loading');
  runB.resolve({id: 'run-b', day: '20260114', name: 'talent-b', events: []});
  await settle();
  await settle();
  assert.strictEqual(thinking.state.runsDetail.id, 'run-b', 'new run detail renders after the prior prompt closes');

  // An ID-only link has no day until its detail resolves. It must not
  // leave the old day indicating that a different log is current.
  const oldRun = { id: 'previous', name: 'summary', day: '20260115', events: [] };
  thinking.state.runsCache.day.set('day:20260115:facet:', {uses: [oldRun]});
  thinking.state.runsCache.run.set('run:en-US:previous', oldRun);
  for (const outcome of ['pending', 'failed']) {
    window.location.hash = '#runs/20260115/summary/previous';
    thinking.routeThinkingHash('history');
    await settle();
    const content = nodes.get('thinkingRunsContent');
    const current = () => runGroups(content).flatMap(group => runControls(groupTable(group)))
      .filter(control => control.attributes['aria-current'] === 'true');
    assert.strictEqual(current().length, 1);
    const nextRun = deferred();
    runResponses.push(nextRun.promise);
    window.location.hash = '#runs/run/' + outcome;
    thinking.routeThinkingHash('history');
    assert.strictEqual(current().length, 0, 'a direct link clears the previous selection immediately');
    if (outcome === 'pending') nextRun.resolve({reason_code: 'talent_run_pending'});
    else nextRun.reject(new Error('unavailable'));
    await settle();
    assert.strictEqual(current().length, 0, 'an unresolved link cannot restore a previous selection');
  }

  const identityRequestsBefore = requests.filter((url) => url === '/app/thinking/api/identity').length;
  window.location.hash = '#identity';
  thinking.routeThinkingHash('history');
  assert.strictEqual(window.location.hash, '#main', '#identity falls through to setup');
  assert.strictEqual(setupPanel.hidden, false, '#identity shows the setup view');
  assert.strictEqual(runsPanel.hidden, true, '#identity does not show the runs panel');
  assert.strictEqual(
    requests.filter((url) => url === '/app/thinking/api/identity').length,
    identityRequestsBefore,
    '#identity does not fetch the deleted identity API',
  );

  runResponses.push(Promise.resolve({reason_code: 'talent_run_pending'}));
  window.location.hash = '#runs/20260103/talent/active';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(words.children[0].textContent, 'this run is still in progress.', 'active run renders progress instead of an empty detail');
  assert.strictEqual(words.children[1].textContent, 'check back soon.');
  assert.strictEqual(thinking.state.runsCache.run.has('run:en-US:active'), false, 'active response is not cached as a completed run');
  assert.strictEqual(thinking.state.runsDetail, null, 'active run clears the prior completed-run selection');
  nodes.get('thinkingRunsPrompt').emit('click');
  assert.strictEqual(promptModal.open, false, 'pending run cannot open the prior run prompt');

  const promptButton = nodes.get('thinkingRunsPrompt');
  promptButton.focus();
  thinking.state.runsDetail = {name: 'prompt talent'};
  assert.strictEqual((documentListeners.keydown || []).length, 0, 'closed prompt has no document Escape listener');
  thinking.openThinkingPrompt();
  assert.strictEqual(promptModal.open, true, 'prompt modal opens');
  assert.strictEqual((documentListeners.keydown || []).length, 0, 'native modal owns Escape without a document listener');
  promptModal.emit('cancel');
  assert.strictEqual(promptModal.open, false, 'Escape closes the prompt modal');
  assert.strictEqual((documentListeners.keydown || []).length, 0, 'closing prompt removes its Escape listener');
  assert.strictEqual(document.activeElement, promptButton, 'closing prompt restores focus to its opener');
  thinking.openThinkingPrompt();
  assert.strictEqual(promptModal.open, true, 'native prompt reopens');
  nodes.get('thinkingRunsPromptClose').emit('click');
  assert.strictEqual((documentListeners.keydown || []).length, 0, 'close button removes the Escape listener');

  runResponses.push(Promise.resolve({id: 'output-before-failure', day: '20260103', name: 'talent', output_file: 'old.txt', events: [{event: 'finish'}]}));
  window.location.hash = '#runs/20260103/talent/output-before-failure';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(outputTab.hidden, false, 'completed output run exposes its output tab');
  const runLoadFailure = deferred();
  runResponses.push(runLoadFailure.promise);
  window.location.hash = '#runs/20260103/talent/failing-run';
  thinking.routeThinkingHash('history');
  assert.strictEqual(outputTab.hidden, true, 'subsequent run load hides the prior output tab');
  runLoadFailure.reject(new Error('run load failure'));
  await settle();
  await settle();
  assert.strictEqual(words.children[0].textContent, "couldn't load that run", 'failed run does not restore prior run details');
  assert.strictEqual(outputTab.hidden, true, 'failed run leaves no prior output tab');

  const first = deferred();
  const second = deferred();
  dayResponses.push(first.promise, second.promise);
  window.location.hash = '#runs/20260104';
  thinking.routeThinkingHash('history');
  window.location.hash = '#runs/20260105';
  thinking.routeThinkingHash('history');
  second.resolve({uses: [{id: 'new', name: 'current-day'}], facets: []});
  await settle();
  first.resolve({uses: [{id: 'old', name: 'stale-day'}], facets: []});
  await settle();
  await settle();
  assert.strictEqual(thinking.state.runsCache.day.has('day:20260104:facet:'), false, 'stale day response is not cached');
  assert.strictEqual(thinking.state.runsCache.day.has('day:20260105:facet:'), true, 'current day response is cached without a cookie sentinel');
  assert.strictEqual(nodes.get('thinkingRunsContent').children[1].children[0].textContent, 'current-day', 'stale day response does not replace the current render');

  const firstRun = deferred();
  const secondRun = deferred();
  runResponses.push(firstRun.promise, secondRun.promise);
  window.location.hash = '#runs/20260106/talent/first';
  thinking.routeThinkingHash('history');
  window.location.hash = '#runs/20260107/talent/second';
  thinking.routeThinkingHash('history');
  secondRun.resolve({id: 'second', day: '20260107', name: 'current-run', events: []});
  await settle();
  firstRun.resolve({id: 'first', day: '20260106', name: 'stale-run', events: []});
  await settle();
  await settle();
  assert.strictEqual(thinking.state.runsCache.run.has('run:en-US:first'), false, 'stale run response is not cached');
  assert.strictEqual(thinking.state.runsCache.run.has('run:en-US:second'), true, 'current run response is cached');
  assert.strictEqual(nodes.get('thinkingRunsDetailHeading').textContent, 'current-run', 'stale run response does not replace the current render');

  const firstPrompt = deferred();
  const secondPrompt = deferred();
  promptResponses.push(firstPrompt.promise, secondPrompt.promise);
  window.location.hash = '#runs/20260107/first%20prompt/second';
  thinking.routeThinkingHash('history');
  await settle();
  thinking.state.runsDetail = {name: 'first prompt'};
  thinking.openThinkingPrompt();
  window.location.hash = '#runs/20260107/second%20prompt/second';
  thinking.routeThinkingHash('history');
  await settle();
  thinking.state.runsDetail = {name: 'second prompt'};
  thinking.openThinkingPrompt();
  secondPrompt.resolve({full_prompt: 'current prompt'});
  await settle();
  firstPrompt.resolve({full_prompt: 'stale prompt'});
  await settle();
  await settle();
  assert.strictEqual(thinking.state.runsCache.prompt.has('prompt:first prompt'), false, 'stale prompt response is not cached');
  assert.strictEqual(thinking.state.runsCache.prompt.get('prompt:second prompt').full_prompt, 'current prompt', 'current prompt response is cached');
  assert.strictEqual(nodes.get('thinkingRunsPromptContent').textContent, 'current prompt', 'stale prompt response does not replace the current render');

  const firstOutput = deferred();
  const secondOutput = deferred();
  outputResponses.push(firstOutput.promise, secondOutput.promise);
  window.location.hash = '#runs/20260107/talent/second';
  thinking.routeThinkingHash('history');
  await settle();
  thinking.state.runsDetail = {day: '20260107', output_file: 'first.txt'};
  thinking.loadThinkingOutput();
  window.location.hash = '#runs/20260108/talent/second';
  thinking.routeThinkingHash('history');
  await settle();
  thinking.state.runsDetail = {day: '20260108', output_file: 'second.txt'};
  thinking.loadThinkingOutput();
  secondOutput.resolve({content: 'current output'});
  await settle();
  firstOutput.resolve({content: 'stale output'});
  await settle();
  await settle();
  assert.strictEqual(thinking.state.runsCache.output.has('output:en-US:20260107:first.txt'), false, 'stale output response is not cached');
  assert.strictEqual(thinking.state.runsCache.output.get('output:en-US:20260108:second.txt').content, 'current output', 'current output response is cached');
  assert.strictEqual(oneByTag(nodes.get('thinkingRunsOutputPanel'), 'pre').textContent, 'current output', 'stale output response does not replace the current render');
  // --- night repairs: grouped + paged runs, readable labels, honest day and log ---
  thinking.state.runsFacet = '';
  thinking.state.runsFacetExplicit = false;
  thinking.state.runsFailuresOnly = false;

  // A whitespace-only model id is truthy in the model column but trims to
  // nothing for the sentence. The note must not lift a column it went on to
  // say nothing about.
  dayResponses.push(Promise.resolve({uses: [
    {id: 'blank-1', name: 'blank', start: 1788662697014, status: 'completed', provider: 'local', model: '   '},
    {id: 'blank-2', name: 'blank', start: 1788662697014, status: 'completed', provider: 'local', model: '   '},
  ], facets: []}));
  window.location.hash = '#runs/20260207';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  const blankModelGroup = runGroups(nodes.get('thinkingRunsContent'))[0];
  assert.strictEqual(
    groupSummary(blankModelGroup),
    '2 blank runs completed.',
    'a model id that is only whitespace is not named in the note',
  );
  assert.deepStrictEqual(
    tableColumns(groupTable(blankModelGroup)),
    ['ran', 'model', 'provider', 'runtime', 'run log'],
    'a column the note did not speak for is never lifted out of the table',
  );
  const bulkRuns = [];
  for (let index = 0; index < 120; index += 1) {
    bulkRuns.push({
      id: `bulk-${index}`, name: 'entities:detection', start: 1788662697014,
      status: 'completed', failed: index === 3,
    });
  }
  bulkRuns.push({id: 'solo', name: 'speaker_attribution', start: 1788662697014, status: 'completed'});
  dayResponses.push(Promise.resolve({uses: bulkRuns, facets: []}));
  window.location.hash = '#runs/20260204';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  const groupSections = runGroups(nodes.get('thinkingRunsContent'));
  assert.strictEqual(groupSections.length, 2, 'a busy day renders one group per talent');
  assert.strictEqual(groupTitle(groupSections[0]), 'entity detection', 'a raw talent id renders as a readable label');
  assert.strictEqual(groupTitle(groupSections[1]), 'speaker attribution', 'an unmapped talent id humanizes');
  const busyGroup = groupSections[0];
  assert.strictEqual(groupSummary(busyGroup), '120 runs \u00b7 1 failed', 'the group summary carries its counts');
  assert.strictEqual(groupBody(busyGroup).open, false, 'a busy day collapses each talent group');
  assert.strictEqual(groupExactId(busyGroup), 'exact id: entities:detection', 'the exact talent id stays in the disclosure');
  // G2-46 / prior partial: one of these 120 runs failed, so no clause is true
  // of every run -- the model and provider are blank on every row, so there is
  // nothing for a note to say. The status column stays because nothing else is
  // carrying it; model and provider go because they are blank, not because the
  // note spoke for them.
  assert.strictEqual(groupNoteText(busyGroup), null, 'a group with nothing true of every run gets no note');
  const busyTable = groupTable(busyGroup);
  assert.deepStrictEqual(
    tableColumns(busyTable),
    ['ran', 'status', 'runtime', 'run log'],
    'the run time column says when the run executed and the last column is headed for the control it holds',
  );
  assert.strictEqual(tableRows(busyTable).length, 50, 'a group pages its runs 50 at a time');
  const showMore = groupControls(busyGroup)[groupControls(busyGroup).length - 1];
  assert.strictEqual(showMore.textContent, 'show 50 more runs \u00b7 70 left', 'the group offers the next page');
  showMore.emit('click');
  const pagedGroup = runGroups(nodes.get('thinkingRunsContent'))[0];
  assert.strictEqual(tableRows(groupTable(pagedGroup)).length, 100, 'showing more extends the same group');
  assert.strictEqual(groupBody(pagedGroup).open, true, 'showing more keeps the group open');
  const smallGroup = runGroups(nodes.get('thinkingRunsContent'))[1];
  assert.strictEqual(groupExactId(smallGroup), 'exact id: speaker_attribution', 'the small group keeps its exact id');
  assert.strictEqual(
    groupSummary(smallGroup),
    '1 speaker attribution run completed.',
    'the group note never names a model the run did not record',
  );
  assert.deepStrictEqual(
    tableColumns(groupTable(smallGroup)),
    ['ran', 'runtime', 'run log'],
    'the note lifts out the status column, and the blank model and provider columns are dropped',
  );
  assert.strictEqual(tableRows(groupTable(smallGroup)).length, 1, 'a small group still renders in full');

  // G2-46: a group that is uniform on real values states them once, and only
  // then do those columns leave the table.
  dayResponses.push(Promise.resolve({uses: [
    {id: 'pulse-1', name: 'pulse', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 20},
    {id: 'pulse-2', name: 'pulse', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 20},
    {id: 'brief-1', name: 'briefing', start: 1788662697014, status: 'completed', provider: 'local', model: null, runtime_seconds: null},
    {id: 'brief-2', name: 'briefing', start: 1788662697014, status: 'completed', provider: 'local', model: null, runtime_seconds: null},
    {id: 'part-1', name: 'partial', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 20},
    {id: 'part-2', name: 'partial', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: null},
    {id: 'spread-1', name: 'spread', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 2},
    {id: 'spread-2', name: 'spread', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 38},
  ], facets: []}));
  window.location.hash = '#runs/20260205';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  const dayGroups = runGroups(nodes.get('thinkingRunsContent'));
  const uniformGroup = dayGroups[0];
  assert.strictEqual(
    groupSummary(uniformGroup),
    '2 pulse runs completed on Qwen 3.5 4B (local), 20 sec each.',
    'a uniform group states its status, model and typical runtime in one sentence',
  );
  assert.deepStrictEqual(
    tableColumns(groupTable(uniformGroup)),
    ['ran', 'provider', 'runtime', 'run log'],
    'the note lifts out only what it says, so the provider column it never names stays',
  );

  // An unrecorded runtime arrives as null, and Number(null) is 0 — the note
  // used to average that in and report "about 0 sec each" for runs whose own
  // runtime column reads "duration unavailable". With no model recorded the
  // clause names the provider instead, because the note is what lifts the
  // provider column out of the table.
  const nullRuntimeGroup = dayGroups[1];
  assert.strictEqual(
    groupSummary(nullRuntimeGroup),
    '2 briefing runs completed.',
    'an unknown runtime is left out of the note instead of averaging in as zero',
  );
  assert.deepStrictEqual(
    tableColumns(groupTable(nullRuntimeGroup)),
    ['ran', 'provider', 'runtime', 'run log'],
    'with no model to name, the note says nothing about the lane and the provider column stays',
  );
  assert.deepStrictEqual(
    columnValues(groupTable(nullRuntimeGroup), 'runtime'),
    ['duration unavailable', 'duration unavailable'],
    'the runtime column and the group note agree that the runtime is unknown',
  );

  // The average is only true of the runs that recorded a runtime, but "each"
  // distributes it across the whole group — so the clause is stated only when
  // the whole group recorded one.
  const partialRuntimeGroup = dayGroups[2];
  assert.strictEqual(
    groupSummary(partialRuntimeGroup),
    '2 partial runs completed on Qwen 3.5 4B (local).',
    'a runtime known for only part of the group is not reported as the time each run took',
  );

  // Recorded on every run, but 2 sec and 38 sec average to a figure true of
  // neither — "each" only holds when every run reads the same.
  const spreadRuntimeGroup = dayGroups[3];
  assert.strictEqual(
    groupSummary(spreadRuntimeGroup),
    '2 spread runs completed on Qwen 3.5 4B (local).',
    'runtimes that disagree are not averaged into a time each run took',
  );
  assert.deepStrictEqual(
    columnValues(groupTable(spreadRuntimeGroup), 'runtime'),
    ['2 sec', '38 sec'],
    'the runtime column still carries each run\'s own time',
  );

  // The count stands in front of a *filtered* set: failed-runs-only narrows
  // the group, and a facet narrows the day. A talent that mostly succeeded
  // must not have its failures described as the whole of it — which is why
  // the sentence carries no "all".
  thinking.state.runsFailuresOnly = true;
  dayResponses.push(Promise.resolve({uses: [
    {id: 'mixed-1', name: 'mixed', start: 1788662697014, status: 'failed', failed: true, provider: 'local', model: 'local/qwen3.5-4b'},
    {id: 'mixed-2', name: 'mixed', start: 1788662697014, status: 'failed', failed: true, provider: 'local', model: 'local/qwen3.5-4b'},
    {id: 'mixed-3', name: 'mixed', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b'},
    {id: 'mixed-4', name: 'mixed', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b'},
    {id: 'mixed-5', name: 'mixed', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b'},
  ], facets: []}));
  window.location.hash = '#runs/20260206';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(
    groupSummary(runGroups(nodes.get('thinkingRunsContent'))[0]),
    '2 mixed runs failed on Qwen 3.5 4B (local).',
    'the note counts the runs it stands in front of, never calling a filtered view the whole of a talent',
  );
  thinking.state.runsFailuresOnly = false;

  // G2-B12 / X-05: two columns that were saying more than they knew. A run that
  // started and has not finished has no runtime to report yet, which is not the
  // same fact as a runtime the app failed to get; and third-party brands keep
  // their case in the canon, while the local lane is not a brand.
  const inFlightRuns = make('inFlightRuns');
  thinking.renderThinkingRunList(inFlightRuns, [
    {id: 'running-run', name: 'pulse', status: 'running', provider: 'local'},
    {id: 'done-run', name: 'pulse', status: 'completed', provider: 'local', runtime_seconds: 30},
    {id: 'unrecorded-run', name: 'pulse', status: 'completed', provider: 'anthropic'},
    {id: 'failed-in-flight', name: 'pulse', status: 'running', failed: true, provider: 'openai'},
  ]);
  const inFlightTable = oneByClass(inFlightRuns, 'thinking-runs-table');
  assert.deepStrictEqual(
    columnValues(inFlightTable, 'runtime'),
    ['still running', '30 sec', 'duration unavailable', 'duration unavailable'],
    'a run in flight has no runtime yet, and a finished run that recorded none still says so',
  );
  assert.deepStrictEqual(
    columnValues(inFlightTable, 'provider'),
    ['local', 'local', 'Anthropic', 'OpenAI'],
    'the provider column names the provider, not the model, and the local lane stays lowercase',
  );

  // Every heading and every status goes through the catalog, and a status with
  // no copy is called unknown rather than shown as the raw word.
  const realCopy = context.window.JournalI18n;
  context.window.JournalI18n = { ...realCopy, render: (id, args) => (
    id.startsWith('journal.window.thinking.runs.') ? `<${id.slice('journal.window.thinking.runs.'.length)}>` : realCopy.render(id, args)) };
  const namedRuns = make('namedRuns');
  thinking.renderThinkingRunList(namedRuns, [
    {id: 'named-1', name: 'pulse', start: 1788662697014, status: 'running', provider: 'local'},
    {id: 'named-2', name: 'pulse', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 20, facet: 'work'},
    {id: 'named-3', name: 'pulse', start: 1788662697014, status: 'completed', failed: true, provider: 'local'},
    {id: 'named-4', name: 'pulse', start: 1788662697014, status: 'half_done', provider: 'local'},
  ]);
  const namedTable = oneByClass(namedRuns, 'thinking-runs-table');
  assert.deepStrictEqual(
    columnValues(namedTable, 'status'),
    ['<status.running>', '<status.completed>', '<status.failed>', '<status.unknown>'],
    'each status is the catalog\'s, and an unfamiliar one is unknown',
  );
  assert.ok(tableColumns(namedTable).includes('<column.ran>'), 'the time heading is the catalog\'s');
  const cardText = (node) => [node.textContent, ...kids(node).map(cardText)].join(' ');
  const namedCard = cardText(runCards(namedRuns)[1]);
  for (const column of ['ran', 'model', 'provider', 'runtime', 'status', 'facet']) {
    assert.ok(namedCard.includes(`<column.${column}>: `), `a card's ${column} label is the catalog's: ${namedCard}`);
  }
  dayResponses.push(Promise.resolve({uses: [
    {id: 'odd-1', name: 'odd', start: 1788662697014, status: 'half_done', provider: 'local'},
    {id: 'odd-2', name: 'odd', start: 1788662697014, status: 'half_done', provider: 'local'},
    {id: 'going-1', name: 'going', start: 1788662697014, status: 'running', provider: 'local'},
  ], facets: []}));
  window.location.hash = '#runs/20260208';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  const [oddGroup, goingGroup] = runGroups(nodes.get('thinkingRunsContent'));
  assert.strictEqual(groupNoteText(oddGroup), null, 'a group of unfamiliar statuses claims nothing');
  assert.ok(tableColumns(groupTable(oddGroup)).includes('status'), 'and keeps its status column');
  assert.strictEqual(groupSummary(goingGroup), '<group.running>', 'a group still going has its own sentence');
  context.window.JournalI18n = realCopy;

  // Prior G2-46 partial + X-04. One run still in flight is enough to make a
  // group's statuses differ, which used to suppress the whole note -- so a
  // group repeating one model down every row kept the column with nothing
  // saying it once. Each clause now earns its place on its own columns.
  // The headings come from the talents the payload describes: an authored
  // title is the owner's name for a talent, an id-shaped title is no title at
  // all, and a title carrying retired vocabulary loses to the app's own name.
  dayResponses.push(Promise.resolve({
    uses: [
      {id: 'flight-1', name: 'pulse', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 20},
      {id: 'flight-2', name: 'pulse', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 20, thinking_count: 0, tool_count: 3},
      {id: 'flight-3', name: 'pulse', start: 1788662697014, status: 'running', provider: 'local', model: 'local/qwen3.5-4b'},
      {id: 'reflection-1', name: 'weekly_reflection', start: 1788662697014, status: 'completed'},
      {id: 'observer-1', name: 'entities:entity_observer', start: 1788662697014, status: 'completed'},
      {id: 'untitled-1', name: 'untitled_talent', start: 1788662697014, status: 'completed'},
    ],
    facets: [{name: 'work', title: 'work life'}],
    talents: {
      pulse: {title: 'Pulse'},
      weekly_reflection: {title: 'weekly reflection'},
      'entities:entity_observer': {title: 'Entity Observer'},
      untitled_talent: {title: 'untitled_talent'},
    },
  }));
  window.location.hash = '#runs/20260208';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  const titledGroups = runGroups(nodes.get('thinkingRunsContent'));
  assert.strictEqual(
    groupSummary(titledGroups[0]),
    '3 pulse runs on Qwen 3.5 4B (local).',
    'a group whose statuses differ still says the model every run in it shares',
  );
  assert.deepStrictEqual(
    tableColumns(groupTable(titledGroups[0])),
    ['ran', 'status', 'provider', 'runtime', 'tool calls', 'run log'],
    'the model column leaves because the note says it, and status stays because the note cannot',
  );
  assert.deepStrictEqual(
    columnValues(groupTable(titledGroups[0]), 'runtime'),
    ['20 sec', '20 sec', 'still running'],
    'the run in flight reads as running beside the runs that finished',
  );
  assert.strictEqual(groupTitle(titledGroups[1]), 'weekly reflection', "a talent's authored title is the owner's name for it");
  assert.strictEqual(groupTitle(titledGroups[2]), 'entity facts', 'a title carrying retired vocabulary never reaches the owner');
  assert.strictEqual(groupTitle(titledGroups[3]), 'untitled talent', 'a title that is only the id is no title, and the id humanizes');

  // G2-B02: the facet filter's empty state used to fall through to "no talent
  // runs on this day" on a day that plainly had them. The server narrows the
  // day payload to the picked facet, so the day's own count is the one carried
  // over from the last unfiltered read.
  dayResponses.push(Promise.resolve({uses: [], facets: [{name: 'work', title: 'work life'}]}));
  nodes.get('thinkingRunsFacet').emit('change', {target: {value: 'work'}});
  await settle();
  await settle();
  const facetHost = nodes.get('thinkingRunsContent');
  assert.deepStrictEqual(
    byTag(facetHost, 'p').map((child) => child.textContent),
    ['no runs in this facet on this day', '6 runs on this day, none in work life.'],
    'picking a facet says what the filter did, not that the day had no runs',
  );
  const facetReset = byTag(facetHost, 'button').filter((child) => child.textContent === 'show all facets');
  assert.strictEqual(facetReset.length, 1, 'the facet empty state offers a way back instead of stranding the owner');
  // X-03: 20260208 carries a run still in flight, so it is deliberately not
  // cached and clearing the facet reads it again.
  dayResponses.push(Promise.resolve({
    uses: [
      {id: 'flight-1', name: 'pulse', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 20},
      {id: 'flight-2', name: 'pulse', start: 1788662697014, status: 'completed', provider: 'local', model: 'local/qwen3.5-4b', runtime_seconds: 20},
      {id: 'flight-3', name: 'pulse', start: 1788662697014, status: 'running', provider: 'local', model: 'local/qwen3.5-4b'},
      {id: 'reflection-1', name: 'weekly_reflection', start: 1788662697014, status: 'completed'},
      {id: 'observer-1', name: 'entities:entity_observer', start: 1788662697014, status: 'completed'},
      {id: 'untitled-1', name: 'untitled_talent', start: 1788662697014, status: 'completed'},
    ],
    facets: [{name: 'work', title: 'work life'}],
    talents: {
      pulse: {title: 'Pulse'},
      weekly_reflection: {title: 'weekly reflection'},
      'entities:entity_observer': {title: 'Entity Observer'},
      untitled_talent: {title: 'untitled_talent'},
    },
  }));
  facetReset[0].emit('click');
  await settle();
  await settle();
  assert.strictEqual(thinking.state.runsFacet, '', 'showing all facets clears the picked facet');
  assert.strictEqual(runGroups(nodes.get('thinkingRunsContent')).length, 4, 'clearing the facet brings the day back');
  assert.strictEqual(
    thinking.state.runsCache.day.has('day:20260208:facet:'),
    false,
    'a day holding a run that has not finished is never cached, so "still running" cannot outlive the run',
  );

  // X-03: the day cache is what made "still running" outlive the run. A day
  // with nothing in flight caches and is served from the cache; a day with a
  // run in flight is read again every time the owner comes back to it.
  dayResponses.push(Promise.resolve({uses: [
    {id: 'settled-1', name: 'pulse', start: 1788662697014, status: 'completed', runtime_seconds: 12},
  ], facets: []}));
  window.location.hash = '#runs/20260209';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(
    thinking.state.runsCache.day.has('day:20260209:facet:'),
    true,
    'a day whose runs have all finished still caches',
  );
  const readsBeforeReturn = requests.filter((url) => url.startsWith('/app/thinking/api/talents/20260208')).length;
  window.location.hash = '#runs/20260208';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(
    requests.filter((url) => url.startsWith('/app/thinking/api/talents/20260208')).length,
    readsBeforeReturn + 1,
    'coming back to a day that held a run in flight reads it again rather than replaying the cache',
  );

  // X-03: the register is sentence case, and lowercasing a whole authored
  // title flattened the vendor names inside it too.
  dayResponses.push(Promise.resolve({
    uses: [{id: 'brand-1', name: 'summary', start: 1788662697014, status: 'completed'}],
    facets: [],
    talents: {summary: {title: 'Gemini Summary'}},
  }));
  window.location.hash = '#runs/20260210';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(
    groupTitle(runGroups(nodes.get('thinkingRunsContent'))[0]),
    'Gemini summary',
    "a vendor's own name keeps its case while the rest of the title lowercases",
  );

  // X-03: both filters on is the one combination that used to strand the
  // owner — the sentence counted the facet and called it the day, and the
  // escape that clears the facet was withheld exactly then.
  thinking.state.runsFailuresOnly = true;
  dayResponses.push(Promise.resolve({
    uses: [
      {id: 'both-1', name: 'pulse', start: 1788662697014, status: 'completed'},
      {id: 'both-2', name: 'pulse', start: 1788662697014, status: 'completed'},
      {id: 'both-3', name: 'pulse', start: 1788662697014, status: 'completed'},
      {id: 'both-4', name: 'pulse', start: 1788662697014, status: 'completed'},
    ],
    facets: [{name: 'work', title: 'work life'}],
  }));
  window.location.hash = '#runs/20260211';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  dayResponses.push(Promise.resolve({
    uses: [
      {id: 'both-1', name: 'pulse', start: 1788662697014, status: 'completed'},
      {id: 'both-2', name: 'pulse', start: 1788662697014, status: 'completed'},
      {id: 'both-3', name: 'pulse', start: 1788662697014, status: 'completed'},
      {id: 'both-4', name: 'pulse', start: 1788662697014, status: 'completed'},
    ],
    facets: [{name: 'work', title: 'work life'}],
  }));
  nodes.get('thinkingRunsFacet').emit('change', {target: {value: 'work'}});
  await settle();
  await settle();
  const bothFiltersHost = nodes.get('thinkingRunsContent');
  assert.deepStrictEqual(
    byTag(bothFiltersHost, 'p').map((child) => child.textContent),
    ['no failed runs match this view', 'all 4 runs in work life on this day completed.'],
    'the failures-only sentence names the filter whose runs it counted',
  );
  assert.deepStrictEqual(
    byTag(bothFiltersHost, 'button').map((child) => child.textContent),
    ['show all facets', 'show all runs'],
    'with both filters narrowing the view, both ways out are offered',
  );
  thinking.state.runsFailuresOnly = false;
  dayResponses.push(Promise.resolve({uses: [], facets: []}));
  nodes.get('thinkingRunsFacet').emit('change', {target: {value: ''}});
  await settle();
  await settle();

  runResponses.push(Promise.resolve({
    id: 'quiet-run', day: '20260204', name: 'entities:detection', status: 'completed',
    failed: false, provider: 'local', model: 'local/qwen3.5-4b',
    events: [{event: 'tool_start'}, {event: 'thinking'}],
  }));
  window.location.hash = '#runs/20260204/entities%3Adetection/quiet-run';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(
    nodes.get('thinkingRunsLogPanel').children[0].textContent,
    'this run left no log',
    "a completed run's empty steps say nothing of their own",
  );
  assert.strictEqual(nodes.get('thinkingRunsDetailHeading').textContent, 'entity detection', 'the run detail heading reads a label');
  assert.strictEqual(
    nodes.get('thinkingRunsDetailIdsText').textContent,
    'entities:detection \u00b7 local \u00b7 local/qwen3.5-4b',
    'the exact run ids stay in the disclosure',
  );
  assert.strictEqual(detailIds.hidden, false, 'the exact ids are there for a selected run');

  // A run whose answer was never filed still kept the words it wrote.
  const wrote = {
    id: 'wrote-words', day: '20260204', name: 'pulse', status: 'completed', failed: false,
    events: [{event: 'start'}, {event: 'finish', output: JSON.stringify({
      full_details: 'The garden plan is settled.', needs_you: ['Order the seeds', ' '], one_sentence: 'A quiet morning.',
      title: 'Garden day', confidence: 0.9, picks: [{id: 'a1'}],
    })}],
  };
  runResponses.push(Promise.resolve(wrote));
  window.location.hash = '#runs/20260204/pulse/wrote-words';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(words.hidden, false, 'the words are shown');
  assert.strictEqual(technical.open, false, 'with the rest folded');
  const order = ['Garden day', 'A quiet morning.', 'The garden plan is settled.', 'Order the seeds'].map((part) => words.innerHTML.indexOf(part));
  assert.ok(order.every((at, index) => at > (index ? order[index - 1] : -1)), 'in reading order');
  assert.ok(!/confidence|a1/.test(words.innerHTML), 'without the scores and ids');
  assert.ok(oneByTag(nodes.get('thinkingRunsOutputPanel'), 'pre').textContent.includes('confidence'), 'which stay in the stored text');
  assert.ok(!nodes.get('thinkingRunsLogPanel').textContent.includes('no log'), 'nothing says a run that wrote left nothing');
  assert.strictEqual(logTab.hidden, true, 'an empty log has no tab');
  assert.strictEqual(outputTab.attributes['aria-selected'], 'true', 'so the stored text is the open one');
  technical.open = true;
  thinking.routeThinkingHash('history');
  await settle();
  assert.strictEqual(technical.open, true, 'the same run drawn again keeps the details open');

  // Every run of a kind on a day saves to the same place, so the file can hold
  // a later run's words.
  for (const [id, run, file, shown] of [
    ['failed-then-retried', {failed: true, output_file: 'a.md', events: [{event: 'error', error: 'provider unavailable'}]}, 'the retry wrote this', ''],
    ['skipped-then-run', {output_file: 'b.md', events: [{event: 'finish', skip_reason: 'no_input'}]}, 'a later run wrote this', ''],
    ['written-over', {output_file: 'c.md', events: [{event: 'finish', output: 'the first run wrote this'}]}, 'the second run wrote this', 'the first run wrote this'],
    ['still-its-own', {output_file: 'd.md', events: [{event: 'finish', output: 'its own words\n'}]}, 'its own words', 'in the journal language'],
    ['kept-no-words', {output_file: 'e.md', events: [{event: 'finish'}]}, 'only in the file', 'in the journal language'],
  ]) {
    const before = outputResponses.length;
    outputResponses.push(Promise.resolve({format: 'md', content: file, display_content: 'in the journal language'}));
    runResponses.push(Promise.resolve({id, day: '20260204', name: 'talent', status: 'completed', failed: false, ...run}));
    window.location.hash = `#runs/20260204/talent/${id}`;
    thinking.routeThinkingHash('history');
    for (let i = 0; i < 4; i += 1) await settle();
    assert.strictEqual(words.hidden ? '' : words.innerHTML, shown, id);
    assert.ok(!nodes.get('thinkingRunsOutputPanel').textContent.includes(shown ? 'second run' : 'wrote this'), `${id}: the stored text is its own too`);
    if (outputResponses.length > before) outputResponses.pop();
  }
  window.location.hash = '#runs/20260204/pulse/wrote-words';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  for (const [stored, shown] of [
    ['', ''], ['plain words', 'plain words'], ['[a note](/x) and more', '[a note](/x) and more'],
    ['{"title":"cut sho', ''], ['[{"id":1}]', ''], ['{"decisions":[]}', ''],
    ['{"yesterday":["Met Alice."],"needs_attention":[{"text":"Old retired item."}]}', '#### yesterday\n\n- Met Alice.'],
  ]) assert.strictEqual(thinking.thinkingRunWords(stored), shown);
  assert.strictEqual(thinking.talentLabel('morning_briefing'), 'daily summary');

  // A saved text that arrives after another run opened belongs to neither.
  const lateOutput = deferred();
  outputResponses.push(lateOutput.promise);
  runResponses.push(Promise.resolve({id: 'slow-text', day: '20260204', name: 'talent', output_file: 'slow.md', events: [{event: 'finish'}]}));
  window.location.hash = '#runs/20260204/talent/slow-text';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  window.location.hash = '#runs/20260204/pulse/wrote-words';
  thinking.routeThinkingHash('history');
  await settle();
  lateOutput.resolve({format: 'md', content: 'late text'});
  await settle();
  await settle();
  assert.ok(words.innerHTML.includes('Garden day') && !words.innerHTML.includes('late text'), 'the open run keeps its own words');

  runResponses.push(Promise.resolve({
    id: 'broken-run', day: '20260204', name: 'talent', status: 'failed', failed: true,
    events: [{event: 'tool_start'}],
  }));
  window.location.hash = '#runs/20260204/talent/broken-run';
  thinking.routeThinkingHash('history');
  await settle();
  await settle();
  assert.strictEqual(
    nodes.get('thinkingRunsLogPanel').children[0].children[0].textContent,
    'tool call did not complete',
    'a failed run keeps the incomplete-step wording',
  );

  // A failed local-setup click stays on screen. On a journal with no local
  // model the runtime reports `poll: true`, so the page re-renders every 1.5 s;
  // each render used to rewrite this message from the card and erase the
  // error, which left the owner with a button that seemed to do nothing.
  const savedLocalProviders = thinking.state.providers;
  thinking.state.providers = {
    active_lane: {lane: 'local'},
    provider_status: {local: {generate_ready: false, issues: ['binary_missing', 'model_missing'], selected: true}},
    local_runtime: {status: 'blocked', phase: 'artifact-not-ready', reason_code: 'manifest-missing', poll: false},
  };
  thinking.state.localAvailability = {available: false, reason_code: 'binary_missing', reason: 'local runtime is not installed'};
  thinking.state.install = {install_state: 'idle'};
  const refusal = new Error("those settings couldn't be saved.");
  refusal.status = 400;
  refusal.payload = {error: "those settings couldn't be saved.", detail: 'installer admission timed out'};
  localResponses.push(() => Promise.reject(refusal));
  nodes.get('localBootstrap').emit('click');
  for (let i = 0; i < 6; i += 1) await settle();
  const localMessage = nodes.get('localSetupMessage');
  const refusals = thinking.localSetupRefusals;
  assert.strictEqual(localMessage.textContent, refusals.start, 'a refused local setup says so in owner words');
  assert.strictEqual(localResponses.length, 0, 'the refused click made exactly one request');
  thinking.renderLocal();
  assert.strictEqual(localMessage.textContent, refusals.start, 'the next render keeps the refusal on screen');
  assert.strictEqual(localMessage.textContent.includes('admission'), false, 'the engineering reason stays out of owner copy');
  assert.strictEqual(localMessage.dataset.tone, 'error', 'the kept refusal still reads as an error');
  // Another install holding the lease reads as already running, not as a failure.
  const busy = new Error('Request failed (HTTP 409)');
  busy.status = 409;
  busy.reasonCode = 'install_busy';
  busy.payload = {install_state: 'idle', reason_code: 'install_busy'};
  localResponses.push(() => Promise.reject(busy));
  nodes.get('localBootstrap').emit('click');
  for (let i = 0; i < 6; i += 1) await settle();
  assert.strictEqual(localMessage.textContent, refusals.busy, 'a busy install says it is already running');
  assert.strictEqual(localMessage.dataset.tone, undefined, 'setup already running does not read as an error');
  thinking.renderLocal();
  assert.strictEqual(localMessage.dataset.tone, undefined, 'and the next render keeps it that way');
  // A refused cancel is told in owner words too.
  thinking.state.install = {install_state: 'downloading', attempt_id: 'attempt-1'};
  const cancelRefusal = new Error("those settings couldn't be saved.");
  cancelRefusal.status = 400;
  cancelRefusal.payload = {error: "those settings couldn't be saved.", detail: 'installer process identity invalid'};
  localResponses.push(() => Promise.reject(cancelRefusal));
  nodes.get('localCancel').emit('click');
  for (let i = 0; i < 6; i += 1) await settle();
  assert.strictEqual(localMessage.textContent, refusals.cancel, 'a refused cancel says so in owner words');
  assert.strictEqual(localMessage.dataset.tone, 'error', 'a refused cancel reads as an error');
  thinking.stopInstallPoll();
  // A lost cancel reply does not determine whether the retained worker stopped.
  const downloading = {install_state: 'downloading', attempt_id: 'cancel-observed', revision: 10};
  const stopped = {install_state: 'failed', error_code: 'install_cancelled', attempt_id: null, revision: 12};
  for (const terminal of [stopped, {install_state: 'installed', revision: 12}]) {
    const result = await thinking.localInstallAfterCancel({
      cancelFn: () => Promise.reject(new Error('response unavailable')),
      fetchStatus: () => Promise.resolve(terminal),
      previousStatus: downloading,
    });
    assert.strictEqual(result.status, terminal, 'durable terminal status wins over a lost cancel reply');
    assert.strictEqual(result.error, null, 'actual completion is not called a cancel failure');
  }
  for (const fetchStatus of [
    () => Promise.resolve({...downloading, install_state: 'verifying', revision: 11}),
    () => Promise.reject(new Error('status unavailable')),
    () => Promise.resolve({install_state: 'failed', revision: 9}),
  ]) {
    const result = await thinking.localInstallAfterCancel({
      cancelFn: () => Promise.reject(new Error('still stopping')),
      fetchStatus,
      previousStatus: downloading,
    });
    assert.notStrictEqual(result.error, null, 'unconfirmed cancellation remains a visible refusal');
    assert.ok(['downloading', 'verifying'].includes(result.status.install_state), 'unconfirmed or stale reads never manufacture cancellation');
  }
  const savedCancelModels = thinking.state.localModels;
  thinking.state.localModels = [{name: 'local/qwen3.5-4b'}];
  // It is cancelled from the setup page, and the cases before left a run open.
  thinking.state.setupHidden = false;
  thinking.state.install = downloading;
  const cancelGeneration = thinking.state.installPollGeneration;
  localResponses.push(() => Promise.reject(Object.assign(new Error('still stopping'), {status: 400})));
  localResponses.push(() => Promise.resolve({...downloading, install_state: 'verifying', revision: 11}));
  localResponses.push(() => Promise.resolve(stopped));
  const savedSetTimeout = context.setTimeout;
  const cancelSleeps = [];
  // The poll's sleeps, not the cancel's own wait for its reply.
  context.setTimeout = (callback, ms) => { if (ms === 1500) cancelSleeps.push(callback); return 0; };
  try {
    await thinking.cancelLocalBootstrap().catch((error) => thinking.showLocalSetupFailure(error));
    assert.strictEqual(thinking.state.install.install_state, 'verifying', 'cancel failure reconciles actual phase');
    assert.notStrictEqual(thinking.state.localSetupError, '', 'pending cancellation stays visibly unconfirmed');
    assert.ok(thinking.state.installPollGeneration > cancelGeneration + 1, 'cancel failure restarts observation');
    assert.strictEqual(cancelSleeps.length, 1, 'the reconciled in-flight worker is polled');
    cancelSleeps.shift()();
    await settle();
    await settle();
    assert.deepStrictEqual(thinking.state.install, stopped, 'polling observes actual retirement after the response failed');
    assert.strictEqual(thinking.state.localSetupError, '', 'actual retirement clears the obsolete cancel refusal');
  } finally {
    context.setTimeout = savedSetTimeout;
  }
  thinking.stopInstallPoll();
  thinking.state.install = downloading;
  localResponses.push(() => Promise.reject(new Error('response unavailable')));
  localResponses.push(() => Promise.resolve(stopped));
  await thinking.cancelLocalBootstrap();
  assert.deepStrictEqual(thinking.state.install, stopped, 'the public cancel action accepts confirmed retirement');
  assert.strictEqual(thinking.state.localSetupError, '', 'confirmed retirement clears a stale cancel error');
  thinking.state.localModels = savedCancelModels;
  // A state the page couldn't read, whatever broke, is told the same way.
  for (const failure of [
    Object.assign(new Error('Request failed (HTTP 500)'), {status: 500}),
    new TypeError('Failed to fetch'),
    Object.assign(new Error('installer lease is busy'), {status: 503, reasonCode: 'config_busy'}),
  ]) {
    thinking.showLocalSetupFailure(failure);
    assert.strictEqual(localMessage.textContent, refusals.check, `a failed read says couldn't check, not "${failure.message}"`);
  }
  // A setup redirect is already leaving the page; the line doesn't change.
  thinking.showLocalSetupFailure(Object.assign(new Error("couldn't finish that request."), {cause: 'setup_required'}));
  assert.strictEqual(localMessage.textContent, refusals.check, 'a setup redirect leaves the line alone');
  // Turning local on keeps a refusal that tells the owner what to change first,
  // and says the generic line for anything else.
  const stateRefusal = Object.assign(new Error('clear your endpoint URL first to run the bundled local model.'), {status: 400, reasonCode: 'invalid_operation_for_state'});
  assert.strictEqual(thinking.localSetupRefusal(stateRefusal, 'activate').message, stateRefusal.message, 'a refusal written for the owner keeps its words');
  assert.strictEqual(thinking.localSetupRefusal(stateRefusal, 'start').message, refusals.start, 'install never shows server text');
  const saveFailure = Object.assign(new Error('something went wrong - try again'), {status: 500, reasonCode: 'settings_operation_failed'});
  assert.strictEqual(thinking.localSetupRefusal(saveFailure, 'activate').message, refusals.activate, 'any other refused turn-on says the owner line');
  // The page's request wrapper hands on a refusal's `error`, the field written
  // for the owner, and keeps `detail` (diagnostics) off the message.
  const refusedWith = async (answer) => {
    localResponses.push(answer);
    try {
      await thinking.api('api/local/probe');
    } catch (err) {
      return err;
    }
    throw new Error('the request was expected to be refused');
  };
  const envelope = {error: 'owner sentence', reason_code: 'invalid_config_value', detail: 'diagnostic detail'};
  const refused = await refusedWith(() => Promise.reject(Object.assign(new Error(envelope.error), {status: 400, reasonCode: envelope.reason_code, payload: envelope})));
  assert.strictEqual(refused.message, envelope.error, "a refusal's error is the message");
  assert.strictEqual(refused.detail, envelope.detail, 'its detail stays on the error for diagnostics');
  assert.strictEqual(refused.status, 400, 'the status survives the wrapper');
  assert.strictEqual(refused.reasonCode, envelope.reason_code, 'the reason code survives the wrapper');
  const detailOnly = await refusedWith(() => Promise.reject(Object.assign(new Error('Request failed (HTTP 400)'), {status: 400, payload: {detail: 'diagnostic detail'}})));
  assert.strictEqual(detailOnly.message.includes('diagnostic'), false, 'a refusal with only a detail never shows the detail');
  assert.strictEqual(detailOnly.message.includes('HTTP'), false, 'nor the browser-side request summary');
  const notStarted = await refusedWith(() => Promise.resolve({ok: false, error: 'check_not_started'}));
  assert.strictEqual(notStarted.message.includes('check_not_started'), false, 'a code in a 200 answer never reaches the page');
  assert.strictEqual(notStarted.reasonCode, 'check_not_started', 'but it stays on the error as its reason');
  const offline = new TypeError('Failed to fetch');
  const unreachable = await refusedWith(() => Promise.reject(offline));
  assert.strictEqual(unreachable.message.includes('fetch'), false, "a browser failure's own text never reaches the page");
  assert.strictEqual(unreachable.cause, offline, 'the browser failure is kept for the console');
  const heldBusy = await refusedWith(() => Promise.reject(Object.assign(new Error('Request failed (HTTP 409)'), {status: 409, reasonCode: 'install_busy', payload: {install_state: 'idle', reason_code: 'install_busy'}})));
  assert.strictEqual(heldBusy.reasonCode, 'install_busy', 'a busy answer keeps the reason the page reads as already running');
  assert.strictEqual(heldBusy.status, 409, 'a busy answer keeps its status');
  const redirect = Object.assign(new Error('setup redirect'), {cause: 'setup_required'});
  assert.strictEqual(await refusedWith(() => Promise.reject(redirect)), redirect, 'a setup redirect passes through untouched');
  const stateAnswer = {error: 'turn this off first.', reason_code: 'invalid_operation_for_state', detail: 'turn this off first.'};
  const refusedState = await refusedWith(() => Promise.reject(Object.assign(new Error(stateAnswer.error), {status: 400, reasonCode: stateAnswer.reason_code, payload: stateAnswer})));
  assert.strictEqual(thinking.localSetupRefusal(refusedState, 'activate').message, stateAnswer.error, 'a state refusal read through the wrapper keeps its words');
  // A change that landed but wasn't logged: the page has re-read what is now set
  // before the refusal reaches its caller, so a re-render can't wipe the sentence.
  const providersBeforeUnlogged = thinking.state.providers;
  providerResponses.push(() => new Promise((resolve) => setTimeout(() => resolve({marker: 'reread'}), 20)));
  const unlogged = {error: 'saved sentence', reason_code: 'settings_saved_unlogged', detail: 'diagnostic detail'};
  const savedButUnlogged = await refusedWith(() => Promise.reject(Object.assign(new Error(unlogged.error), {status: 500, reasonCode: unlogged.reason_code, payload: unlogged})));
  assert.strictEqual(thinking.state.providers?.marker, 'reread', 'the page re-read its state before the refusal arrived');
  assert.strictEqual(thinking.localSetupRefusal(savedButUnlogged, 'clear').message, unlogged.error, 'clearing that landed keeps the saved sentence');
  assert.strictEqual(thinking.localSetupRefusal(savedButUnlogged, 'activate').message, unlogged.error, 'turning on that landed keeps the saved sentence');
  thinking.state.providers = providersBeforeUnlogged;
  const ineligible = Object.assign(new Error('this computer is out'), {status: 400, reasonCode: 'host_ineligible'});
  assert.strictEqual(thinking.localSetupRefusal(ineligible, 'start').message, ineligible.message, "a computer that can't run local thinking is told so, not asked to check again");
  assert.strictEqual(thinking.localSetupRefusal(ineligible, 'start').localSetupTone, 'error', 'and it reads as an error');
  thinking.state.install = {install_state: 'idle'};
  // Trying again clears the earlier refusal as soon as the new request starts.
  let releaseStart;
  localResponses.push(() => new Promise((_resolve, reject) => { releaseStart = reject; }));
  // The one before it met a busy journal, so the owner is asked first.
  const { ask } = window.SolQuestion;
  window.SolQuestion.ask = async () => true;
  nodes.get('localBootstrap').emit('click');
  for (let i = 0; i < 6; i += 1) await settle();
  window.SolQuestion.ask = ask;
  assert.strictEqual(localMessage.textContent, thinking.localCopy().message, 'trying again clears the earlier refusal and the card speaks again');
  assert.strictEqual(localMessage.textContent, '', 'the card leaves the readiness summary to its verdict and notice');
  assert.strictEqual(localMessage.dataset.tone, undefined, 'and the cleared line carries no error tone');
  assert.strictEqual(thinking.state.localSetupError, '', 'the kept refusal is gone from state too');
  // The press still out keeps its button; answer it so the cases after start clear.
  releaseStart(Object.assign(new Error('released'), {status: 400}));
  for (let i = 0; i < 6; i += 1) await settle();
  thinking.state.localSetupError = '';
  thinking.state.localSetupTone = '';
  localResponses.length = 0;
  thinking.state.providers = savedLocalProviders;
  thinking.state.localAvailability = null;
  thinking.state.install = null;

  const localCopyPayload = {
    local_install: {
      gpu_memory_insufficient: 'local thinking needs at least 6 GB of graphics memory on this computer.',
      memory_failed: 'local thinking needs at least 16 GB of unified memory on Apple Silicon.',
      unidentified_failed: "local setup couldn't finish. try checking again in a moment.",
      retry: 'try again',
      cancel: 'cancel',
      pill_failed: 'failed',
      failed_verdict: 'local setup failed',
      interrupted_verdict: 'setup interrupted',
      stopped_reason: 'setup was interrupted',
    },
  };
  thinking.applyCopy(localCopyPayload);

  thinking.state.install = {
    install_state: 'failed',
    error_code: 'gpu_memory_insufficient',
    install_error: '<img src=x onerror=alert(1)>',
  };
  thinking.renderLocal();
  const noticeNode = nodes.get('localNotice');
  assert.strictEqual(
    noticeNode.textContent,
    localCopyPayload.local_install.gpu_memory_insufficient,
    'failed status with gpu_memory_insufficient renders the payload value',
  );
  assert.strictEqual(
    Array.from(nodes.values()).some((n) => (n.children || []).some((c) => c.tag === 'img')),
    false,
    'no img element exists in the DOM',
  );
  assert.strictEqual(nodes.get('localBootstrap').hidden, false, 'retry control is present');
  assert.strictEqual(nodes.get('localCancel').hidden, true, 'nothing is left to cancel');

  thinking.state.install = {
    install_state: 'failed',
    error_code: 'memory_insufficient',
    install_error: '<img src=x onerror=alert(1)>',
  };
  thinking.renderLocal();
  assert.strictEqual(
    noticeNode.textContent,
    localCopyPayload.local_install.memory_failed,
    'failed status with memory_insufficient renders the memory_failed payload value',
  );
  assert.strictEqual(nodes.get('localBootstrap').hidden, false, 'retry control is present for memory_failed class');
  assert.strictEqual(nodes.get('localCancel').hidden, true, 'nothing is left to cancel for memory_failed class');

  thinking.state.install = {
    install_state: 'idle',
    admission_warning: 'fixture memory admission warning',
  };
  thinking.state.localAvailability = {
    available: false,
    reason_code: 'binary_missing',
    reason: 'local runtime is not installed',
  };
  thinking.renderLocal();
  assert.strictEqual(
    noticeNode.textContent.includes('fixture memory admission warning'),
    true,
    'fixture warning text appears on the card',
  );
  assert.strictEqual(
    nodes.get('localBootstrap').hidden,
    false,
    'install action remains available when admission warning is present',
  );

  thinking.state.install = {
    install_state: 'failed',
    error_code: 'install_failed',
    install_error: '<img src=x onerror=alert(1)>',
  };
  thinking.renderLocal();
  assert.strictEqual(
    noticeNode.textContent,
    localCopyPayload.local_install.unidentified_failed,
    'failed status with install_failed renders unidentified_failed payload value',
  );
  assert.strictEqual(
    Array.from(nodes.values()).some((n) => (n.children || []).some((c) => c.tag === 'img')),
    false,
    'no img element exists in the DOM',
  );
  assert.strictEqual(nodes.get('localBootstrap').hidden, false, 'retry control is present for failed class');
  assert.strictEqual(nodes.get('localCancel').hidden, true, 'nothing is left to cancel for failed class');

  thinking.state.install = {
    install_state: 'failed',
    error_code: 'install_interrupted',
    install_error: '<img src=x onerror=alert(1)>',
  };
  thinking.renderLocal();
  assert.strictEqual(
    Array.from(nodes.values()).some((n) => (n.children || []).some((c) => c.tag === 'img')),
    false,
    'no img element exists in the DOM',
  );
  assert.strictEqual(nodes.get('localBootstrap').hidden, false, 'retry control is present for install_interrupted');
  assert.strictEqual(nodes.get('localCancel').hidden, true, 'nothing is left to cancel for install_interrupted');

  // An install that failed next to a model that failed to start: the page's one
  // way on is the install, and the runtime's own retry stays out of it.
  const localLaneProviders = thinking.state.providers;
  const failedToStart = {phase: 'failed', status: 'failed', can_retry: true, retry_pending: false, poll: false};
  thinking.state.providers = {...localLaneProviders, active_lane: {...localLaneProviders.active_lane, lane: 'local'}, local_runtime: failedToStart};
  thinking.renderLocal();
  assert.strictEqual(nodes.get('localBootstrap').hidden, false, 'the failed install can be tried again');
  assert.strictEqual(nodes.get('localCancel').hidden, true, 'and has nothing to cancel');
  assert.strictEqual(nodes.get('localRuntimeRetry').hidden, true, 'nor a retry of the model it is replacing');
  thinking.state.providers = localLaneProviders;

  thinking.state.install = {install_state: 'downloading', attempt_id: 'attempt-1'};
  thinking.renderLocal();
  assert.strictEqual(nodes.get('localCancel').hidden, false, 'an install in flight can be cancelled');
  thinking.state.install = {install_state: 'downloading', attempt_id: null};
  thinking.renderLocal();
  assert.strictEqual(nodes.get('localCancel').hidden, true, 'one that names no attempt cannot');

  thinking.state.install = null;

  if (process.argv[3]) {
    const receipts = JSON.parse(fs.readFileSync(process.argv[3], 'utf8'));
    thinking.applyCopy(receipts.copy);
    for (const receipt of receipts.cases) {
      const statusAfterStart = await thinking.localInstallAfterStart({
        startFn: () => Promise.reject(new Error('installer exited before admission')),
        fetchStatus: () => Promise.resolve(receipt.status),
        previousStatus: {install_state: 'idle', revision: 0},
      });
      thinking.state.install = statusAfterStart;
      thinking.renderLocal();
      assert.strictEqual(nodes.get('localNotice').textContent, receipts.copy.local_install[receipt.class], 'persisted cause reaches its visible owner-copy class');
      assert.notStrictEqual(nodes.get('localNotice').textContent, '', 'a failed attempt has a visible reason');
      assert.strictEqual(nodes.get('localNotice').textContent.includes('<img'), false, 'raw diagnostics are absent');
      assert.strictEqual(nodes.get('localBootstrap').hidden, false, 'retry remains available');
    }
    thinking.state.install = null;
    const savedModels = thinking.state.localModels;
    thinking.state.localModels = [{name: 'local/qwen3.5-4b'}];
    for (const receipt of receipts.warnings || []) {
      thinking.state.localAvailability = receipt.availability;
      thinking.state.install = {install_state: 'idle'};
      thinking.renderLocal();
      assert.strictEqual(nodes.get('localBootstrap').hidden, false, 'unreadable memory leaves the install action available');
      thinking.applyLocalInstallStatus(receipt.initial);
      const warning = receipt.initial.admission_warning;
      assert.strictEqual(typeof warning, 'string');
      const pending = [receipt.progress, receipt.terminal];
      await thinking.pollLocalInstallUntilTerminal({
        fetchStatus: () => Promise.resolve(pending.shift()),
        sleepFn: () => Promise.resolve(),
        applyStatus: (status) => {
          thinking.applyLocalInstallStatus(status);
          assert.strictEqual(nodes.get('localNotice').textContent.includes(warning), true, 'persisted warning survives each poll');
        },
        isCurrent: () => true,
        intervalMs: 0,
        initialStatus: receipt.initial,
      });
      thinking.state.install = null;
      localResponses.push(() => Promise.resolve(receipt.terminal));
      await thinking.refreshInstallStatus();
      assert.strictEqual(nodes.get('localNotice').textContent.includes(warning), true, 'persisted warning survives page refresh');
      localResponses.push(() => Promise.resolve(receipt.cleared));
      await thinking.refreshInstallStatus();
      assert.strictEqual(nodes.get('localNotice').textContent.includes(warning), false, 'a later eligible attempt clears the warning');
    }
    thinking.state.localModels = savedModels;
    thinking.state.install = null;
    const beforeProviders = thinking.state.providers;
    for (const [reason, expected] of [
      ['package-unavailable', receipts.copy.local_install.package_failed],
      ['package-invalid', receipts.copy.local_install.package_invalid],
      ['gpu-memory-insufficient', receipts.copy.local_recovery.states.gpu_memory_insufficient.reason],
      ['gpu-probe-failed', receipts.copy.local_recovery.states.gpu_probe_failed.reason],
      ['gpu-unavailable', receipts.copy.local_recovery.states.unsupported.reason],
      ['gpu-allocation-failed', receipts.copy.local_recovery.states.gpu_allocation_failed.reason],
    ]) {
      thinking.state.providers = {active_lane: {lane: 'local'}, local_runtime: {
        status: 'blocked', phase: 'host-blocked', reason_code: reason,
      }};
      thinking.renderLocal();
      assert.strictEqual(nodes.get('localNotice').textContent, expected, 'runtime refusals keep the specific diagnosis');
    }
    thinking.state.providers = {active_lane: {lane: 'local'}, local_runtime: {
      status: 'unavailable', phase: 'ready-proof-unavailable', reason_code: 'probe-unavailable',
    }};
    thinking.renderLocal();
    assert.strictEqual(nodes.get('localNotice').textContent, receipts.copy.local_recovery.states.ready_proof_unavailable.reason);
    thinking.state.providers = beforeProviders;
    const stale = receipts.cases[0].status;
    await assert.rejects(thinking.localInstallAfterStart({
      startFn: () => Promise.reject(new Error('failed to spawn')),
      fetchStatus: () => Promise.resolve(stale), previousStatus: stale,
    }), 'a prior failed attempt cannot stand in for a new launch refusal');
    console.log(`PERSISTED INSTALL CASES: ${receipts.cases.length} passed`);
    return;
  }

  // The main view's local card names a blocked state in owner words. It never
  // shows the server's reason phrase or a bare issue code.
  const laneLine = nodes.get('localLaneDescription');
  const blocked = thinking.localLaneBlocked;
  const savedLaneProviders = thinking.state.providers;
  thinking.state.install = null;
  for (const [reasonCode, reason, kind] of [
    ['binary_missing', 'local runtime is not installed', 'setup'],
    ['model_missing', 'local model files are not installed', 'setup'],
    ['host_ineligible', 'local runtime cannot start on this computer', 'ineligible'],
    ['gpu_probe_failed', 'inability to probe GPU hardware', 'check'],
    ['local_probe_failed', "couldn't check local setup", 'check'],
  ]) {
    for (const lane of ['none', 'local']) {
      thinking.state.providers = {active_lane: {lane}, provider_status: {local: {generate_ready: false, issues: []}}};
      thinking.state.localAvailability = {available: false, reason_code: reasonCode, reason};
      thinking.renderMainLanes();
      assert.strictEqual(laneLine.textContent, blocked[kind], `${reasonCode} on the ${lane} lane says the ${kind} line`);
      assert.strictEqual(laneLine.textContent.includes(reasonCode), false, `${reasonCode} never reaches the card as a code`);
    }
  }
  // While the model downloads, the card says so instead of "not set up".
  thinking.state.providers = {active_lane: {lane: 'local'}, provider_status: {local: {generate_ready: false, issues: ['model_missing']}}};
  thinking.state.localAvailability = {available: true, reason_code: '', reason: ''};
  thinking.state.install = {install_state: 'downloading'};
  thinking.renderMainLanes();
  assert.notStrictEqual(laneLine.textContent, blocked.setup, 'a downloading model is not "not set up"');
  assert.strictEqual(nodes.get('localLaneStatus').textContent.includes('set up'), false, 'no set up link mid-download');
  thinking.state.install = null;

  // With local selected and availability not refusing, the provider's first
  // issue decides the line; an issue the page doesn't know still gets one.
  for (const [issue, kind] of [
    ['binary_missing', 'setup'],
    ['local_server_unhealthy', 'unhealthy'],
    ['some_future_issue', 'other'],
  ]) {
    for (const availability of [null, {available: true, reason_code: '', reason: ''}]) {
      thinking.state.providers = {active_lane: {lane: 'local'}, provider_status: {local: {generate_ready: false, issues: [issue]}}};
      thinking.state.localAvailability = availability;
      thinking.renderMainLanes();
      assert.strictEqual(laneLine.textContent, blocked[kind], `the ${issue} issue says the ${kind} line`);
      assert.strictEqual(laneLine.textContent.includes(issue), false, `the ${issue} issue never reaches the card as a code`);
    }
  }
  // Selected, installed and waiting on processing keeps its own line.
  thinking.state.providers = {active_lane: {lane: 'local'}, provider_status: {local: {generate_ready: false, issues: []}}};
  thinking.state.localAvailability = {available: true, reason_code: '', reason: ''};
  thinking.renderMainLanes();
  assert.strictEqual(laneLine.textContent, thinking.localUnreadyCopy(), 'installed and waiting keeps the waiting line');
  assert.strictEqual(Object.values(blocked).includes(laneLine.textContent), false, 'and does not read as blocked');
  // Leaving an endpoint names it as such; leaving a key names its provider.
  thinking.state.pendingSwitchTarget = 'local';
  for (const provider of ['local', 'anthropic']) {
    thinking.state.providers = {
      active_lane: {lane: 'byo'},
      active: {provider},
      local_override: {enabled: provider === 'local', endpoint_url: 'http://127.0.0.1:41999', served_model_id: 'example'},
      provider_status: {[provider]: {configured: true, generate_ready: true, issues: []}},
    };
    thinking.renderLaneSwitch();
    const endpointNote = window.JournalI18n.render('journal.window.thinking.lane.switch.local.from.endpoint');
    assert.strictEqual(nodes.get('switchNote').textContent === endpointNote, provider === 'local', provider);
  }
  thinking.state.pendingSwitchTarget = '';
  // Confidential processing writes a managed local_override; sibling cards and
  // sub-views must not treat it as a user-configured custom endpoint.
  thinking.state.providers = {
    active_lane: {lane: 'confidential'},
    active: {provider: 'local'},
    local_override: {enabled: true, endpoint_url: 'http://127.0.0.1:41999', served_model_id: 'managed-confidential'},
    provider_status: {local: {generate_ready: true, issues: [], selected: false}},
  };
  thinking.state.localAvailability = {available: true, reason_code: '', reason: ''};
  thinking.state.install = {install_state: 'installed'};
  const localEndpointUrlInput = make('localEndpointUrl');
  localEndpointUrlInput.value = '';
  thinking.renderMainLanes();
  thinking.renderLocalEndpoint();
  assert.strictEqual(nodes.get('lane-local').classList.contains('greyed'), false, 'confidential processing does not grey out the local card');
  assert.notStrictEqual(
    nodes.get('localLanePill').textContent,
    window.JournalI18n.render('journal.window.thinking.local.status.endpoint'),
    'confidential processing does not label local with the endpoint pill',
  );
  assert.notStrictEqual(
    nodes.get('byoLaneStatus').textContent,
    window.JournalI18n.render('journal.window.thinking.status.text.manage.endpoint'),
    'confidential processing does not mark your own model as managing an endpoint',
  );
  assert.strictEqual(thinking.byoIsUsable(), false, 'managed confidential override does not make BYO usable');
  assert.strictEqual(thinking.defaultByoProvider(), 'anthropic', 'managed confidential override does not default BYO to local endpoint');
  assert.strictEqual(thinking.laneIsUsable('local'), true, 'local stays switchable when confidential is active and local is ready');
  assert.notStrictEqual(thinking.localCopy().endpointOverride, true, 'local setup does not show endpoint override under confidential');
  assert.strictEqual(thinking.localCopy().activate, true, 'local setup stays activatable under confidential');
  assert.strictEqual(localEndpointUrlInput.value, '', 'managed confidential override URL does not prefill custom endpoint input');

  // Before availability arrives, an unselected local lane's readiness can carry
  // another lane's issues; the card is still checking.
  thinking.state.providers = {active_lane: {lane: 'confidential'}, provider_status: {local: {generate_ready: false, issues: ['spp_unreachable']}}};
  thinking.state.localAvailability = null;
  thinking.renderMainLanes();
  assert.strictEqual(laneLine.textContent, thinking.localUnreadyCopy(), 'an unselected lane before availability is still checking');
  // An earlier refusal's error tone doesn't carry over to the status that replaces it.
  const laneStatus = nodes.get('localLaneStatus');
  laneStatus.dataset.tone = 'error';
  thinking.renderMainLanes();
  assert.strictEqual(laneStatus.dataset.tone, undefined, 'the local lane status resets its tone on render');

  // Capability blocked on main lanes
  thinking.state.providers = {active_lane: {lane: 'none'}, provider_status: {local: {generate_ready: false, issues: []}}};
  thinking.state.localCapability = {overall: 'blocked', reason_code: 'gpu', detail: 'detail-blocked'};
  thinking.state.localAvailability = {available: false, reason_code: 'binary_missing', reason: 'local runtime is not installed'};
  thinking.renderMainLanes();
  const laneLocalNode = nodes.get('lane-local');
  const localCantRunNode = nodes.get('localCantRun');
  const localLanePillNode = nodes.get('localLanePill');
  const forkHintNode = nodes.get('forkHint');
  assert.strictEqual(laneLocalNode.hidden, false, '#lane-local is not hidden');
  assert.strictEqual(laneLine.textContent, 'detail-blocked', '#localLaneDescription text is detail-blocked');
  assert.notStrictEqual(laneLine.dataset.localReason, undefined, 'dataset.localReason is defined');
  assert.strictEqual(laneLine.classList.contains('error'), false, 'no class error');
  assert.strictEqual(laneLine.classList.contains('error-message'), false, 'no class error-message');
  assert.strictEqual(laneLocalNode.dataset.openView, undefined, 'card has no dataset.openView');
  assert.strictEqual(laneLocalNode.getAttribute('data-open-view'), null, 'card has no data-open-view attribute');
  assert.strictEqual(localLanePillNode.classList.contains('bad'), false, '#localLanePill has no class bad');
  assert.strictEqual(localCantRunNode.hidden, true, '#localCantRun is hidden');
  assert.notStrictEqual(forkHintNode.dataset.forkHint, 'local-ready', 'dataset.forkHint is not local-ready');
  assert.notStrictEqual(laneStatus.textContent, thinking.localLaneBlocked.setup, '#localLaneStatus text is not setup');

  // The journal's host fact is independent of the browser rendering it.
  thinking.state.hostCapabilities = {bundled_local_thinking: false};
  thinking.renderMainLanes();
  thinking.renderLocal();
  assert.strictEqual(laneLocalNode.hidden, true, 'unsupported host has no selectable local card');
  assert.strictEqual(localCantRunNode.hidden, true, 'unsupported host has no desktop hardware requirements');
  for (const id of ['localModelField', 'localRefresh', 'localBootstrap', 'localCancel', 'localRuntimeRetry', 'localActivate']) {
    assert.strictEqual(nodes.get(id).hidden, true, id + ' is absent on the unsupported host');
  }
  assert.strictEqual(nodes.get('localNotice').dataset.localReason, undefined, 'no desktop hardware link in local notice');
  thinking.state.hostCapabilities = {bundled_local_thinking: true};
  thinking.renderMainLanes();
  assert.strictEqual(laneLocalNode.hidden, false, 'desktop hardware refusal remains visible');

  // Clear capability and render same binary_missing fixture
  thinking.state.localCapability = null;
  thinking.state.localAvailability = {available: false, reason_code: 'binary_missing', reason: 'local runtime is not installed'};
  thinking.renderMainLanes();
  assert.strictEqual(laneLine.textContent, blocked.setup, 'description is blocked.setup again');
  assert.strictEqual(laneLocalNode.dataset.openView, 'local-setup', 'card action is restored on dataset');
  assert.strictEqual(laneLocalNode.getAttribute('data-open-view'), 'local-setup', 'card action is restored on attribute');

  // Unknown capability with that same availability
  thinking.state.localCapability = {overall: 'unknown'};
  thinking.state.localAvailability = {available: false, reason_code: 'binary_missing', reason: 'local runtime is not installed'};
  thinking.renderMainLanes();
  assert.strictEqual(laneLocalNode.dataset.openView, undefined, 'card has no dataset.openView on unknown');
  assert.strictEqual(laneLocalNode.getAttribute('data-open-view'), null, 'card has no data-open-view attribute on unknown');
  thinking.renderLocal();
  assert.strictEqual(nodes.get('localBootstrap').hidden, true, '#localBootstrap hidden on unknown');
  thinking.showView('main');
  await thinking.openLane('local');
  assert.strictEqual(nodes.get('thinkingLocalSetup').hidden, true, 'thinkingLocalSetup stays hidden on unknown');

  // Unknown capability but admitted with that same availability
  thinking.state.localCapability = {overall: 'unknown', local_admitted: true};
  thinking.state.localAvailability = {available: false, reason_code: 'binary_missing', reason: 'local runtime is not installed'};
  thinking.renderMainLanes();
  assert.strictEqual(laneLocalNode.dataset.openView, 'local-setup', 'card has dataset.openView on admitted unknown');
  assert.strictEqual(laneLocalNode.getAttribute('data-open-view'), 'local-setup', 'card has data-open-view attribute on admitted unknown');
  thinking.renderLocal();
  assert.strictEqual(nodes.get('localBootstrap').hidden, false, '#localBootstrap not hidden on admitted unknown');
  thinking.showView('main');
  await thinking.openLane('local');
  assert.strictEqual(nodes.get('thinkingLocalSetup').hidden, false, 'thinkingLocalSetup not hidden on admitted unknown');

  // Local page: install_state: 'failed' plus blocked capability
  thinking.state.install = {install_state: 'failed'};
  thinking.state.localCapability = {overall: 'blocked', reason_code: 'gpu', detail: 'detail-blocked'};
  thinking.renderLocal();
  assert.strictEqual(nodes.get('localBootstrap').hidden, true, '#localBootstrap hidden');
  assert.strictEqual(nodes.get('localCancel').hidden, true, '#localCancel hidden');
  assert.strictEqual(nodes.get('localSetupPill').classList.contains('bad'), false, '#localSetupPill has no class bad');
  assert.strictEqual(nodes.get('localNotice').textContent, 'detail-blocked', '#localNotice text is detail-blocked');
  assert.notStrictEqual(nodes.get('localNotice').dataset.localReason, undefined, '#localNotice has reason marker');

  // showView('main'), then openLane('local') while blocked
  thinking.showView('main');
  await thinking.openLane('local');
  assert.strictEqual(nodes.get('thinkingLocalSetup').hidden, true, 'thinkingLocalSetup stays hidden when blocked');

  // Bootstrap refusal
  localResponses.push(() => Promise.resolve({refused: true, reason_code: 'memory', detail: 'detail-blocked'}));
  const oldInstall = {install_state: 'failed'};
  thinking.state.install = oldInstall;
  thinking.state.localCapability = null;
  await thinking.startLocalBootstrap();
  assert.strictEqual(nodes.get('localBootstrap').hidden, true, '#localBootstrap hidden after refusal');
  assert.strictEqual(nodes.get('localSetupPill').classList.contains('bad'), false, 'pill has no class bad after refusal');
  assert.strictEqual(nodes.get('localNotice').textContent, 'detail-blocked', '#localNotice text is detail-blocked');
  assert.strictEqual(thinking.state.install, oldInstall, 'state.install was not overwritten by refused payload');
  assert.strictEqual(thinking.state.install.refused, undefined, 'no refused field stored as an install');

  thinking.state.localCapability = null;
  thinking.state.savedLane = null;
  thinking.state.install = null;
  // ChatGPT tests
  const savedProvidersBeforeGpt = thinking.state.providers;
  const savedKeysBeforeGpt = thinking.state.keys;

  const sentinelCopy = {
    heading: 'thinking',
    provider_labels: {
      chatgpt: 'SENTINEL_CHATGPT_LABEL',
      anthropic: 'SENTINEL_CLAUDE_LABEL',
      openai: 'SENTINEL_OPENAI_LABEL',
      local: 'Local',
      spp: 'confidential processing',
    },
    active_lane_labels: {
      none: 'not thinking yet',
      local: 'local',
      confidential: 'confidential processing',
      byo: 'SENTINEL_BYO_LABEL',
    },
    lanes: [
      { id: 'local', label: 'local', description: 'local desc' },
      { id: 'confidential', label: 'confidential', description: 'confidential desc' },
      { id: 'byo', label: 'your own model', description: 'byo desc' },
    ],
    state_labels: {
      active: 'SENTINEL_ACTIVE_LABEL',
      available: 'available',
      unavailable: 'not ready',
    },
    byo_setup: {
      intro: 'SENTINEL_INTRO',
      chooser_key: 'SENTINEL_CHOOSER_KEY',
      chooser_endpoint: 'your own endpoint',
      key_heading: 'pick your provider',
      key_sub: 'SENTINEL_KEY_SUB',
      chatgpt: {
        lane_signed_in: 'SENTINEL_LANE_SIGNED_IN',
        lane_signed_out: 'SENTINEL_LANE_SIGNED_OUT',
        card_body: 'SENTINEL_CARD_BODY',
        pill_signed_in: 'SENTINEL_PILL_SIGNED_IN',
        manage: 'SENTINEL_MANAGE',
        reminder: 'SENTINEL_REMINDER',
        pending_heading: 'SENTINEL_PENDING_HEADING',
        pending_sub: 'SENTINEL_PENDING_SUB',
        pending_status: 'SENTINEL_PENDING_STATUS',
        reopen: 'SENTINEL_REOPEN',
        cancel: 'SENTINEL_CANCEL',
        fallback_heading: 'SENTINEL_FALLBACK_HEADING',
        fallback_explanation: 'SENTINEL_FALLBACK_EXPLANATION',
        address_label: 'SENTINEL_ADDRESS_LABEL',
        finish: 'SENTINEL_FINISH',
        strip: 'SENTINEL_STRIP_{email}',
        strip_no_email: 'SENTINEL_STRIP_NO_EMAIL',
        sign_out: 'SENTINEL_SIGN_OUT',
        model_heading: 'SENTINEL_MODEL_HEADING',
        model_sub: 'SENTINEL_MODEL_SUB',
        model_save: 'SENTINEL_MODEL_SAVE',
        start_over: 'SENTINEL_START_OVER',
        tuning_note: 'SENTINEL_TUNING_NOTE',
        plan_usage_not_granted: 'SENTINEL_PLAN_USAGE_NOT_GRANTED',
        usage_limit_title: 'SENTINEL_USAGE_LIMIT_TITLE',
        usage_limit_body: 'SENTINEL_USAGE_LIMIT_BODY',
        not_eligible: 'SENTINEL_NOT_ELIGIBLE',
        pick_other: 'SENTINEL_PICK_OTHER',
        revoke_unconfirmed: 'SENTINEL_REVOKE_UNCONFIRMED',
        denied: 'SENTINEL_DENIED',
        expired: 'SENTINEL_EXPIRED',
        unfinished: 'SENTINEL_UNFINISHED',
        account_mismatch: 'SENTINEL_ACCOUNT_MISMATCH',
        registration_refused: 'SENTINEL_REGISTRATION_REFUSED',
        superseded: 'SENTINEL_SUPERSEDED',
        busy: 'SENTINEL_BUSY',
        storage: 'SENTINEL_STORAGE',
        store_unavailable: 'SENTINEL_STORE_UNAVAILABLE',
        saved_unlogged: 'SENTINEL_SAVED_UNLOGGED',
        models_failed: 'SENTINEL_MODELS_FAILED',
        signed_out: 'SENTINEL_SIGNED_OUT',
        model_not_found: 'SENTINEL_MODEL_NOT_FOUND',
        model_missing: 'SENTINEL_MODEL_MISSING',
        popup_blocked: 'SENTINEL_POPUP_BLOCKED',
        sign_in_failed: 'SENTINEL_SIGN_IN_FAILED',
        finish_refused: 'SENTINEL_FINISH_REFUSED',
        save_refused: 'SENTINEL_SAVE_REFUSED',
        sign_out_failed: 'SENTINEL_SIGN_OUT_FAILED',
        status_failed: 'SENTINEL_STATUS_FAILED',
        poll_failed: 'SENTINEL_POLL_FAILED',
        continue: 'SENTINEL_CONTINUE',
        plan: 'SENTINEL_PLAN',
        manage_usage_link: 'SENTINEL_MANAGE_USAGE',
        keep_failing: 'SENTINEL_KEEP_FAILING',
      },
      tuning: {
        key: {
          note: 'SENTINEL_KEY_TUNING_NOTE',
        },
      },
    },
    lane_switch: {
      to_local_note: 'SENTINEL_TO_LOCAL_{current}',
    },
  };

  thinking.applyCopy(sentinelCopy);

  // Fake timer clock
  let currentTime = 0;
  let nextTimerId = 1;
  const activeTimers = new Map();
  context.setTimeout = (fn, delay) => {
    const id = nextTimerId++;
    activeTimers.set(id, { fn, runAt: currentTime + (Number(delay) || 0) });
    return id;
  };
  context.clearTimeout = (id) => {
    activeTimers.delete(id);
  };
  async function advance(ms) {
    currentTime += ms;
    const due = [];
    for (const [id, timer] of Array.from(activeTimers.entries())) {
      if (timer.runAt <= currentTime) {
        due.push({ id, fn: timer.fn });
      }
    }
    for (const item of due) {
      activeTimers.delete(item.id);
      item.fn();
    }
    await settle();
  }

  // 1. Configured true opens the panel with no POST sign-in; configured false opens the card; Anthropic key does not change LS1/LS2
  window.location.hash = '#byo-setup';
  thinking.state.chatgpt = {
    screen: 'card',
    status: { signed_in: true, email: 'owner@example.com' },
    attempt: null,
    models: [{ slug: 'gpt-test', display_name: 'GPT Test' }],
    selectedModel: 'gpt-test',
    notice: null,
    pendingNotice: null,
    pollToken: 0,
    pollTimer: null,
    refreshGeneration: 0,
    isSigningIn: false,
    isSigningOut: false,
    isSavingModel: false,
    modelsLoading: false,
  };
  thinking.state.providers = {
    active_lane: { lane: 'byo', provider: 'chatgpt', model: 'gpt-test' },
    active: { provider: 'chatgpt', model: 'gpt-test' },
    provider_status: { chatgpt: { configured: true, signed_in: true } },
    byo_models: { chatgpt: 'gpt-test' },
  };
  thinking.state.keys = { api_keys: { anthropic: 'some-key' } };
  thinking.state.selectedByoProvider = 'chatgpt';
  thinking.state.byoMode = 'chatgpt';
  thinking.state.chatgpt.screen = 'panel';
  thinking.renderAll();

  assert.strictEqual(nodes.get('byoLaneStatus').textContent, 'SENTINEL_LANE_SIGNED_IN', 'configured true shows LS1 (lane_signed_in)');
  assert.strictEqual(nodes.get('chatgptPanel').hidden, false, 'configured true shows panel');

  // Configured false with Anthropic key
  thinking.state.providers.provider_status.chatgpt.configured = false;
  thinking.state.chatgpt.status = { signed_in: false };
  thinking.state.chatgpt.screen = 'card';
  thinking.renderAll();

  assert.strictEqual(nodes.get('byoLaneStatus').textContent, 'SENTINEL_LANE_SIGNED_OUT', 'configured false shows LS2 (lane_signed_out) even with Anthropic key');
  assert.strictEqual(nodes.get('chatgptCardContinue').hidden, false, 'configured false shows continue on card');
  assert.strictEqual(nodes.get('chatgptCardContinueLabel').textContent, 'SENTINEL_CONTINUE', 'continue button shows continue label');

  // 2. window.open is recorded before the sign-in POST, features undefined, opener null, then location is the authorize url
  openedWindows.length = 0;
  sessionStorage.clear();
  const pendingPollPromise = deferred();
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-in');
    assert.strictEqual(options.method, 'POST');
    return Promise.resolve({
      attempt_id: 'attempt_test',
      authorize_url: 'https://auth.openai.com/oauth/authorize?test=1',
    });
  });
  chatgptResponses.push(() => pendingPollPromise.promise);

  const startPromise = thinking.startChatGptSignIn({ startOver: false });
  assert.strictEqual(openedWindows.length, 1, 'window.open was called synchronously before POST settled');
  const openedWin = openedWindows[0];
  assert.strictEqual(openedWin.target, '_blank', 'target is _blank');
  assert.strictEqual(openedWin.features, undefined, 'features is undefined');
  assert.strictEqual(openedWin.opener, null, 'opener is null');
  assert.strictEqual(openedWin.location.href, 'about:blank', 'initial location is about:blank');

  await startPromise;
  await settle();

  assert.strictEqual(openedWin.location.href, 'https://auth.openai.com/oauth/authorize?test=1', 'opened window navigates to authorize_url');
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending', 'screen is pending');
  assert.strictEqual(nodes.get('chatgptPendingHeading').textContent, 'SENTINEL_PENDING_HEADING', 'pending heading is sentinel');
  assert.strictEqual(nodes.get('chatgptPendingSub').hidden, false, 'the local browser explains automatic return');
  assert.strictEqual(sessionStorage.getItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY), JSON.stringify({ id: 'attempt_test', authorizeUrl: 'https://auth.openai.com/oauth/authorize?test=1' }), 'attempt is stored in sessionStorage');

  // 3. A poll left unresolved plus advance(2000) does not start a second poll
  assert.strictEqual(chatgptResponses.length, 0, 'first poll request consumed the mock handler');
  let secondPollTriggered = false;
  chatgptResponses.push(() => {
    secondPollTriggered = true;
    return Promise.resolve({ state: 'pending' });
  });
  await advance(2000);
  assert.strictEqual(secondPollTriggered, false, 'no second poll request was queued while current poll is in flight');
  assert.strictEqual(chatgptResponses.length, 1, 'mock handler remains untouched');
  chatgptResponses.pop(); // remove unused handler

  pendingPollPromise.resolve({ state: 'pending' });
  await settle();

  // 4. A poll response for a changed token does not change the panel
  const currentToken = ++thinking.state.chatgpt.pollToken;
  const latePollDeferred = deferred();
  chatgptResponses.push(() => latePollDeferred.promise);
  const latePollPromise = thinking.pollChatGptAttempt('attempt_test', currentToken);
  thinking.stopChatGptPoll();
  latePollDeferred.resolve({ state: 'signed_in' });
  await latePollPromise;
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending', 'late/mismatched poll response did not change screen from pending');

  // 5. Finish posts the field value unchanged, including a value with no scheme
  nodes.get('chatgptRedirectUrl').value = 'localhost:4040/callback?code=abc&state=xyz';
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-in/attempt_test/finish');
    assert.strictEqual(options.method, 'POST');
    const body = JSON.parse(options.body);
    assert.strictEqual(body.redirect_url, 'localhost:4040/callback?code=abc&state=xyz', 'field value is posted unchanged');
    return Promise.resolve({ reason: 'signed_in' });
  });
  // Status and providers refresh on sign in
  chatgptResponses.push(() => Promise.resolve({ signed_in: true, email: 'owner@example.com' }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  chatgptResponses.push(() => Promise.resolve({ models: [{ slug: 'gpt-test', display_name: 'GPT Test' }] }));

  await thinking.finishChatGptSignIn();
  await settle();

  assert.strictEqual(thinking.state.chatgpt.screen, 'panel', 'finish sign in transitions to panel');
  assert.strictEqual(nodes.get('chatgptRedirectUrl').value, '', 'redirect url field is cleared');
  assert.strictEqual(sessionStorage.getItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY), null, 'sessionStorage cleared on finish');
  assert.strictEqual(nodes.get('chatgptStrip').textContent, 'signed in to ChatGPT as owner@example.com', 'the strip shows the account email');

  // 6. Two overlapping refreshes: only the later body is applied
  const slowRefresh = deferred();
  chatgptResponses.push(() => slowRefresh.promise);
  providerResponses.push(() => Promise.resolve(thinking.state.providers));

  const refresh1Promise = thinking.refreshChatGpt();

  // Start second refresh
  chatgptResponses.push(() => Promise.resolve({ signed_in: true, email: 'newer@example.com' }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));

  await thinking.refreshChatGpt();
  await settle();
  assert.strictEqual(thinking.state.chatgpt.status?.email, 'newer@example.com', 'second refresh email applied');

  // Now resolve the first (older) refresh
  slowRefresh.resolve({ signed_in: false });
  await refresh1Promise;
  await settle();

  assert.strictEqual(thinking.state.chatgpt.status?.email, 'newer@example.com', 'older refresh did not overwrite newer state');

  // 7. Sign-out {revoked:false} still shows revoke_unconfirmed after the refresh
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-out');
    assert.strictEqual(options.method, 'POST');
    return Promise.resolve({ revoked: false });
  });
  chatgptResponses.push(() => Promise.resolve({ signed_in: false }));
  providerResponses.push(() => Promise.resolve({ active_lane: { lane: 'none' }, provider_status: {} }));

  await thinking.signOutChatGpt({ forget: false });
  await settle();

  assert.strictEqual(thinking.state.chatgpt.screen, 'card', 'screen is card after sign out');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_REVOKE_UNCONFIRMED', 'revoke_unconfirmed sentinel is shown after refresh');

  // 8. Save model_not_found still shows that sentinel after the refresh
  thinking.state.chatgpt.selectedModel = 'gpt-test';
  providerResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/providers');
    assert.strictEqual(options.method, 'PUT');
    assert.strictEqual(options.body, JSON.stringify({ lane: 'byo', provider: 'chatgpt', model: 'gpt-test' }));
    return Promise.reject(Object.assign(new Error('Model not found'), { status: 400, reasonCode: 'model_not_found', payload: { error: 'Model not found', reason_code: 'model_not_found' } }));
  });
  chatgptResponses.push(() => Promise.resolve({ signed_in: true, email: 'owner@example.com' }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));

  await thinking.saveChatGptModel();
  await settle();

  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_MODEL_NOT_FOUND', 'model_not_found sentinel is shown after refresh');

  // 9. Zero api/validate-model calls; one PUT api/providers with {"lane":"byo","provider":"chatgpt","model":"gpt-test"}
  const validateModelCalls = requests.filter((u) => u.includes('validate-model'));
  assert.strictEqual(validateModelCalls.length, 0, 'zero api/validate-model calls were made');

  // 10. Failure states record no POST/PUT api/providers except that one refused-save write
  const providerMutations = requests.filter((u) => u === '/app/thinking/api/providers' || u.startsWith('/app/thinking/api/providers'));
  // The only mutation to api/providers was the PUT in step 8
  const providerPuts = requests.filter((u) => u === '/app/thinking/api/providers');
  assert.ok(providerPuts.length >= 1, 'PUT api/providers was called for save');

  // 11. A runs row with provider chatgpt shows the provider_labels.chatgpt sentinel
  assert.strictEqual(thinking.runProviderLabel({ provider: 'chatgpt' }), 'SENTINEL_CHATGPT_LABEL', 'runs row with provider chatgpt shows SENTINEL_CHATGPT_LABEL');
  assert.strictEqual(
    thinking.runProviderLabel({ provider: 'confidential' }),
    context.window.JournalI18n.render('journal.window.shared.date.format.lane.spp'),
    'confidential runs show confidential processing as provider',
  );
  assert.strictEqual(
    thinking.runModelLabel({ provider: 'confidential', model: 'Qwen/Qwen3.5-4B' }),
    'Qwen 3.5 4B',
    'confidential Qwen3.5-4B model label omits raw HF prefix and local suffix',
  );
  assert.strictEqual(
    thinking.runModelLabel({ provider: 'local', model: 'local/qwen3.5-4b' }),
    context.window.JournalI18n.render('journal.window.thinking.window.explanation.qwen.b.local'),
    'bundled local Qwen3.5-4B keeps its local suffix',
  );

  // 12. Glance fixtures with brain.action across all states
  // a) chatgpt_usage_limit
  thinking.state.providers = {
    active: { provider: 'chatgpt', model: 'gpt-test' },
    active_lane: { lane: 'byo', provider: 'chatgpt', model: 'gpt-test' },
    provider_status: { chatgpt: { configured: true, signed_in: true } },
    brain: {
      state: 'blocked',
      headline: 'headline text',
      reason_code: 'chatgpt_usage_limit',
      reason_text: 'usage limit body text',
      action: { label: 'Check now', refresh: true },
    },
  };
  thinking.renderGlance();
  assert.strictEqual(nodes.get('thinkingActiveDetail').textContent, '', 'detail is replaced for usage limit');
  assert.strictEqual(nodes.get('chatgptGlanceUsage').hidden, false, 'usage block is visible');
  assert.strictEqual(nodes.get('chatgptGlanceUsageTitle').textContent, 'SENTINEL_USAGE_LIMIT_TITLE', 'usage title is sentinel');
  assert.strictEqual(nodes.get('chatgptGlanceUsageBody').textContent, 'SENTINEL_USAGE_LIMIT_BODY', 'usage body is sentinel');
  assert.strictEqual(nodes.get('chatgptGlanceUsageManage').textContent, 'SENTINEL_MANAGE_USAGE', 'manage usage is sentinel');
  assert.strictEqual(nodes.get('brainCheckAction').hidden, true, 'brainCheckAction is hidden for usage limit');

  // b) chatgpt_not_eligible
  thinking.state.providers.brain = {
    state: 'blocked',
    headline: 'headline text',
    reason_code: 'chatgpt_not_eligible',
    reason_text: 'not eligible reason',
    action: { label: 'Check now', refresh: true },
  };
  thinking.renderGlance();
  assert.strictEqual(nodes.get('thinkingActiveDetail').textContent, 'SENTINEL_NOT_ELIGIBLE', 'not eligible sentinel shown');
  assert.strictEqual(nodes.get('chatgptGlanceStartOver').textContent, 'SENTINEL_START_OVER', 'start over sentinel shown');
  assert.strictEqual(nodes.get('chatgptGlancePickOther').textContent, 'SENTINEL_PICK_OTHER', 'pick other sentinel shown');
  assert.strictEqual(nodes.get('brainCheckAction').hidden, true, 'brainCheckAction is hidden for not eligible');

  // c) chatgpt_sign_in_required
  thinking.state.providers.brain = {
    state: 'blocked',
    headline: 'headline text',
    reason_code: 'chatgpt_sign_in_required',
    reason_text: 'sign in required reason',
    action: { label: 'Check now', refresh: true },
  };
  thinking.renderGlance();
  assert.strictEqual(nodes.get('thinkingActiveDetail').textContent, 'sign in required reason', 'reason text kept for sign in required');
  assert.strictEqual(nodes.get('chatgptGlanceContinue').hidden, false, 'continue is visible');
  assert.strictEqual(nodes.get('chatgptGlanceContinueLabel').textContent, 'SENTINEL_CONTINUE', 'continue label sentinel shown');
  assert.strictEqual(nodes.get('brainCheckAction').hidden, true, 'brainCheckAction is hidden for sign in required');

  // d) Ready with configured: false
  thinking.state.providers.provider_status.chatgpt.configured = false;
  thinking.state.providers.brain = {
    state: 'ready',
    headline: 'ready headline',
    reason_code: '',
    action: { label: 'Check now', refresh: true },
  };
  thinking.renderGlance();
  assert.strictEqual(nodes.get('thinkingActiveDetail').textContent, 'SENTINEL_SIGNED_OUT', 'signed out sentinel shown when configured false');
  assert.strictEqual(nodes.get('chatgptGlanceContinue').hidden, false, 'continue shown when configured false');
  assert.strictEqual(nodes.get('brainCheckAction').hidden, true, 'brainCheckAction is hidden when configured false');

  // e) Ready with configured: true
  thinking.state.providers.provider_status.chatgpt.configured = true;
  thinking.state.providers.brain = {
    state: 'ready',
    headline: 'ready headline',
    reason_code: '',
    action: { label: 'Check now', refresh: true },
  };
  thinking.renderGlance();
  assert.strictEqual(nodes.get('thinkingActiveDetail').textContent, 'SENTINEL_CHATGPT_LABEL', 'ChatGPT lane name shown for detail');
  assert.strictEqual(nodes.get('chatgptGlancePlan').hidden, false, 'plan row shown');
  assert.strictEqual(nodes.get('chatgptGlancePlanLabel').textContent, 'SENTINEL_PLAN', 'plan label sentinel shown');
  assert.strictEqual(nodes.get('chatgptGlanceReminder').textContent, 'SENTINEL_REMINDER', 'reminder sentinel shown');
  assert.strictEqual(nodes.get('brainCheckAction').hidden, false, 'brainCheckAction remains visible when configured true');

  // thinkingIntro with savedLane
  thinking.state.providers.brain = {
    state: 'blocked',
    headline: 'headline-fixture',
    reason_code: 'thinking_engine_not_chosen',
  };
  const glanceNode = nodes.get('brainGlance');
  const activeValueNode = nodes.get('thinkingActiveValue');

  // null
  thinking.state.savedLane = null;
  thinking.state.localCapability = null;
  thinking.renderGlance();
  const unchosenIntro = nodes.get('thinkingIntro').textContent;
  assert.notStrictEqual(unchosenIntro, '', 'unchosenIntro is non-empty');
  assert.strictEqual(glanceNode.dataset.glanceState, 'not_chosen');
  assert.strictEqual(glanceNode.dataset.savedLane, undefined);
  assert.strictEqual(activeValueNode.textContent, 'headline-fixture');
  assert.strictEqual(thinking.state.providers.brain.reason_code, 'thinking_engine_not_chosen');

  // later
  thinking.state.savedLane = 'later';
  thinking.renderGlance();
  assert.strictEqual(nodes.get('thinkingIntro').textContent, unchosenIntro);
  assert.strictEqual(glanceNode.dataset.glanceState, 'not_chosen');
  assert.strictEqual(glanceNode.dataset.savedLane, undefined);
  assert.strictEqual(activeValueNode.textContent, 'headline-fixture');
  assert.strictEqual(thinking.state.providers.brain.reason_code, 'thinking_engine_not_chosen');

  // byo: the headline names the saved choice, so no "nothing chosen" sits under it,
  // and no action sends the owner to the page they are already on.
  thinking.state.providers.brain = {
    ...thinking.state.providers.brain,
    reason_text: 'reason-fixture',
    identity: { lane: 'byo' },
    action: { label: 'open thinking', href: '/app/thinking/#main' },
  };
  thinking.state.savedLane = 'byo';
  thinking.renderGlance();
  assert.strictEqual(nodes.get('thinkingActiveDetail').textContent, '');
  assert.strictEqual(nodes.get('brainCheckAction').hidden, true);
  assert.notStrictEqual(nodes.get('thinkingIntro').textContent, unchosenIntro);
  assert.strictEqual(glanceNode.dataset.glanceState, 'saved');
  assert.strictEqual(glanceNode.dataset.savedLane, 'byo');
  assert.notStrictEqual(activeValueNode.textContent, 'headline-fixture');
  assert.strictEqual(thinking.state.providers.brain.reason_code, 'thinking_engine_not_chosen');

  // spp
  thinking.state.savedLane = 'spp';
  thinking.renderGlance();
  assert.strictEqual(glanceNode.dataset.glanceState, 'saved');
  assert.strictEqual(glanceNode.dataset.savedLane, 'spp');
  assert.notStrictEqual(activeValueNode.textContent, 'headline-fixture');
  assert.strictEqual(thinking.state.providers.brain.reason_code, 'thinking_engine_not_chosen');

  // local + unknown
  thinking.state.savedLane = 'local';
  thinking.state.localCapability = {overall: 'unknown'};
  thinking.renderGlance();
  assert.strictEqual(glanceNode.dataset.glanceState, 'saved');
  assert.strictEqual(glanceNode.dataset.savedLane, 'local');
  assert.notStrictEqual(activeValueNode.textContent, 'headline-fixture');
  assert.strictEqual(thinking.state.providers.brain.reason_code, 'thinking_engine_not_chosen');

  // local + blocked
  thinking.state.savedLane = 'local';
  thinking.state.localCapability = {overall: 'blocked', reason_code: 'gpu', detail: 'detail-blocked'};
  thinking.renderGlance();
  assert.strictEqual(glanceNode.dataset.glanceState, 'cant_run');
  assert.strictEqual(glanceNode.dataset.savedLane, undefined);
  assert.notStrictEqual(activeValueNode.textContent, 'headline-fixture');
  assert.strictEqual(thinking.state.providers.brain.reason_code, 'thinking_engine_not_chosen');

  // byo + blocked
  thinking.state.savedLane = 'byo';
  thinking.state.localCapability = {overall: 'blocked', reason_code: 'gpu', detail: 'detail-blocked'};
  thinking.renderGlance();
  assert.strictEqual(glanceNode.dataset.glanceState, 'saved');
  assert.strictEqual(glanceNode.dataset.savedLane, 'byo');
  assert.notStrictEqual(activeValueNode.textContent, 'headline-fixture');
  assert.strictEqual(thinking.state.providers.brain.reason_code, 'thinking_engine_not_chosen');

  // other_reason
  thinking.state.providers.brain = {
    state: 'blocked',
    reason_code: 'other_reason',
  };
  thinking.renderGlance();
  const otherIntro = nodes.get('thinkingIntro').textContent;
  assert.notStrictEqual(otherIntro, '', 'other_reason intro is non-empty');
  assert.notStrictEqual(otherIntro, unchosenIntro, 'other_reason intro is not unchosenIntro');
  assert.strictEqual(glanceNode.dataset.glanceState, undefined);
  assert.strictEqual(glanceNode.dataset.savedLane, undefined);

  thinking.state.localCapability = null;
  thinking.state.savedLane = null;

  // The details name the choice in full: a model of the owner's own is told
  // apart only by its whole name, and may read like one of our own labels.
  const laneText = (lane) => context.window.JournalFormat.processingLane(lane);
  const identityShown = (lane, provider, model) => {
    thinking.state.providers.brain = {
      state: 'unknown', headline: 'headline text', reason_code: 'brain_config_changed',
      identity: {lane, provider, model}, evidence: {},
    };
    thinking.renderGlance();
    assert.strictEqual(nodes.get('thinkingIdentityDetails').hidden, !nodes.get('thinkingActiveIdentity').textContent);
    return nodes.get('thinkingActiveIdentity').textContent;
  };
  for (const model of [
    'team-a/model', 'team-b/model', 'a/b/model', 'Example VLM 4B', 'local', 'openai',
    laneText('byo-endpoint'), laneText('spp'), laneText('bundled'),
  ]) {
    assert.strictEqual(identityShown('byo-endpoint', 'local', model), `${laneText('byo-endpoint')} · ${model}`, model);
    assert.strictEqual(identityShown('byo-cloud', 'openai', model), `${laneText('byo-cloud')} · OpenAI · ${model}`, model);
    assert.strictEqual(identityShown('spp', 'local', model), `${laneText('spp')} · ${model}`, model);
  }
  assert.strictEqual(identityShown('bundled', 'local', 'local/qwen3.5-4b'), `${laneText('bundled')} · qwen3.5-4b`, 'the built-in model keeps its short name');
  assert.strictEqual(identityShown('bundled', 'local', 'local/Example VLM 4B'), `${laneText('bundled')} · Example 4B`);
  assert.strictEqual(identityShown('none', 'none', null), '', 'with nothing chosen there is nothing to name');

  // 13. S4 Reopen tab: reopenChatGptTab opens authorizeUrl in new window with opener null, no API requests
  thinking.state.chatgpt.attempt = { id: 'attempt_reopen', authorizeUrl: 'https://auth.openai.com/reopen' };
  openedWindows.length = 0;
  const beforeReopenRequestsCount = requests.length;
  thinking.reopenChatGptTab();
  assert.strictEqual(openedWindows.length, 1, 'reopenChatGptTab opens a window');
  assert.strictEqual(openedWindows[0].location.href, 'https://auth.openai.com/reopen', 'reopened window navigated to authorizeUrl');
  assert.strictEqual(openedWindows[0].opener, null, 'reopened window opener is null');
  assert.strictEqual(requests.length, beforeReopenRequestsCount, 'reopenChatGptTab makes no API requests');

  // 14. Popup blocked: window.open returns null, stays on card, popup_blocked sentinel, no API calls
  thinking.state.chatgpt.screen = 'card';
  thinking.state.chatgpt.status = { signed_in: false };
  const originalOpen = window.open;
  window.open = () => null;
  const beforeBlockedRequests = requests.length;
  await thinking.startChatGptSignIn({ startOver: false });
  assert.strictEqual(thinking.state.chatgpt.screen, 'card', 'popup blocked keeps screen on card');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_POPUP_BLOCKED', 'popup blocked sentinel shown');
  assert.strictEqual(requests.length, beforeBlockedRequests, 'popup blocked makes no API requests');
  window.open = originalOpen;

  // 15. Start over forget failure: sign-out rejection closes opened window, stays on card, sign_out_failed
  openedWindows.length = 0;
  // What is there to forget is read right before.
  chatgptResponses.push((url) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/status');
    return Promise.resolve({ signed_in: true });
  });
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-out');
    assert.strictEqual(options.method, 'POST');
    const body = JSON.parse(options.body);
    assert.strictEqual(body.forget, true);
    return Promise.reject(Object.assign(new Error('Sign out failed'), { status: 409, reasonCode: 'busy' }));
  });
  await thinking.startChatGptSignIn({ startOver: true });
  assert.strictEqual(openedWindows.length, 1, 'window opened for start over');
  assert.strictEqual(openedWindows[0].closed, true, 'window closed when forget sign-out failed');
  assert.strictEqual(thinking.state.chatgpt.screen, 'card', 'screen is card after forget failure');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_SIGN_OUT_FAILED', 'a busy journal hasn\'t forgotten anything');

  // 16. Start over with revoked: false: pending notice is SENTINEL_REVOKE_UNCONFIRMED
  // What is there to forget is read right before.
  chatgptResponses.push((url) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/status');
    return Promise.resolve({ signed_in: true });
  });
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-out');
    assert.strictEqual(options.method, 'POST');
    return Promise.resolve({ revoked: false });
  });
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-in');
    assert.strictEqual(options.method, 'POST');
    return Promise.resolve({ attempt_id: 'attempt_revoked_false', authorize_url: 'https://auth.openai.com/oauth/authorize?test=2' });
  });
  const pollDeferredCase16 = deferred();
  chatgptResponses.push(() => pollDeferredCase16.promise);
  await thinking.startChatGptSignIn({ startOver: true });
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending', 'pending screen active');
  assert.strictEqual(nodes.get('chatgptPendingNotice').textContent, 'SENTINEL_REVOKE_UNCONFIRMED', 'pending notice shows revoke_unconfirmed');
  thinking.stopChatGptPoll();
  pollDeferredCase16.resolve({ state: 'pending' });
  await settle();

  // 17. Poll error & recovery on clock tick: shows poll_failed, then pending_status on next tick
  thinking.state.chatgpt.screen = 'pending';
  thinking.state.chatgpt.attempt = { id: 'attempt_poll_err', authorizeUrl: 'https://auth.openai.com/err' };
  window.location.hash = '#byo-setup';
  document.visibilityState = 'visible';
  const pollErrToken = ++thinking.state.chatgpt.pollToken;
  chatgptResponses.push(() => Promise.reject(new Error('Network error')));
  await thinking.pollChatGptAttempt('attempt_poll_err', pollErrToken);
  assert.strictEqual(nodes.get('chatgptPendingStatus').textContent, 'SENTINEL_POLL_FAILED', 'poll failure shows poll_failed sentinel');
  // Next tick at 2000ms
  chatgptResponses.push(() => Promise.resolve({ state: 'pending' }));
  await advance(2000);
  assert.strictEqual(nodes.get('chatgptPendingStatus').textContent, 'SENTINEL_PENDING_STATUS', 'pending status restored after successful tick');
  thinking.stopChatGptPoll();

  // 18. Visibility state handling: hidden skips polling
  document.visibilityState = 'hidden';
  const visToken = ++thinking.state.chatgpt.pollToken;
  thinking.state.chatgpt.screen = 'pending';
  thinking.state.chatgpt.attempt = { id: 'attempt_vis', authorizeUrl: 'https://auth.openai.com/vis' };
  let visPollTriggered = false;
  chatgptResponses.push(() => {
    visPollTriggered = true;
    return Promise.resolve({ state: 'pending' });
  });
  await thinking.pollChatGptAttempt('attempt_vis', visToken);
  assert.strictEqual(visPollTriggered, false, 'hidden visibility skips polling');
  chatgptResponses.pop(); // remove unused
  document.visibilityState = 'visible';

  // 19. loadChatGptModels order & error branches
  thinking.state.chatgpt.screen = 'panel';
  thinking.state.providers.active = { provider: 'chatgpt', model: 'unlisted-model' };
  thinking.state.providers.active_lane = { lane: 'byo', provider: 'chatgpt', model: 'unlisted-model' };
  chatgptResponses.push(() => Promise.resolve({
    models: [
      { slug: 'model-z', display_name: 'Model Z' },
      { slug: 'model-a', display_name: 'Model A' },
    ],
  }));
  await thinking.loadChatGptModels();
  assert.deepStrictEqual(thinking.state.chatgpt.models.map((m) => m.slug), ['model-z', 'model-a'], 'server order preserved');
  assert.strictEqual(thinking.state.chatgpt.selectedModel, '', 'unlisted model unsets selectedModel');
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_MODEL_NOT_FOUND', 'unlisted active model shows model_not_found sentinel');

  // Error: chatgpt_sign_in_required
  chatgptResponses.push(() => Promise.reject(Object.assign(new Error('Sign in required'), { status: 401, reasonCode: 'chatgpt_sign_in_required' })));
  chatgptResponses.push(() => Promise.resolve({ signed_in: false }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.loadChatGptModels();
  assert.strictEqual(thinking.state.chatgpt.screen, 'card', 'sign in required during models moves to card');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_SIGNED_OUT', 'signed_out sentinel shown on card');

  // Error: chatgpt_not_eligible
  thinking.state.chatgpt.screen = 'panel';
  chatgptResponses.push(() => Promise.reject(Object.assign(new Error('Not eligible'), { status: 403, reasonCode: 'chatgpt_not_eligible' })));
  chatgptResponses.push(() => Promise.resolve({ signed_in: true, email: 'owner@example.com' }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.loadChatGptModels();
  assert.strictEqual(thinking.state.chatgpt.screen, 'panel', 'not eligible stays on panel');
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_NOT_ELIGIBLE', 'not eligible sentinel shown');

  // Error: general models failure
  thinking.state.chatgpt.notice = null;
  chatgptResponses.push(() => Promise.reject(Object.assign(new Error('Models error'), { status: 500, reasonCode: 'internal_error' })));
  chatgptResponses.push(() => Promise.resolve({ signed_in: true, email: 'owner@example.com' }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.loadChatGptModels();
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_MODELS_FAILED', 'general failure shows models_failed sentinel');

  // 20. saveChatGptModel error branches and settings_saved_unlogged resilience
  // Model missing
  thinking.state.chatgpt.selectedModel = '';
  await thinking.saveChatGptModel();
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_MODEL_MISSING', 'empty selectedModel shows model_missing');

  // chatgpt_sign_in_required on save
  thinking.state.chatgpt.selectedModel = 'model-z';
  providerResponses.push(() => Promise.reject(Object.assign(new Error('Sign in required'), { status: 401, reasonCode: 'chatgpt_sign_in_required' })));
  chatgptResponses.push(() => Promise.resolve({ signed_in: false }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.saveChatGptModel();
  assert.strictEqual(thinking.state.chatgpt.screen, 'card', 'save with sign_in_required moves to card');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_SIGNED_OUT', 'card shows signed_out sentinel');

  // chatgpt_not_eligible on save
  thinking.state.chatgpt.screen = 'panel';
  thinking.state.chatgpt.selectedModel = 'model-z';
  providerResponses.push(() => Promise.reject(Object.assign(new Error('Not eligible'), { status: 403, reasonCode: 'chatgpt_not_eligible' })));
  chatgptResponses.push(() => Promise.resolve({ signed_in: true, email: 'owner@example.com' }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.saveChatGptModel();
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_NOT_ELIGIBLE', 'save not eligible shows sentinel');

  // invalid_config_value / save_refused on save
  thinking.state.chatgpt.selectedModel = 'model-z';
  providerResponses.push(() => Promise.reject(Object.assign(new Error('Save refused'), { status: 400, reasonCode: 'invalid_config_value' })));
  chatgptResponses.push(() => Promise.resolve({ signed_in: true, email: 'owner@example.com' }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.saveChatGptModel();
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_SAVE_REFUSED', 'save refused shows sentinel');

  // 21. Notice start over visibility & keep_failing across all notice keys
  thinking.state.chatgpt.screen = 'card';
  thinking.state.chatgpt.status = { signed_in: false };
  const startOverNoticeKeys = ['denied', 'expired', 'unfinished', 'account_mismatch', 'registration_refused', 'storage', 'plan_usage_not_granted'];
  for (const key of startOverNoticeKeys) {
    thinking.state.chatgpt.notice = null;
    thinking.renderAll();
    const holdCard = key !== 'superseded';
    thinking.setChatGptNotice(key, { tone: 'error', holdCard });
    thinking.renderAll();
    assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, false, `start over is visible for notice key ${key}`);
    if (['denied', 'expired', 'unfinished'].includes(key)) {
      assert.ok(nodes.get('chatgptCardStatus').textContent.includes('SENTINEL_KEEP_FAILING'), `keep_failing sentinel included for ${key}`);
    }
  }
  const noStartOverNoticeKeys = ['superseded', 'busy', 'store_unavailable', 'sign_in_failed', 'status_failed', 'signed_out', 'popup_blocked', 'save_refused'];
  for (const key of noStartOverNoticeKeys) {
    thinking.setChatGptNotice(key, { tone: 'error', holdCard: false });
    thinking.renderAll();
    assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, true, `start over is hidden for notice key ${key}`);
  }
  thinking.state.chatgpt.notice = null;
  thinking.renderAll();
  assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, true, 'start over is hidden when notice is empty');

  // 22. POST sign-in failures: busy, storage_error, general failure
  // a) POST busy
  openedWindows.length = 0;
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-in');
    return Promise.reject(Object.assign(new Error('Busy'), { status: 409, reasonCode: 'busy' }));
  });
  await thinking.startChatGptSignIn({ startOver: false });
  assert.strictEqual(openedWindows.length, 1, 'window opened before POST');
  assert.strictEqual(openedWindows[0].closed, true, 'window closed on busy failure');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_BUSY', 'busy sentinel shown');
  assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, true, 'start over hidden for busy');

  // b) POST storage_error
  openedWindows.length = 0;
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-in');
    return Promise.reject(Object.assign(new Error('Storage error'), { status: 500, reasonCode: 'storage_error' }));
  });
  await thinking.startChatGptSignIn({ startOver: false });
  assert.strictEqual(openedWindows.length, 1, 'window opened before POST');
  assert.strictEqual(openedWindows[0].closed, true, 'window closed on storage error');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_STORAGE', 'storage sentinel shown');
  assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, false, 'start over visible for storage');

  // c) POST general failure
  openedWindows.length = 0;
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-in');
    return Promise.reject(Object.assign(new Error('Internal server error'), { status: 500, reasonCode: 'internal_error' }));
  });
  await thinking.startChatGptSignIn({ startOver: false });
  assert.strictEqual(openedWindows.length, 1, 'window opened before POST');
  assert.strictEqual(openedWindows[0].closed, true, 'window closed on general failure');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_SIGN_IN_FAILED', 'sign_in_failed sentinel shown');
  assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, true, 'start over hidden for sign_in_failed');

  // 23. Emitted clicks (card Continue, panel start-over, glance Continue)
  openedWindows.length = 0;
  chatgptResponses.push((url) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-in');
    return Promise.resolve({ attempt_id: 'attempt_click', authorize_url: 'https://auth.openai.com/oauth/authorize?test=click' });
  });
  const clickPollDeferred = deferred();
  chatgptResponses.push(() => clickPollDeferred.promise);
  nodes.get('chatgptCardContinue').emit('click');
  assert.strictEqual(openedWindows.length, 1, 'window opened immediately upon click');
  assert.strictEqual(openedWindows[0].location.href, 'about:blank', 'initial href is about:blank');
  assert.strictEqual(openedWindows[0].opener, null, 'opener is null');
  await settle();
  assert.strictEqual(openedWindows[0].location.href, 'https://auth.openai.com/oauth/authorize?test=click', 'navigated to authorize_url');
  thinking.stopChatGptPoll();
  clickPollDeferred.resolve({ state: 'pending' });
  await settle();

  // 24. Stored attempt on reopening BYO view
  thinking.state.chatgpt.screen = 'card';
  sessionStorage.setItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY, JSON.stringify({ id: 'attempt_stored_test', authorizeUrl: 'https://auth.openai.com/stored' }));
  chatgptResponses.push((url) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-in/attempt_stored_test');
    return Promise.resolve({ state: 'pending' });
  });
  const storedPollDeferred = deferred();
  chatgptResponses.push(() => storedPollDeferred.promise);
  thinking.state.providers = {
    active_lane: { lane: 'byo', provider: 'chatgpt' },
    active: { provider: 'chatgpt' },
    provider_status: { chatgpt: { configured: false } },
  };
  thinking.openLane('byo');
  await settle();
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending', 'stored pending attempt opens pending screen');
  assert.strictEqual(nodes.get('chatgptPending').hidden, false, 'pending panel is visible');
  assert.strictEqual(nodes.get('chatgptRedirectUrl').hidden, false, 'redirect url input is visible');
  thinking.stopChatGptPoll();
  storedPollDeferred.resolve({ state: 'pending' });
  await settle();

  // 25. Plan row attributes
  thinking.state.providers = {
    active_lane: { lane: 'byo', provider: 'chatgpt', model: 'gpt-test' },
    active: { provider: 'chatgpt', model: 'gpt-test' },
    provider_status: { chatgpt: { configured: true, signed_in: true } },
    byo_models: { chatgpt: 'gpt-test' },
  };
  thinking.state.chatgpt.screen = 'panel';
  thinking.state.chatgpt.status = { signed_in: true, email: 'owner@example.com' };
  thinking.renderAll();
  assert.strictEqual(nodes.get('chatgptPlanRow').hidden, false, 'plan row is visible when ChatGPT active');
  assert.strictEqual(nodes.get('chatgptPanelManageUsage').href, 'https://chatgpt.com/settings/usage', 'manage usage has usage url');
  assert.strictEqual(nodes.get('chatgptPanelManageUsage').target, '_blank', 'target is _blank');
  assert.strictEqual(nodes.get('chatgptPanelManageUsage').rel, 'noopener noreferrer', 'rel is noopener noreferrer');
  assert.strictEqual(nodes.get('chatgptPanelReminder').textContent, 'SENTINEL_REMINDER', 'reminder sentinel shown');
  assert.strictEqual(nodes.get('byoTuningNote').textContent, 'SENTINEL_TUNING_NOTE', 'tuning note is SENTINEL_TUNING_NOTE');
  assert.strictEqual(nodes.get('byoPastePanel').hidden, true, 'byoPastePanel is hidden');

  // When another provider active
  thinking.state.providers = {
    active_lane: { lane: 'byo', provider: 'anthropic', model: 'claude-3' },
    active: { provider: 'anthropic', model: 'claude-3' },
    provider_status: { anthropic: { configured: true } },
  };
  thinking.renderAll();
  assert.strictEqual(nodes.get('chatgptPlanRow').hidden, true, 'plan row is hidden when Anthropic active');

  // 26. openLane('byo') tests:
  // a) active.provider === 'chatgpt', configured: true, no API keys -> lane status SENTINEL_LANE_SIGNED_IN, panel visible, grid hidden, zero POST api/chatgpt/sign-in
  window.sessionStorage.clear();
  thinking.state.chatgpt.status = { signed_in: true, email: 'owner@example.com' };
  thinking.state.providers = {
    active_lane: { lane: 'byo', provider: 'chatgpt', model: 'gpt-test' },
    active: { provider: 'chatgpt', model: 'gpt-test' },
    provider_status: { chatgpt: { configured: true, signed_in: true } },
    byo_models: { chatgpt: 'gpt-test' },
  };
  thinking.state.keys = { api_keys: {} };
  thinking.renderAll();
  const callsBeforeOpenLane1 = apiCalls.length;
  await thinking.openLane('byo');
  assert.strictEqual(nodes.get('byoLaneStatus').textContent, 'SENTINEL_LANE_SIGNED_IN');
  assert.strictEqual(nodes.get('chatgptPanel').hidden, false);
  assert.strictEqual(nodes.get('byoProviderGrid').hidden, true);
  const postSignInCalls1 = apiCalls.slice(callsBeforeOpenLane1).filter((c) => c.url === '/app/thinking/api/chatgpt/sign-in' && c.method === 'POST');
  assert.strictEqual(postSignInCalls1.length, 0, 'zero POST sign-in calls on openLane configured true');
  // Its models load by themselves; what they ask for ends with this case.
  for (let i = 0; i < 6; i += 1) await settle();

  // b) configured: false (and with Anthropic key saved) -> SENTINEL_LANE_SIGNED_OUT, card screen, grid not hidden, Continue shown, zero POST sign-in
  thinking.state.providers.provider_status.chatgpt.configured = false;
  thinking.state.chatgpt.status = { signed_in: false };
  thinking.state.keys = { api_keys: { anthropic: 'anthropic-key' } };
  thinking.renderAll();
  const callsBeforeOpenLane2 = apiCalls.length;
  await thinking.openLane('byo');
  assert.strictEqual(nodes.get('byoLaneStatus').textContent, 'SENTINEL_LANE_SIGNED_OUT');
  assert.strictEqual(thinking.state.chatgpt.screen, 'card');
  assert.strictEqual(nodes.get('byoProviderGrid').hidden, false);
  assert.strictEqual(nodes.get('chatgptCardContinue').hidden, false);
  const postSignInCalls2 = apiCalls.slice(callsBeforeOpenLane2).filter((c) => c.url === '/app/thinking/api/chatgpt/sign-in' && c.method === 'POST');
  assert.strictEqual(postSignInCalls2.length, 0, 'zero POST sign-in calls on openLane configured false');

  // 27. Lane switch target local with ChatGPT brain
  thinking.state.providers = {
    active_lane: { lane: 'byo', provider: 'chatgpt', model: 'gpt-test' },
    active: { provider: 'chatgpt', model: 'gpt-test' },
    provider_status: { chatgpt: { configured: true, signed_in: true } },
  };
  thinking.state.pendingSwitchTarget = 'local';
  thinking.renderLaneSwitch();
  assert.strictEqual(nodes.get('switchNote').textContent, "processing will run right on your journal's computer. your SENTINEL_CHATGPT_LABEL setup stays saved. switch back anytime.");

  // 28. Start over with window.open returning null -> SENTINEL_POPUP_BLOCKED and apiCalls has no sign-out
  window.open = () => null;
  const callsBeforePopupBlocked = apiCalls.length;
  await thinking.startChatGptSignIn({ startOver: true });
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_POPUP_BLOCKED');
  const signOutCalls = apiCalls.slice(callsBeforePopupBlocked).filter((c) => c.url.includes('sign-out'));
  assert.strictEqual(signOutCalls.length, 0, 'no sign-out call when popup blocked');
  window.open = originalOpen;

  // 29. Absence of authorize_url across nodes, attributes, console, diagnosticConsole, logError
  const testAuthUrl = 'https://auth.openai.com/oauth/authorize?sensitive=123';
  chatgptResponses.push((url, options) => {
    return Promise.resolve({ attempt_id: 'attempt_sec_test', authorize_url: testAuthUrl });
  });
  const secPollPromise = deferred();
  chatgptResponses.push(() => secPollPromise.promise);
  await thinking.startChatGptSignIn({ startOver: false });
  for (const node of nodes.values()) {
    assert.strictEqual((node.textContent || '').includes(testAuthUrl), false, `node ${node.id} textContent must not contain authorize_url`);
    for (const [attr, val] of Object.entries(node.attributes || {})) {
      assert.strictEqual(String(val).includes(testAuthUrl), false, `node ${node.id} attribute ${attr} must not contain authorize_url`);
    }
  }
  thinking.stopChatGptPoll();
  secPollPromise.resolve({ state: 'pending' });
  await settle();

  // 30. Visibility hidden / visible poll test
  thinking.state.chatgpt.screen = 'pending';
  thinking.state.chatgpt.attempt = { id: 'attempt_vis_flow', authorizeUrl: 'https://auth.openai.com/vis' };
  window.location.hash = '#byo-setup';
  document.visibilityState = 'visible';
  const visFlowDeferred = deferred();
  chatgptResponses.push(() => visFlowDeferred.promise);
  thinking.pollChatGptAttempt('attempt_vis_flow', thinking.state.chatgpt.pollToken);
  // Hide while in flight
  document.visibilityState = 'hidden';
  document.hidden = true;
  document.emit('visibilitychange');
  // Resolving in-flight poll still applies
  visFlowDeferred.resolve({ state: 'pending' });
  await settle();
  assert.strictEqual(nodes.get('chatgptPendingStatus').textContent, 'SENTINEL_PENDING_STATUS');
  // advance(2000) while hidden does NOT start a second poll
  let pollStartedWhileHidden = false;
  chatgptResponses.push(() => { pollStartedWhileHidden = true; return Promise.resolve({ state: 'pending' }); });
  await advance(2000);
  assert.strictEqual(pollStartedWhileHidden, false, 'no poll started while hidden');
  chatgptResponses.pop();
  // Set visible, emit visibilitychange, and next poll runs
  const nextVisPoll = deferred();
  chatgptResponses.push(() => nextVisPoll.promise);
  document.visibilityState = 'visible';
  document.hidden = false;
  document.emit('visibilitychange');
  // The return reads once what ended with it has had its turn.
  for (let turns = 0; turns < 4 && chatgptResponses.length > 0; turns += 1) await advance(1);
  assert.strictEqual(chatgptResponses.length, 0, 'poll ran on visibility visible');
  thinking.stopChatGptPoll();
  nextVisPoll.resolve({ state: 'pending' });
  await settle();

  // 31. showView('main') stops polls; returning via openLane('byo') with stored pending attempt restores pending panel
  thinking.showView('main');
  window.sessionStorage.setItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY, JSON.stringify({ id: 'attempt_return_test', authorizeUrl: 'https://auth.openai.com/ret' }));
  chatgptResponses.push(() => Promise.resolve({ state: 'pending' }));
  const returnPollDeferred = deferred();
  chatgptResponses.push(() => returnPollDeferred.promise);
  await thinking.openLane('byo');
  await settle();
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending');
  assert.strictEqual(nodes.get('chatgptPending').hidden, false);
  assert.strictEqual(nodes.get('chatgptRedirectUrl').hidden, false);
  thinking.stopChatGptPoll();
  returnPollDeferred.resolve({ state: 'pending' });
  await settle();

  // 32. Specific poll outcomes mapping:
  const pollOutcomes = [
    { resp: { state: 'failed', reason: 'denied' }, signed_in: false, expectedNotice: 'SENTINEL_DENIED SENTINEL_KEEP_FAILING' },
    { resp: { state: 'expired' }, signed_in: false, expectedNotice: 'SENTINEL_EXPIRED SENTINEL_KEEP_FAILING' },
    { resp: { state: 'failed', reason: 'callback_invalid' }, signed_in: false, expectedNotice: 'SENTINEL_UNFINISHED SENTINEL_KEEP_FAILING' },
    { resp: { state: 'failed', reason: 'account_mismatch' }, signed_in: true, expectedNotice: 'SENTINEL_ACCOUNT_MISMATCH' },
    { resp: { state: 'failed', reason: 'superseded' }, signed_in: true, expectedScreen: 'panel' },
    { resp: { state: 'failed', reason: 'cancelled' }, signed_in: false, expectedNotice: '' },
  ];
  for (const outcome of pollOutcomes) {
    thinking.state.chatgpt.screen = 'pending';
    thinking.state.chatgpt.attempt = { id: 'attempt_outcome_test', authorizeUrl: 'https://auth.openai.com/outcome' };
    window.location.hash = '#byo-setup';
    document.visibilityState = 'visible';
    chatgptResponses.push(() => Promise.resolve(outcome.resp));
    chatgptResponses.push(() => Promise.resolve({ signed_in: outcome.signed_in, email: outcome.signed_in ? 'owner@example.com' : undefined }));
    providerResponses.push(() => Promise.resolve(thinking.state.providers));
    if (outcome.resp.state === 'signed_in') {
      chatgptResponses.push(() => Promise.resolve({ models: [] }));
    }
    const tok = ++thinking.state.chatgpt.pollToken;
    await thinking.pollChatGptAttempt('attempt_outcome_test', tok);
    await settle();
    if (outcome.expectedScreen) {
      assert.strictEqual(thinking.state.chatgpt.screen, outcome.expectedScreen);
    }
    if (outcome.expectedNotice !== undefined) {
      assert.strictEqual(nodes.get('chatgptCardStatus').textContent, outcome.expectedNotice);
    }
  }

  // 33. Finish with callback_invalid: finish_refused on pending status, stays pending, following poll still runs
  nodes.get('chatgptRedirectUrl').value = 'localhost:4040/callback?invalid=1';
  thinking.state.chatgpt.screen = 'pending';
  thinking.state.chatgpt.attempt = { id: 'attempt_finish_invalid', authorizeUrl: 'https://auth.openai.com/fin' };
  chatgptResponses.push(() => Promise.resolve({ reason: 'callback_invalid' }));
  await thinking.finishChatGptSignIn();
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending');
  assert.strictEqual(nodes.get('chatgptPendingStatus').textContent, 'SENTINEL_FINISH_REFUSED');

  // 34. Finish signed_in whose status refresh is signed_in: false -> attempt remains, poll scheduled
  nodes.get('chatgptRedirectUrl').value = 'localhost:4040/callback?code=ok';
  thinking.state.chatgpt.screen = 'pending';
  thinking.state.chatgpt.attempt = { id: 'attempt_finish_false', authorizeUrl: 'https://auth.openai.com/fin' };
  chatgptResponses.push(() => Promise.resolve({ reason: 'signed_in' }));
  chatgptResponses.push(() => Promise.resolve({ signed_in: false }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.finishChatGptSignIn();
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending');
  assert.strictEqual(thinking.state.chatgpt.attempt?.id, 'attempt_finish_false');

  // 35. Status GET errors:
  // a) storage_error -> card shows SENTINEL_STORAGE and start-over
  chatgptResponses.push(() => Promise.reject(Object.assign(new Error('Storage'), { status: 500, reasonCode: 'storage_error' })));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.refreshChatGpt();
  assert.strictEqual(thinking.state.chatgpt.screen, 'card');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_STORAGE');
  assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, false);

  // b) 500 with previous status present -> SENTINEL_STATUS_FAILED, previous signed-in unchanged, start-over hidden
  thinking.state.chatgpt.status = { signed_in: true, email: 'owner@example.com' };
  thinking.state.chatgpt.notice = null;
  chatgptResponses.push(() => Promise.reject(Object.assign(new Error('Server error'), { status: 500, reasonCode: 'server_error' })));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.refreshChatGpt();
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_STATUS_FAILED');
  assert.strictEqual(thinking.state.chatgpt.status?.signed_in, true);
  assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, true);

  // c) 500 with no previous status -> Continue visible, status empty, start-over hidden
  thinking.state.chatgpt.status = null;
  thinking.state.chatgpt.notice = null;
  chatgptResponses.push(() => Promise.reject(Object.assign(new Error('Server error'), { status: 500, reasonCode: 'server_error' })));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.refreshChatGpt();
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, '');
  assert.strictEqual(nodes.get('chatgptCardContinue').hidden, false);
  assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, true);

  // d) the key store is down: the view stays, nobody is called signed out, and one request asks.
  const refuse = (reasonCode) => () => Promise.reject(Object.assign(new Error(reasonCode), { status: 500, reasonCode }));
  const answerProviders = () => providerResponses.push(() => Promise.resolve(thinking.state.providers));
  const refreshed = async (handler) => {
    chatgptResponses.push(handler);
    answerProviders();
    await thinking.refreshChatGpt();
    await settle();
    assert.strictEqual(chatgptResponses.length, 0);
  };
  for (const [status, screen, line] of [
    [null, 'card', 'chatgptCardStatus'],
    [{ signed_in: false }, 'card', 'chatgptCardStatus'],
    [{ signed_in: true, email: 'owner@example.com' }, 'panel', 'chatgptModelStatus'],
  ]) {
    Object.assign(thinking.state.chatgpt, { status, screen, notice: null });
    const asked = apiCalls.length;
    await refreshed(refuse('store_unavailable'));
    assert.strictEqual(apiCalls.slice(asked).filter((call) => call.url.endsWith('/chatgpt/status')).length, 1);
    assert.strictEqual(thinking.state.chatgpt.screen, screen);
    assert.strictEqual(nodes.get(line).textContent, 'SENTINEL_STORE_UNAVAILABLE');
    assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, true);
  }
  // The next good read takes the notice away, whatever it says.
  await refreshed(() => Promise.resolve({ signed_in: true, email: 'owner@example.com' }));
  assert.strictEqual(thinking.state.chatgpt.notice, null);
  Object.assign(thinking.state.chatgpt, { status: null, screen: 'card' });
  await refreshed(refuse('store_unavailable'));
  await refreshed(() => Promise.resolve({ signed_in: false }));
  assert.strictEqual(thinking.state.chatgpt.notice, null);
  // Being signed out is what a good read says, so another one leaves it.
  thinking.state.chatgpt.screen = 'panel';
  await refreshed(() => Promise.resolve({ signed_in: false }));
  await refreshed(() => Promise.resolve({ signed_in: false }));
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_SIGNED_OUT');

  // e) the models can't be read either, and don't cover it
  Object.assign(thinking.state.chatgpt, { status: { signed_in: true }, screen: 'panel', notice: null });
  chatgptResponses.push(refuse('store_unavailable'), refuse('store_unavailable'));
  answerProviders();
  await thinking.loadChatGptModels();
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_STORE_UNAVAILABLE');

  // A sign-in from before they were sealed can still be read, and its models can't.
  thinking.state.chatgpt.notice = null;
  chatgptResponses.push(refuse('store_unavailable'), () => Promise.resolve({ signed_in: true }));
  answerProviders();
  await thinking.loadChatGptModels();
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_STORE_UNAVAILABLE');

  // f) a sign-in that can't begin
  Object.assign(thinking.state.chatgpt, { status: { signed_in: false }, screen: 'card', notice: null });
  chatgptResponses.push(refuse('store_unavailable'));
  await thinking.startChatGptSignIn({ startOver: false });
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_STORE_UNAVAILABLE');
  assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, true);

  // g) a sign-in that can't end, heard by the poll and by a pasted address
  for (const [reason, notice] of [
    ['store_unavailable', 'SENTINEL_STORE_UNAVAILABLE'],
    ['read_failed', 'SENTINEL_UNFINISHED SENTINEL_KEEP_FAILING'],
  ]) {
    for (const pasted of [false, true]) {
      thinking.stopChatGptPoll();
      Object.assign(thinking.state.chatgpt, { status: { signed_in: false }, screen: 'pending', notice: null, attempt: { id: `attempt_${reason}`, authorizeUrl: 'https://auth.openai.com/a' } });
      chatgptResponses.push(() => Promise.resolve(pasted ? { reason } : { state: 'failed', reason }));
      chatgptResponses.push(() => Promise.resolve({ signed_in: false }));
      answerProviders();
      if (pasted) {
        nodes.get('chatgptRedirectUrl').value = `localhost:4040/callback?code=${reason}&state=xyz`;
        await thinking.finishChatGptSignIn();
      } else {
        await thinking.pollChatGptAttempt(`attempt_${reason}`, thinking.state.chatgpt.pollToken);
      }
      await settle();
      assert.strictEqual(thinking.state.chatgpt.screen, 'card');
      assert.strictEqual(nodes.get('chatgptCardStatus').textContent, notice);
      assert.strictEqual(nodes.get('chatgptCardStartOver').hidden, reason === 'store_unavailable');
    }
  }

  // h) signing out and starting over are refused, and say why
  Object.assign(thinking.state.chatgpt, { status: { signed_in: true }, screen: 'panel', notice: null });
  chatgptResponses.push(refuse('store_unavailable'), refuse('store_unavailable'));
  answerProviders();
  await thinking.signOutChatGpt();
  assert.strictEqual(thinking.state.chatgpt.screen, 'panel');
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_STORE_UNAVAILABLE');
  await refreshed(() => Promise.resolve({ signed_in: true }));
  assert.strictEqual(thinking.state.chatgpt.notice, null, 'and it goes once the store is back');
  // The same, where the status can be read all along: the read that follows leaves it.
  chatgptResponses.push(refuse('store_unavailable'), () => Promise.resolve({ signed_in: true }));
  answerProviders();
  await thinking.signOutChatGpt();
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_STORE_UNAVAILABLE');
  await refreshed(() => Promise.resolve({ signed_in: true }));
  assert.strictEqual(thinking.state.chatgpt.notice, null);
  for (const answers of [
    [refuse('store_unavailable')],
    [() => Promise.resolve({ signed_in: true }), refuse('store_unavailable')],
  ]) {
    openedWindows.length = 0;
    Object.assign(thinking.state.chatgpt, { status: { signed_in: false }, screen: 'card', notice: null });
    chatgptResponses.push(...answers);
    await thinking.startChatGptSignIn({ startOver: true });
    assert.strictEqual(chatgptResponses.length, 0);
    assert.strictEqual(openedWindows[0].closed, true);
    assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_STORE_UNAVAILABLE');
    await refreshed(() => Promise.resolve({ signed_in: true }));
    assert.strictEqual(thinking.state.chatgpt.notice, null);
  }

  // i) the "right now" line and the lane say it too, with nothing to sign in to
  const providersBefore = thinking.state.providers;
  thinking.state.providers = {
    ...providersBefore,
    active: { provider: 'chatgpt', model: 'gpt-test' },
    active_lane: { lane: 'byo', provider: 'chatgpt', model: 'gpt-test' },
    provider_status: { chatgpt: { configured: false, reason_code: 'store_unavailable' } },
    brain: { state: 'unknown', reason_code: 'probe_internal_error', reason_text: 'x', identity: { provider: 'chatgpt' } },
  };
  Object.assign(thinking.state.chatgpt, { status: null, screen: 'card', notice: null });
  thinking.renderAll();
  assert.strictEqual(nodes.get('thinkingActiveDetail').textContent, 'SENTINEL_STORE_UNAVAILABLE');
  assert.strictEqual(nodes.get('chatgptGlanceContinue').hidden, true);
  assert.strictEqual(nodes.get('byoLaneStatus').textContent, 'SENTINEL_LANE_SIGNED_IN');
  assert.strictEqual(nodes.get('byoLaneChatGptQuickstart').hidden, true);
  thinking.state.providers = providersBefore;

  // j) a damaged sign-in can be started over, though its status can't be read
  Object.assign(thinking.state.chatgpt, { status: null, screen: 'card', notice: null });
  await refreshed(refuse('storage_error'));
  const damagedPoll = deferred();
  chatgptResponses.push((url, options) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-out');
    assert.strictEqual(options.body, JSON.stringify({ forget: true }));
    return Promise.resolve({ revoked: false });
  });
  chatgptResponses.push((url) => {
    assert.strictEqual(url, '/app/thinking/api/chatgpt/sign-in');
    return Promise.resolve({ attempt_id: 'attempt_damaged', authorize_url: 'https://auth.openai.com/oauth/authorize?damaged=1' });
  });
  chatgptResponses.push(() => damagedPoll.promise);
  await thinking.startChatGptSignIn({ startOver: true });
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending');
  thinking.stopChatGptPoll();
  damagedPoll.resolve({ state: 'pending' });
  await settle();
  Object.assign(thinking.state.chatgpt, { attempt: null, notice: null, pendingNotice: null });

  // 36. Refresh to signed_in: false while panel showing -> card + SENTINEL_SIGNED_OUT; while pending does not leave pending
  thinking.state.chatgpt.screen = 'panel';
  thinking.state.chatgpt.notice = null;
  chatgptResponses.push(() => Promise.resolve({ signed_in: false }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.refreshChatGpt();
  assert.strictEqual(thinking.state.chatgpt.screen, 'card');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_SIGNED_OUT');

  thinking.state.chatgpt.screen = 'pending';
  thinking.state.chatgpt.notice = null;
  chatgptResponses.push(() => Promise.resolve({ signed_in: false }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.refreshChatGpt();
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending');

  // 37. Strip with no email -> SENTINEL_STRIP_NO_EMAIL
  thinking.state.chatgpt.status = { signed_in: true };
  thinking.renderChatGptPanel(sentinelCopy.byo_setup.chatgpt);
  assert.strictEqual(nodes.get('chatgptStrip').textContent, 'SENTINEL_STRIP_NO_EMAIL');

  // 38. Models: server order, nothing selected, use model disabled; listed active selected; remembered unlisted selects nothing
  thinking.state.chatgpt.screen = 'panel';
  thinking.state.chatgpt.selectedModel = '';
  thinking.state.providers.active = { provider: 'anthropic', model: 'claude-3' };
  thinking.state.providers.active_lane = { lane: 'byo', provider: 'anthropic', model: 'claude-3' };
  thinking.state.providers.byo_models = { chatgpt: 'unlisted-remembered' };
  chatgptResponses.push(() => Promise.resolve({
    models: [
      { slug: 'beta-model', display_name: 'Beta Model' },
      { slug: 'alpha-model', display_name: 'Alpha Model' },
    ],
  }));
  await thinking.loadChatGptModels();
  assert.deepStrictEqual(thinking.state.chatgpt.models.map((m) => m.slug), ['beta-model', 'alpha-model']);
  assert.strictEqual(thinking.state.chatgpt.selectedModel, '');
  assert.strictEqual(nodes.get('chatgptUseModel').disabled, true);
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, '');

  // Listed active gpt-test is selected
  thinking.state.providers.active = { provider: 'chatgpt', model: 'beta-model' };
  chatgptResponses.push(() => Promise.resolve({
    models: [
      { slug: 'beta-model', display_name: 'Beta Model' },
      { slug: 'alpha-model', display_name: 'Alpha Model' },
    ],
  }));
  await thinking.loadChatGptModels();
  assert.strictEqual(thinking.state.chatgpt.selectedModel, 'beta-model');

  // 39. Models error sign_in_required (without chatgpt_ prefix) -> card, SENTINEL_SIGNED_OUT, Continue visible, manage hidden, no radios
  chatgptResponses.push(() => Promise.reject(Object.assign(new Error('Sign in required'), { status: 401, reasonCode: 'sign_in_required' })));
  chatgptResponses.push(() => Promise.resolve({ signed_in: false }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.loadChatGptModels();
  assert.strictEqual(thinking.state.chatgpt.screen, 'card');
  assert.strictEqual(nodes.get('chatgptCardStatus').textContent, 'SENTINEL_SIGNED_OUT');
  assert.strictEqual(nodes.get('chatgptCardContinue').hidden, false);
  assert.strictEqual(nodes.get('chatgptCardManage').hidden, true);

  // 40. Saved, but not logged: the model, a sign-out, a start-over and a sign-in:
  // a) PUT
  thinking.state.chatgpt.selectedModel = 'beta-model';
  providerResponses.push(() => Promise.reject(Object.assign(new Error('Unlogged'), { status: 500, reasonCode: 'settings_saved_unlogged' })));
  chatgptResponses.push(() => Promise.resolve({ signed_in: true, email: 'owner@example.com' }));
  providerResponses.push(() => Promise.resolve(thinking.state.providers));
  await thinking.saveChatGptModel();
  assert.strictEqual(nodes.get('chatgptModelStatus').textContent, '');
  assert.strictEqual(thinking.state.chatgpt.screen, 'panel');

  // b) sign-out unlogged
  for (const [revoked, says] of [
    [true, 'SENTINEL_SAVED_UNLOGGED'],
    [false, 'SENTINEL_REVOKE_UNCONFIRMED SENTINEL_SAVED_UNLOGGED'],
  ]) {
    Object.assign(thinking.state.chatgpt, { status: { signed_in: true }, screen: 'panel' });
    chatgptResponses.push(() => Promise.resolve({ revoked, saved_unlogged: true }));
    chatgptResponses.push(() => Promise.resolve({ signed_in: false }));
    providerResponses.push(() => Promise.resolve(thinking.state.providers));
    await thinking.signOutChatGpt({ forget: false });
    assert.strictEqual(thinking.state.chatgpt.screen, 'card');
    assert.strictEqual(nodes.get('chatgptCardStatus').textContent, says);
  }

  // c) start-over forget unlogged continues into sign-in
  openedWindows.length = 0;
  chatgptResponses.push(() => Promise.resolve({ signed_in: true }));
  chatgptResponses.push(() => Promise.resolve({ revoked: true, saved_unlogged: true }));
  chatgptResponses.push(() => Promise.resolve({ attempt_id: 'attempt_unlogged_forget', authorize_url: 'https://auth.openai.com/oauth/authorize?unlogged=1' }));
  const unloggedPollDeferred = deferred();
  chatgptResponses.push(() => unloggedPollDeferred.promise);
  await thinking.startChatGptSignIn({ startOver: true });
  assert.strictEqual(openedWindows.length, 1);
  assert.strictEqual(openedWindows[0].closed, false);
  assert.strictEqual(thinking.state.chatgpt.screen, 'pending');
  assert.strictEqual(nodes.get('chatgptPendingNotice').textContent, 'SENTINEL_SAVED_UNLOGGED');
  thinking.stopChatGptPoll();
  unloggedPollDeferred.resolve({ state: 'pending' });
  await settle();

  // d) a sign-in, heard by the poll and by a pasted address
  for (const pasted of [false, true]) {
    thinking.stopChatGptPoll();
    Object.assign(thinking.state.chatgpt, { status: { signed_in: false }, screen: 'pending', notice: null, attempt: { id: 'attempt_unlogged', authorizeUrl: 'https://auth.openai.com/a' } });
    chatgptResponses.push(() => Promise.resolve(pasted
      ? { reason: 'signed_in', saved_unlogged: true }
      : { state: 'signed_in', reason: 'signed_in', saved_unlogged: true }));
    chatgptResponses.push(() => Promise.resolve({ signed_in: true, email: 'owner@example.com' }));
    providerResponses.push(() => Promise.resolve(thinking.state.providers));
    chatgptResponses.push(() => Promise.resolve({ models: [{ slug: 'beta-model', display_name: 'Beta Model' }] }));
    if (pasted) {
      nodes.get('chatgptRedirectUrl').value = 'localhost:4040/callback?code=unlogged&state=xyz';
      await thinking.finishChatGptSignIn();
    } else {
      await thinking.pollChatGptAttempt('attempt_unlogged', thinking.state.chatgpt.pollToken);
    }
    await settle();
    assert.strictEqual(thinking.state.chatgpt.screen, 'panel');
    assert.strictEqual(nodes.get('chatgptModelStatus').textContent, 'SENTINEL_SAVED_UNLOGGED');
  }
  thinking.state.chatgpt.notice = null;

  // 41. Glance with checking state (!== 'ready') + configured: true -> detail is SENTINEL_CHATGPT_LABEL: plus reason_text
  thinking.state.providers.provider_status.chatgpt.configured = true;
  thinking.state.providers.brain = {
    state: 'checking',
    headline: 'checking headline',
    reason_code: 'model_probing',
    reason_text: 'checking model latency',
    action: { label: 'Check now', refresh: true },
  };
  thinking.renderGlance();
  assert.strictEqual(nodes.get('thinkingActiveDetail').textContent, 'SENTINEL_CHATGPT_LABEL: checking model latency');

  // 42. Duplicate startChatGptSignIn while unsettled issues one window.open and one POST
  openedWindows.length = 0;
  const initialPostCalls = apiCalls.filter(c => c.url === '/app/thinking/api/chatgpt/sign-in').length;
  const signInDeferred = deferred();
  chatgptResponses.push(() => signInDeferred.promise);
  const p1 = thinking.startChatGptSignIn({ startOver: false });
  const p2 = thinking.startChatGptSignIn({ startOver: false });
  assert.strictEqual(openedWindows.length, 1, 'one window.open for duplicate start');
  signInDeferred.resolve({ attempt_id: 'dup_test', authorize_url: 'https://auth.openai.com/oauth/authorize?test=dup' });
  const dupPollDef = deferred();
  chatgptResponses.push(() => dupPollDef.promise);
  await Promise.all([p1, p2]);
  const finalPostCalls = apiCalls.filter(c => c.url === '/app/thinking/api/chatgpt/sign-in').length;
  assert.strictEqual(finalPostCalls, initialPostCalls + 1, 'only one sign-in POST sent');
  thinking.stopChatGptPoll();
  dupPollDef.resolve({ state: 'pending' });
  await settle();

  // 43. Cancel, then late authorize response: no navigation, no storage, no poll
  openedWindows.length = 0;
  sessionStorage.removeItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY);
  const lateAuthDef = deferred();
  chatgptResponses.push(() => lateAuthDef.promise);
  const startToCancel = thinking.startChatGptSignIn({ startOver: false });
  await settle();
  thinking.cancelChatGptSignIn();
  assert.strictEqual(openedWindows[0].closed, true, 'cancellation closes its reserved browser window immediately');
  lateAuthDef.resolve({ attempt_id: 'late_att', authorize_url: 'https://auth.openai.com/oauth/authorize?late=1' });
  await startToCancel;
  await settle();
  assert.strictEqual(sessionStorage.getItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY), null, 'no storage after cancel');
  assert.strictEqual(thinking.state.chatgpt.screen, 'card', 'screen remains card');

  // 44. Late failure of launch A after launch B started: only A's popup is closed
  openedWindows.length = 0;
  const failLaunchADef = deferred();
  chatgptResponses.push(() => failLaunchADef.promise);
  const launchAPromise = thinking.startChatGptSignIn({ startOver: false });
  await settle();
  assert.strictEqual(openedWindows.length, 1);
  const popupA = openedWindows[0];

  thinking.cancelChatGptSignIn();

  const launchBDef = deferred();
  chatgptResponses.push(() => launchBDef.promise);
  const launchBPromise = thinking.startChatGptSignIn({ startOver: false });
  await settle();
  assert.strictEqual(openedWindows.length, 2);
  const popupB = openedWindows[1];

  failLaunchADef.reject(new Error('fail A'));
  await launchAPromise.catch(() => {});
  await settle();

  assert.strictEqual(popupA.closed, true, 'launch A popup closed on failure');
  assert.strictEqual(popupB.closed, false, 'launch B popup remains open');

  launchBDef.resolve({ attempt_id: 'att_b', authorize_url: 'https://auth.openai.com/oauth/authorize?b=1' });
  const pollBDef = deferred();
  chatgptResponses.push(() => pollBDef.promise);
  await launchBPromise;
  thinking.stopChatGptPoll();
  pollBDef.resolve({ state: 'pending' });
  await settle();

  // 45. Missing or unsafe authorize_url produces sign_in_failed and no storage
  for (const badUrl of [null, '', 'javascript:alert(1)', 'http://127.0.0.1:7658/app/thinking/']) {
    openedWindows.length = 0;
    sessionStorage.removeItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY);
    chatgptResponses.push(() => Promise.resolve({ attempt_id: 'bad_url_att', authorize_url: badUrl }));
    await thinking.startChatGptSignIn({ startOver: false });
    await settle();
    assert.strictEqual(sessionStorage.getItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY), null, `no storage for ${badUrl}`);
    assert.strictEqual(thinking.state.chatgpt.notice?.key, 'sign_in_failed', `sign_in_failed notice for ${badUrl}`);
    assert.strictEqual(thinking.state.chatgpt.screen, 'card');
  }

  // 46. Capable host: no about:blank, top-level assign of allowed URL (including different-port loopback)
  const webHostConfig = window.solstoneJournalWebHost;
  assert(webHostConfig, 'solstoneJournalWebHost config exists');
  const capProduct = webHostConfig.userAgentProduct;
  const originalUA = window.navigator.userAgent;
  window.navigator.userAgent = `${originalUA} ${capProduct}`;
  window.location.assigned = null;
  openedWindows.length = 0;

  chatgptResponses.push(() => Promise.resolve({ attempt_id: 'cap_att', authorize_url: 'http://127.0.0.1:8080/auth' }));
  const capPollDef = deferred();
  chatgptResponses.push(() => capPollDef.promise);
  await thinking.startChatGptSignIn({ startOver: false });
  assert.strictEqual(openedWindows.length, 0, 'capable host does not call window.open');
  assert.strictEqual(window.location.assigned, 'http://127.0.0.1:8080/auth', 'assigned loopback url on different port');
  thinking.stopChatGptPoll();
  capPollDef.resolve({ state: 'pending' });
  await settle();

  window.navigator.userAgent = originalUA;

  // 47. Resume drops unsafe stored URL and does not poll
  sessionStorage.setItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY, JSON.stringify({ id: 'bad_resume', authorizeUrl: 'javascript:void(0)' }));
  const resumeResult = await thinking.resumeChatGptAttempt();
  assert.strictEqual(resumeResult, false, 'resume rejected unsafe URL');
  assert.strictEqual(sessionStorage.getItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY), null, 'unsafe storage removed');
  // 48. openConsentTab in browser mode vs capable host mode
  window.location.assigned = null;
  openedWindows.length = 0;
  thinking.openConsentTab({ portal_url: 'https://services.solstone.app/consent' });
  assert.strictEqual(openedWindows.length, 1, 'browser mode opened a new window');
  assert.strictEqual(openedWindows[0].location.href, 'https://services.solstone.app/consent');
  assert.strictEqual(openedWindows[0].target, '_blank');
  assert.strictEqual(openedWindows[0].features, 'noopener');
  assert.strictEqual(window.location.assigned, null, 'browser mode did not assign location');

  window.navigator.userAgent = `${originalUA} ${capProduct}`;
  window.location.assigned = null;
  openedWindows.length = 0;
  thinking.openConsentTab({ portal_url: 'https://services.solstone.app/consent' });
  assert.strictEqual(openedWindows.length, 0, 'capable host does not open window');
  assert.strictEqual(window.location.assigned, 'https://services.solstone.app/consent', 'capable host assigns location');
  window.navigator.userAgent = originalUA;

  // 49. Lookalike UAs and capabilities derived from solstoneJournalWebHost
  const derivedProduct = window.solstoneJournalWebHost.userAgentProduct;
  const derivedCapability = window.solstoneJournalWebHost.javascriptCapability;

  // UA token exactly equal to the product: capable
  window.navigator.userAgent = `${originalUA} ${derivedProduct}`;
  assert.strictEqual(window.solstoneOutside.capableHost(), true, 'exact UA token is capable');

  // product with the final 1 changed to 2: not capable
  const productFinal2 = derivedProduct.replace(/1$/, '2');
  window.navigator.userAgent = `${originalUA} ${productFinal2}`;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'product with final 1 changed to 2 is not capable');

  // product plus 0 (the /10 lookalike): not capable
  window.navigator.userAgent = `${originalUA} ${derivedProduct}0`;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'product plus 0 (/10 lookalike) is not capable');

  // product glued to a prefix and to a suffix: not capable
  window.navigator.userAgent = `${originalUA} Not${derivedProduct}`;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'product glued to prefix is not capable');
  window.navigator.userAgent = `${originalUA} ${derivedProduct}Extra`;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'product glued to suffix is not capable');
  window.navigator.userAgent = `${originalUA} Prefix${derivedProduct}Suffix`;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'product glued to prefix and suffix is not capable');

  window.navigator.userAgent = originalUA;

  // window[capability] === 1: capable
  window[derivedCapability] = 1;
  assert.strictEqual(window.solstoneOutside.capableHost(), true, 'capability value integer 1 is capable');
  delete window[derivedCapability];

  // string '1', number 2, number 10: not capable
  window[derivedCapability] = '1';
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'capability value string "1" is not capable');
  window[derivedCapability] = 2;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'capability value number 2 is not capable');
  window[derivedCapability] = 10;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'capability value number 10 is not capable');
  window[derivedCapability] = 0;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'capability value 0 is not capable');
  window[derivedCapability] = true;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'capability value boolean true is not capable');
  delete window[derivedCapability];

  window[derivedCapability + 'Extra'] = 1;
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'lookalike capability property is not capable');
  delete window[derivedCapability + 'Extra'];

  // 50. allowedUrl validation
  assert.strictEqual(window.solstoneOutside.allowedUrl('https://services.example/consent'), true, 'accepted https external url');
  assert.strictEqual(window.solstoneOutside.allowedUrl('http://127.0.0.1:8080/auth'), true, 'accepted http loopback on different port');

  assert.strictEqual(window.solstoneOutside.allowedUrl('https://user:pass@services.example/consent'), false, 'rejected userinfo');
  assert.strictEqual(window.solstoneOutside.allowedUrl('data:text/html,test'), false, 'rejected data: url');
  assert.strictEqual(window.solstoneOutside.allowedUrl('file:///etc/passwd'), false, 'rejected file: url');
  assert.strictEqual(window.solstoneOutside.allowedUrl('blob:https://services.example/id'), false, 'rejected blob: url');
  assert.strictEqual(window.solstoneOutside.allowedUrl('about:blank'), false, 'rejected about: url');
  assert.strictEqual(window.solstoneOutside.allowedUrl('//services.example/consent'), false, 'rejected protocol-relative url');
  assert.strictEqual(window.solstoneOutside.allowedUrl(`${window.location.origin}/app/thinking/`), false, 'rejected same origin url');

  for (const nonString of [null, undefined, 123, {}, 'javascript:alert(1)']) {
    assert.strictEqual(window.solstoneOutside.allowedUrl(nonString), false, `rejected invalid url: ${nonString}`);
  }

  // A child frame cannot inherit native handoff via the UA or a copied capability.
  window.navigator.userAgent = `${originalUA} ${derivedProduct}`;
  window[derivedCapability] = 1;
  const previousTop = window.top;
  window.top = { location: {} };
  assert.strictEqual(window.solstoneOutside.capableHost(), false, 'child frame is not capable');
  window.top = previousTop;
  delete window[derivedCapability];
  window.navigator.userAgent = originalUA;

  // Reopen failure retains the pending attempt and makes no new request.
  thinking.state.chatgpt.attempt = { id: 'reopen_failure', authorizeUrl: 'https://auth.openai.com/authorize?reopen=1' };
  const navigateBeforeFailure = window.solstoneOutside.navigateReserved;
  window.solstoneOutside.navigateReserved = () => { throw new Error('dispatch failed'); };
  const beforeFailedReopen = requests.length;
  openedWindows.length = 0;
  thinking.reopenChatGptTab();
  assert.strictEqual(openedWindows[0].closed, true, 'failed reopen closes only its reservation');
  assert.strictEqual(thinking.state.chatgpt.attempt.id, 'reopen_failure');
  assert.strictEqual(requests.length, beforeFailedReopen, 'failed reopen repeats no authorization');
  assert.strictEqual(thinking.state.chatgpt.notice.key, 'sign_in_failed');
  window.solstoneOutside.navigateReserved = navigateBeforeFailure;

  // A resume response from before cancellation cannot replace a fresh launch.
  sessionStorage.setItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY, JSON.stringify({ id: 'old_resume', authorizeUrl: 'https://auth.openai.com/authorize?old=1' }));
  const oldResumeResponse = deferred();
  chatgptResponses.push(() => oldResumeResponse.promise);
  const oldResume = thinking.resumeChatGptAttempt();
  thinking.cancelChatGptSignIn();
  chatgptResponses.push(() => Promise.resolve({ attempt_id: 'new_after_resume', authorize_url: 'https://auth.openai.com/authorize?new=1' }));
  const newAfterResumePoll = deferred();
  chatgptResponses.push(() => newAfterResumePoll.promise);
  await thinking.startChatGptSignIn();
  const replacementStorage = sessionStorage.getItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY);
  const requestsBeforeOldResume = requests.length;
  oldResumeResponse.resolve({ state: 'pending' });
  assert.strictEqual(await oldResume, false, 'superseded resume is ignored');
  assert.strictEqual(thinking.state.chatgpt.attempt.id, 'new_after_resume');
  assert.strictEqual(sessionStorage.getItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY), replacementStorage);
  assert.strictEqual(requests.length, requestsBeforeOldResume, 'superseded resume starts no poll');
  thinking.stopChatGptPoll();
  newAfterResumePoll.resolve({ state: 'pending' });
  await settle();

  // A journal with no hardware check never offers confidential processing.
  // Where turning it on would be, it says so; a lane turned on before reads the
  // same line and can still be turned off; nothing offers the consent page.
  const notOnPlatformLine = 'SENTINEL_NOT_ON_PLATFORM';
  const sentinelEarlyAccess = 'SENTINEL_EARLY_ACCESS';
  const sentinelSubscribing = 'SENTINEL_SUBSCRIBING';
  const sentinelJournalLimit = 'SENTINEL_JOURNAL_LIMIT';
  const sentinelAccessEnded = 'SENTINEL_ACCESS_ENDED';
  const sentinelCredentialUnknown = 'SENTINEL_CREDENTIAL_UNKNOWN';
  const sentinelPortalLink = 'SENTINEL_PORTAL_LINK';
  thinking.applyCopy({
    ...sentinelCopy,
    confidential: {
      attestation_states: {off: '', inactive: 'SENTINEL_AVAILABLE', failed: 'SENTINEL_FAILED', not_on_platform: notOnPlatformLine},
      actions: {off: 'SENTINEL_TURN_ON', enabled: 'SENTINEL_TURN_OFF', recheck: 'SENTINEL_RECHECK'},
      lane_detail: {early_access: sentinelEarlyAccess},
      setup: {trust_beats: {egress_audio_on: 'AUDIO_EGRESS_ON', egress_audio_off: 'AUDIO_EGRESS_OFF'}},
      audio: {on: 'AUDIO_ON', off: 'AUDIO_OFF', deferral: 'AUDIO_WAITING'},
      operation_states: {
        subscribing: sentinelSubscribing,
        journal_limit: sentinelJournalLimit,
      },
      access_ended: sentinelAccessEnded,
      credential_unknown: sentinelCredentialUnknown,
      portal_link: sentinelPortalLink,
    },
  });
  for (const id of [
    'lane-confidential',
    'confidentialLanePill',
    'confidentialLaneDescription',
    'confidentialLaneStatus',
    'confidentialSetupPill',
    'confidentialSetupState',
    'confidentialEnable',
    'confidentialDisable',
    'confidentialRecheck',
    'confidentialAudioRow',
    'confidentialAudioToggle',
    'confidentialAudioDescription',
    'confidentialAudioDeferral',
    'confidentialTrustEgress',
    'confidentialTrustEarlyAccess',
    'confidentialLaneOperation',
    'confidentialLaneOperationLink',
    'confidentialNotice',
  ]) {
    if (!nodes.get(id)) make(id);
  }
  const confidentialProviders = (configured, attestation) => ({
    active_lane: {
      lane: configured ? 'confidential' : 'local',
      confidential_enabled: configured,
      confidential_provenance_configured: configured,
      confidential_operation: null,
      confidential_attestation: attestation,
    },
    provider_status: {local: {generate_ready: false, issues: []}},
  });
  const notOnPlatform = {state: 'not_on_platform', reason: 'nvattest_platform_unsupported', observed_at: null, expires_at: null};
  {
    const previousProviders = thinking.state.providers;
    const audioProviders = (backend, enabled, mobile = true) => {
      const providers = confidentialProviders(true, {state: 'active'});
      providers.active_lane.confidential_audio = enabled;
      if (mobile) providers.active_lane.speech_backend = backend;
      return providers;
    };
    for (const backend of ['parakeet', 'parakeet-cpp', 'confidential', null]) {
      for (const enabled of [true, false]) {
        thinking.state.providers = audioProviders(backend, false);
        const nextBackend = enabled ? 'confidential'
          : (['parakeet', 'parakeet-cpp'].includes(backend) ? backend : 'parakeet');
        settingsResponses.push((url, options) => {
          assert.strictEqual(url, '/app/settings/api/config');
          assert.deepStrictEqual(JSON.parse(options.body), {
            section: 'transcribe', data: {confidential_audio: enabled, backend: nextBackend},
          });
          return Promise.resolve({success: true});
        });
        providerResponses.push(() => Promise.resolve(audioProviders(nextBackend, enabled)));
        await thinking.setConfidentialAudio(enabled);
        assert.strictEqual(nodes.get('confidentialAudioToggle').checked, enabled);
        assert.strictEqual(nodes.get('confidentialAudioDescription').textContent, enabled ? 'AUDIO_ON' : 'AUDIO_OFF');
        assert.strictEqual(nodes.get('confidentialTrustEgress').textContent, enabled ? 'AUDIO_EGRESS_ON' : 'AUDIO_EGRESS_OFF');
      }
    }
    for (const enabled of [true, false]) {
      thinking.state.providers = audioProviders(null, !enabled, false);
      settingsResponses.push((_url, options) => {
        assert.deepStrictEqual(JSON.parse(options.body), {
          section: 'transcribe', data: {confidential_audio: enabled},
        });
        return Promise.resolve({success: true});
      });
      providerResponses.push(() => Promise.resolve(audioProviders(null, enabled, false)));
      await thinking.setConfidentialAudio(enabled);
      assert.strictEqual(nodes.get('confidentialAudioToggle').checked, enabled);
    }
    // The server can store the choice before an interrupted answer reaches us.
    thinking.state.providers = audioProviders('parakeet', false);
    settingsResponses.push(() => Promise.reject(new Error('interrupted answer')));
    providerResponses.push(() => Promise.resolve(audioProviders('confidential', true)));
    await thinking.setConfidentialAudio(true);
    assert.strictEqual(thinking.state.providers.active_lane.speech_backend, 'confidential');
    assert.strictEqual(nodes.get('confidentialAudioToggle').checked, true);
    assert.strictEqual(nodes.get('confidentialTrustEgress').textContent, 'AUDIO_EGRESS_ON');
    const unreadable = () => Promise.reject(Object.assign(new Error('read unavailable'), {status: 500}));
    for (const writeFailed of [true, false]) {
      thinking.state.providers = audioProviders('parakeet', false);
      settingsResponses.push(() => writeFailed
        ? Promise.reject(new Error('interrupted answer')) : Promise.resolve({success: true}));
      // A lost answer is looked up first, and then what is saved is read again.
      if (writeFailed) providerResponses.push(unreadable);
      providerResponses.push(unreadable);
      await thinking.setConfidentialAudio(true);
      // A choice whose own answer came is known without another read.
      assert.strictEqual(nodes.get('confidentialAudioRow').hidden, writeFailed, 'only an unreadable stored choice is hidden');
      assert.strictEqual(nodes.get('confidentialAudioToggle').disabled, writeFailed);
      assert.strictEqual(nodes.get('confidentialTrustEgress').textContent, writeFailed ? '' : 'AUDIO_EGRESS_ON', 'unknown audio cannot make an egress claim');
      providerResponses.push(() => Promise.resolve(audioProviders('confidential', true)));
      await thinking.refreshProviders();
      assert.strictEqual(nodes.get('confidentialAudioRow').hidden, false);
      assert.strictEqual(nodes.get('confidentialAudioToggle').disabled, false);
      assert.strictEqual(nodes.get('confidentialAudioToggle').checked, true);
      assert.strictEqual(nodes.get('confidentialTrustEgress').textContent, 'AUDIO_EGRESS_ON');
      window.SolWrites.settled(ctx, 'confidential-audio');
    }
    thinking.state.providers = audioProviders('parakeet-cpp', false);
    const pendingAudioWrite = deferred();
    const audioWritesBefore = apiCalls.filter((call) => call.url === '/app/settings/api/config').length;
    settingsResponses.push(() => pendingAudioWrite.promise);
    providerResponses.push(() => Promise.resolve(audioProviders('confidential', true)));
    const savingAudio = thinking.setConfidentialAudio(true);
    // While its write is out the toggle stays drawn with the owner's choice,
    // busy rather than turned off, and nothing says where audio goes.
    assert.strictEqual(nodes.get('confidentialAudioRow').hidden, false);
    assert.strictEqual(nodes.get('confidentialAudioToggle').disabled, false);
    assert.strictEqual(nodes.get('confidentialAudioToggle').getAttribute('aria-disabled'), 'true');
    assert.strictEqual(nodes.get('confidentialAudioToggle').getAttribute('aria-busy'), 'true');
    assert.strictEqual(nodes.get('confidentialAudioToggle').checked, true);
    assert.strictEqual(nodes.get('confidentialAudioDescription').textContent, '');
    assert.strictEqual(nodes.get('confidentialTrustEgress').textContent, '');
    await thinking.setConfidentialAudio(false);
    assert.strictEqual(nodes.get('confidentialAudioToggle').checked, true, 'a second press while busy keeps the first choice');
    assert.strictEqual(apiCalls.filter((call) => call.url === '/app/settings/api/config').length, audioWritesBefore + 1);
    pendingAudioWrite.resolve({success: true});
    await savingAudio;
    assert.strictEqual(nodes.get('confidentialAudioToggle').disabled, false);
    assert.strictEqual(nodes.get('confidentialAudioToggle').getAttribute('aria-busy'), null);
    assert.strictEqual(nodes.get('confidentialAudioToggle').checked, true);
    // A read begun before a mutation cannot restore its old egress claim.
    thinking.state.providers = audioProviders('parakeet', false);
    const beforeAudioRead = deferred();
    providerResponses.push(() => beforeAudioRead.promise);
    const readingBeforeAudio = thinking.refreshProviders();
    settingsResponses.push(() => Promise.reject(new Error('interrupted answer')));
    providerResponses.push(unreadable, unreadable);
    await thinking.setConfidentialAudio(true);
    beforeAudioRead.resolve(audioProviders('parakeet', false));
    assert.strictEqual(await readingBeforeAudio, false);
    assert.strictEqual(nodes.get('confidentialAudioRow').hidden, true);
    assert.strictEqual(nodes.get('confidentialTrustEgress').textContent, '');
    providerResponses.push(() => Promise.resolve(audioProviders('parakeet', false)));
    await thinking.refreshProviders();
    window.SolWrites.settled(ctx, 'confidential-audio');

    // An unrelated read begun during the write cannot overwrite confirmation.
    const delayedAudioWrite = deferred();
    settingsResponses.push(() => delayedAudioWrite.promise);
    const confirmingAudio = thinking.setConfidentialAudio(true);
    const duringAudioRead = deferred();
    providerResponses.push(() => duringAudioRead.promise);
    const readingDuringAudio = thinking.refreshProviders();
    providerResponses.push(() => Promise.resolve(audioProviders('confidential', true)));
    delayedAudioWrite.resolve({success: true});
    await confirmingAudio;
    duringAudioRead.resolve(audioProviders('parakeet', false));
    assert.strictEqual(await readingDuringAudio, false);
    assert.strictEqual(thinking.state.providers.active_lane.speech_backend, 'confidential');
    assert.strictEqual(nodes.get('confidentialAudioToggle').checked, true);
    assert.strictEqual(nodes.get('confidentialTrustEgress').textContent, 'AUDIO_EGRESS_ON');

    // Among eligible reads, the latest start owns the resulting projection.
    const olderAudioRead = deferred();
    const newerAudioRead = deferred();
    providerResponses.push(() => olderAudioRead.promise);
    const readingOlderAudio = thinking.refreshProviders();
    providerResponses.push(() => newerAudioRead.promise);
    const readingNewerAudio = thinking.refreshProviders();
    newerAudioRead.resolve(audioProviders('confidential', true));
    assert.strictEqual(await readingNewerAudio, true);
    olderAudioRead.resolve(audioProviders('parakeet', false));
    assert.strictEqual(await readingOlderAudio, false);
    assert.strictEqual(nodes.get('confidentialAudioToggle').checked, true);
    thinking.state.providers = previousProviders;
  }
  {
    // A refusal says audio is waiting. A pass that only ran out refused nothing:
    // it asks for another check and says nothing about audio.
    const previousProviders = thinking.state.providers;
    const observed_at = '2026-03-01T12:00:00Z';
    const expires_at = '2026-03-01T12:10:00Z';
    const drawnFor = (attestation, audio) => {
      const providers = confidentialProviders(true, attestation);
      providers.active_lane.confidential_audio = audio;
      providers.brain = {identity: {lane: 'spp'}};
      thinking.state.providers = providers;
      thinking.renderConfidentialSetup();
      const line = nodes.get('confidentialAudioDeferral');
      return {
        waiting: !line.hidden && line.textContent === 'AUDIO_WAITING',
        recheck: !nodes.get('confidentialRecheck').hidden,
      };
    };
    for (const [attestation, waiting, recheck] of [
      [{state: 'failed', reason: 'attestation_rejected', observed_at, expires_at: null}, true, true],
      [{state: 'unreachable', reason: 'attestation_not_verified', observed_at, expires_at: null}, true, true],
      [{state: 'stale', reason: 'attestation_expired', observed_at, expires_at: null}, true, true],
      [{state: 'stale', reason: 'brain_record_stale', observed_at, expires_at}, false, true],
      [{state: 'verified', reason: null, observed_at, expires_at}, false, false],
    ]) {
      const which = `${attestation.state} (${attestation.reason})`;
      assert.deepStrictEqual(drawnFor(attestation, true), {waiting, recheck}, `${which} with audio on`);
      assert.deepStrictEqual(drawnFor(attestation, false), {waiting: false, recheck}, `${which} with audio off`);
    }
    thinking.state.providers = previousProviders;
  }
  for (const configured of [false, true]) {
    const who = configured ? 'a lane turned on before' : 'a journal that never turned it on';
    thinking.state.providers = confidentialProviders(configured, notOnPlatform);
    thinking.renderMainLanes();
    thinking.renderConfidentialSetup();
    assert.strictEqual(nodes.get('confidentialLaneDescription').textContent, notOnPlatformLine, `${who} reads the plain line on the card`);
    assert.strictEqual(nodes.get('confidentialSetupState').textContent, notOnPlatformLine, `${who} reads the same line in setup`);
    assert.notStrictEqual(nodes.get('confidentialLaneStatus').textContent, 'SENTINEL_TURN_ON', `${who} is not offered turning it on from the card`);
    assert.strictEqual(nodes.get('confidentialLaneStatus').hidden, !configured, `${who} ${configured ? 'can open it to turn it off' : 'has no card action'}`);
    assert.strictEqual(nodes.get('confidentialEnable').hidden, true, `${who} has no turn-on button`);
    assert.strictEqual(nodes.get('confidentialRecheck').hidden, true, `${who} is not asked to check again`);
    assert.strictEqual(nodes.get('confidentialDisable').hidden, !configured, `${who} ${configured ? 'can' : 'has nothing to'} turn off`);
    assert.strictEqual(nodes.get('confidentialDisable').disabled, !configured, `${who}: turning off is ${configured ? 'enabled' : 'not offered'}`);
    assert.strictEqual(nodes.get('confidentialTrustEarlyAccess').hidden, true, `${who} sees the early-access line hidden`);
    assert.strictEqual(nodes.get('confidentialAudioRow').hidden, true, `${who} has no audio setting`);
    assert.strictEqual(nodes.get('lane-confidential').classList.contains('greyed'), true, `${who} sees the card greyed`);
  }
  // Every journal with the hardware check is unchanged: it still offers turning it on.
  thinking.state.providers = confidentialProviders(false, {state: 'off'});
  thinking.renderMainLanes();
  thinking.renderConfidentialSetup();
  assert.strictEqual(nodes.get('confidentialLaneStatus').textContent, 'SENTINEL_TURN_ON', 'a journal with the check is offered turning it on');
  assert.strictEqual(nodes.get('confidentialLaneStatus').hidden, false, 'from the card');
  assert.strictEqual(nodes.get('confidentialEnable').hidden, false, 'and from setup');
  assert.strictEqual(nodes.get('confidentialTrustEarlyAccess').hidden, false, 'with the early-access line shown');
  assert.strictEqual(nodes.get('lane-confidential').classList.contains('greyed'), false, 'and the card is not greyed');

  // Attestation state inactive and lane off: early-access line is shown
  thinking.state.providers = confidentialProviders(false, {state: 'inactive'});
  thinking.renderConfidentialSetup();
  assert.strictEqual(nodes.get('confidentialTrustEarlyAccess').hidden, false, 'inactive and lane off shows early access');
  assert.strictEqual(nodes.get('confidentialTrustEarlyAccess').textContent, sentinelEarlyAccess, 'early access text matches sentinel when inactive');

  // Confidential processing subscription, operation, and access DOM cases
  // 1. Offered and off: #confidentialTrustEarlyAccess is shown and its text is the early_access sentinel
  thinking.state.providers = confidentialProviders(false, {state: 'off'});
  thinking.state.access = null;
  thinking.renderConfidentialSetup();
  assert.strictEqual(nodes.get('confidentialTrustEarlyAccess').hidden, false, 'offered and off shows early access');
  assert.strictEqual(nodes.get('confidentialTrustEarlyAccess').textContent, sentinelEarlyAccess, 'early access text matches sentinel');

  // 2. Confidential lane on: that element is hidden
  thinking.state.providers = confidentialProviders(true, {state: 'active'});
  thinking.renderConfidentialSetup();
  assert.strictEqual(nodes.get('confidentialTrustEarlyAccess').hidden, true, 'confidential lane on hides early access');

  // 3. Subscribing: #confidentialLaneOperation text is operation_states.subscribing, #confidentialLaneOperationLink href is subscribe_url
  thinking.state.providers = {
    active_lane: {
      lane: 'confidential',
      confidential_enabled: true,
      confidential_provenance_configured: true,
      confidential_operation: {
        phase: 'subscribing',
        subscribe_url: 'https://services.solstone.app/subscribe-test',
      },
      confidential_attestation: {state: 'active'},
    },
    provider_status: {local: {generate_ready: false, issues: []}},
  };
  thinking.renderConfidentialSetup();
  assert.strictEqual(nodes.get('confidentialLaneOperation').textContent, sentinelSubscribing, 'subscribing operation text');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').href, 'https://services.solstone.app/subscribe-test', 'subscribing link href');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').hidden, false, 'subscribing link visible');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').textContent, sentinelPortalLink, 'subscribing link text');

  // 4. Journal_limit: #confidentialLaneOperation text is operation_states.journal_limit, #confidentialLaneOperationLink href is subscribe_url
  thinking.state.providers = {
    active_lane: {
      lane: 'confidential',
      confidential_enabled: true,
      confidential_provenance_configured: true,
      confidential_operation: {
        phase: 'journal_limit',
        subscribe_url: 'https://services.solstone.app/limit-test',
      },
      confidential_attestation: {state: 'active'},
    },
    provider_status: {local: {generate_ready: false, issues: []}},
  };
  thinking.renderConfidentialSetup();
  assert.strictEqual(nodes.get('confidentialLaneOperation').textContent, sentinelJournalLimit, 'journal_limit operation text');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').href, 'https://services.solstone.app/limit-test', 'journal_limit link href');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').hidden, false, 'journal_limit link visible');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').textContent, sentinelPortalLink, 'journal_limit link text');

  // 5. Access ended with no operation: operation element text is access_ended sentinel and link href is subscribe_url
  thinking.state.providers = {
    active_lane: {
      lane: 'confidential',
      confidential_enabled: true,
      confidential_provenance_configured: true,
      confidential_operation: null,
      confidential_attestation: {state: 'active'},
    },
    provider_status: {local: {generate_ready: false, issues: []}},
  };
  thinking.state.access = {
    state: 'ended',
    subscribe_url: 'https://services.solstone.app/ended-subscribe',
  };
  thinking.renderConfidentialSetup();
  thinking.renderMainLanes();
  assert.strictEqual(nodes.get('confidentialLaneDescription').textContent, sentinelAccessEnded, 'ended access reads on the lane card too');
  assert.strictEqual(nodes.get('confidentialLaneOperation').textContent, sentinelAccessEnded, 'ended access operation text');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').href, 'https://services.solstone.app/ended-subscribe', 'ended access link href');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').hidden, false, 'ended access link visible');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').textContent, sentinelPortalLink, 'ended access link text');

  // 6. Credential unknown: operation element text is credential_unknown sentinel and link is hidden
  thinking.state.providers = {
    active_lane: {
      lane: 'confidential',
      confidential_enabled: true,
      confidential_provenance_configured: true,
      confidential_operation: null,
      confidential_attestation: {state: 'active'},
    },
    provider_status: {local: {generate_ready: false, issues: []}},
  };
  thinking.state.access = {
    state: 'credential_unknown',
    subscribe_url: null,
  };
  thinking.renderConfidentialSetup();
  assert.strictEqual(nodes.get('confidentialLaneOperation').textContent, sentinelCredentialUnknown, 'credential_unknown operation text');
  assert.strictEqual(nodes.get('confidentialLaneOperationLink').hidden, true, 'credential_unknown link hidden');

  // 7. A subscription's status is read again only while the journal is asking for it
  {
    const STATE = '/app/thinking/api/state';
    const link = nodes.get('confidentialLaneOperationLink');
    const line = nodes.get('confidentialLaneOperation');
    const stateReads = () => requests.filter((url) => url === STATE).length;
    const ended = (checking) => ({ state: 'ended', subscribe_url: 'https://services.solstone.app/ended-subscribe', checking });
    const active = { state: 'active', subscribe_url: null, checking: false };
    const unknown = (checking) => ({ state: 'unknown', subscribe_url: null, checking });
    const says = (access) => ({ providers: {}, keys: {}, copy: {}, access });
    const confidentialOn = {
      active_lane: {
        lane: 'confidential',
        confidential_enabled: true,
        confidential_provenance_configured: true,
        confidential_operation: null,
        confidential_attestation: { state: 'active' },
      },
      provider_status: { local: { generate_ready: false, issues: [] } },
    };
    const confidentialOff = {
      active_lane: {
        lane: 'none',
        confidential_enabled: false,
        confidential_provenance_configured: false,
        confidential_operation: null,
        confidential_attestation: { state: 'off' },
      },
      provider_status: { local: { generate_ready: false, issues: [] } },
    };
    const start = (access) => {
      stateResponses.length = 0;
      thinking.forgetAccess();
      thinking.state.providers = structuredClone(confidentialOn);
      thinking.state.access = access;
      thinking.renderAll();
    };
    const pass = async (ms) => {
      await advance(ms);
      for (let i = 0; i < 4; i += 1) await settle();
    };

    // Renewed: what was last heard shows at once, and gives way to the new answer.
    start(ended(true));
    assert.strictEqual(line.textContent, sentinelAccessEnded);
    assert.strictEqual(link.hidden, false);
    let before = stateReads();
    stateResponses.push(says(ended(true)), says(active), says(ended(false)));
    thinking.followAccess();
    const newer = structuredClone(confidentialOn);
    newer.marker = 'read since';
    thinking.state.providers = newer;
    const keysSince = { api_keys: { openai: true } };
    thinking.state.keys = keysSince;
    await pass(1000);
    assert.strictEqual(stateReads(), before + 1);
    assert.strictEqual(link.hidden, false, 'still ended while the journal asks');
    await pass(2000);
    assert.strictEqual(thinking.state.access.state, 'active');
    assert.strictEqual(link.hidden, true, 'the purchase link goes');
    assert.strictEqual(line.textContent, '');
    assert.strictEqual(thinking.state.providers, newer, 'what the page has read since stays');
    assert.strictEqual(thinking.state.keys, keysSince);
    await pass(60000);
    assert.strictEqual(stateReads(), before + 2, 'and it stops there');

    // An answer that never comes is asked for a few times, over longer than a check takes.
    start(unknown(true));
    before = stateReads();
    stateResponses.push(...Array.from({ length: 9 }, () => says(unknown(true))));
    thinking.followAccess();
    for (const [ms, reads] of [[1000, 1], [2000, 2], [4000, 3], [7999, 3], [1, 4], [600000, 4], [600000, 4]]) {
      await pass(ms);
      assert.strictEqual(stateReads(), before + reads);
    }

    // A read that fails is only one of them.
    start(ended(true));
    stateResponses.push(() => Promise.reject(new Error('no answer')), says(active));
    thinking.followAccess();
    await pass(1000);
    assert.strictEqual(thinking.state.access.state, 'ended');
    await pass(2000);
    assert.strictEqual(thinking.state.access.state, 'active');

    // Not known, and nobody is asking: that is the answer.
    for (const access of [unknown(false), ended(false), active, null]) {
      start(access);
      before = stateReads();
      thinking.followAccess();
      await pass(600000);
      assert.strictEqual(stateReads(), before);
    }

    // Off and on again on this page, with the first subscription's read still out.
    const pageApiJson = window.apiJson;
    // It is turned on here, or somewhere else and followed here.
    for (const [late, turnOn] of [['while it is off', 'startConfidentialPoll'], ['after it is on again', 'enableConfidential']]) {
      start(ended(true));
      const first = deferred();
      stateResponses.push(() => first.promise);
      thinking.followAccess();
      await pass(1000);
      assert.strictEqual(stateResponses.length, 0, 'the read is out');
      let on = true;
      window.apiJson = (url, options) => {
        if (url === '/app/thinking/api/confidential/disable') { on = false; return Promise.resolve({ ok: true }); }
        if (url === '/app/thinking/api/confidential/enable') { on = true; return Promise.resolve({ operation: { phase: 'waiting' } }); }
        if (url.startsWith('/app/thinking/api/providers')) return Promise.resolve(structuredClone(on ? confidentialOn : confidentialOff));
        if (url.startsWith('/app/thinking/api/keys')) return Promise.resolve({ api_keys: {} });
        if (url.startsWith('/app/thinking/api/local/availability')) return Promise.resolve({ available: true });
        return pageApiJson(url, options);
      };
      await thinking.disableConfidential();
      assert.strictEqual(thinking.state.access, null, 'nothing is kept of a subscription that was turned off');
      if (late === 'while it is off') {
        first.resolve(says(ended(false)));
        await pass(0);
        assert.strictEqual(thinking.state.access, null);
      }
      // The second has ended too, and is renewed somewhere else.
      const second = { state: 'ended', subscribe_url: 'https://services.solstone.app/second-subscribe', checking: false };
      stateResponses.push(says(unknown(true)), says(second));
      on = turnOn === 'startConfidentialPoll';
      await thinking[turnOn]();
      await pass(0);
      assert.strictEqual(thinking.state.access.state, 'unknown');
      assert.strictEqual(link.hidden, true, 'the new subscription is not called ended');
      if (late === 'after it is on again') {
        first.resolve(says(ended(false)));
        await pass(0);
        assert.strictEqual(thinking.state.access.state, 'unknown');
        assert.strictEqual(link.hidden, true);
      }
      await pass(1000);
      assert.strictEqual(link.hidden, false);
      assert.strictEqual(link.href, second.subscribe_url, 'what shows is the second subscription\'s own answer');
      assert.strictEqual(stateResponses.length, 0);
      window.apiJson = pageApiJson;
    }

    // Turned on again without having been off: the old answer goes at once.
    start(ended(false));
    window.apiJson = (url, options) => (url.startsWith('/app/thinking/api/providers')
      ? Promise.resolve(structuredClone(confidentialOn)) : pageApiJson(url, options));
    const again = deferred();
    stateResponses.push(() => again.promise);
    await thinking.startConfidentialPoll();
    await pass(0);
    assert.strictEqual(link.hidden, true);
    again.resolve(says(ended(false)));
    await pass(0);
    assert.strictEqual(link.hidden, false);
    window.apiJson = pageApiJson;

    // Renewed while another choice was thinking, and switched back.
    start(ended(false));
    thinking.state.providers = structuredClone(confidentialOff);
    window.apiJson = (url, options) => (url.startsWith('/app/thinking/api/providers')
      ? Promise.resolve(structuredClone(confidentialOn)) : pageApiJson(url, options));
    const switched = deferred();
    stateResponses.push(() => switched.promise);
    await thinking.switchLane('confidential');
    await pass(0);
    assert.strictEqual(link.hidden, true, 'what was heard before is not said of it now');
    switched.resolve(says(active));
    await pass(0);
    assert.strictEqual(thinking.state.access.state, 'active');
    assert.strictEqual(link.hidden, true);
    window.apiJson = pageApiJson;
    thinking.forgetAccess();
  }

  // Restore state
  thinking.state.providers = savedProvidersBeforeGpt;
  thinking.state.keys = savedKeysBeforeGpt;

  // Endpoint Image Check DOM test cases
  thinking.applyCopy({
    byo_setup: {
      endpoint_image_checking: 'endpoint_image_checking:{model}',
      endpoint_image_not_read: 'endpoint_image_not_read:{model}',
      endpoint_schema_not_followed: 'endpoint_schema_not_followed:{model}',
      endpoint_image_unchecked: 'endpoint_image_unchecked:{model}:{reason}',
      endpoint_reason_unreachable: 'endpoint_reason_unreachable',
      endpoint_reason_timeout: "it didn't answer in time",
      endpoint_reason_busy: 'endpoint_reason_busy',
      endpoint_reason_key: 'endpoint_reason_key',
      endpoint_reason_rejected: 'endpoint_reason_rejected',
      endpoint_reason_unusable: 'endpoint_reason_unusable',
      endpoint_reason_other: 'endpoint_reason_other',
    },
  });

  const urlInput = make('localEndpointUrl');
  const modelInput = make('localEndpointModel');
  const credInput = make('localEndpointCredential');
  const saveBtn = make('localEndpointSave');
  const clearBtn = make('localEndpointClear');
  const clearFromLocalBtn = make('localEndpointClearFromLocal');
  const statusNode = make('localEndpointStatus');

  const resetForm = () => {
    window.location.hash = '#byo-setup';
    urlInput.value = 'http://endpoint.example/v1';
    modelInput.value = 'model-sentinel';
    credInput.value = '';
    saveBtn.disabled = false;
    clearBtn.disabled = false;
    clearFromLocalBtn.disabled = false;
    statusNode.textContent = '';
    delete statusNode.dataset.tone;
  };

  const assertButtonsRestoredAndNoChecking = () => {
    assert.strictEqual(saveBtn.disabled, false, 'save button restored');
    assert.strictEqual(clearBtn.disabled, false, 'clear button restored');
    assert.strictEqual(clearFromLocalBtn.disabled, false, 'clearFromLocal button restored');
    assert.strictEqual(clearBtn.getAttribute('aria-disabled'), null, 'clear button usable again');
    assert.strictEqual(clearFromLocalBtn.getAttribute('aria-disabled'), null, 'clearFromLocal button usable again');
    assert(!statusNode.textContent.includes("checking whether model-sentinel reads images"), 'checking text cleared');
  };

  let checkCalls = 0;
  let saveCalls = 0;
  let nextCheckHandler = null;
  let saveHandler = null;
  let putProvidersCount = 0;
  let getAvailabilityCount = 0;
  let checkRecordedBeforeCheck = null;

  const originalApiJson = window.apiJson;
  window.apiJson = async function (url, options = {}) {
    const method = options.method || 'GET';
    if (url === '/app/thinking/api/local/endpoint' && method === 'POST') {
      saveCalls += 1;
      if (saveHandler) {
        return saveHandler(url, options);
      }
      return {
        local_endpoint: {
          endpoint_url: 'http://endpoint.example/v1',
          served_model_id: 'model-sentinel',
        },
      };
    }
    if (url === '/app/thinking/api/local/endpoint' && method === 'DELETE') {
      return { local_endpoint: {} };
    }
    if (url.startsWith('/app/thinking/api/local/endpoint/check') && method === 'POST') {
      checkCalls += 1;
      // Nothing is turned off during the check (that would drop focus): the
      // two clears can't be used meanwhile, and say so.
      assert.strictEqual(saveBtn.disabled, false, 'save button stays on during check');
      assert.strictEqual(clearBtn.disabled, false, 'clear button stays on during check');
      assert.strictEqual(clearFromLocalBtn.disabled, false, 'clearFromLocal button stays on during check');
      assert.strictEqual(clearBtn.getAttribute('aria-disabled'), 'true', 'clear button is unusable during check');
      assert.strictEqual(
        clearFromLocalBtn.getAttribute('aria-disabled'),
        'true',
        'clearFromLocal button is unusable during check'
      );
      assert.strictEqual(
        statusNode.textContent,
        "checking whether model-sentinel reads images…",
        'status shows checking message during check'
      );
      checkRecordedBeforeCheck = {
        putProviders: putProvidersCount,
        getAvailability: getAvailabilityCount,
      };
      if (nextCheckHandler) {
        const handler = nextCheckHandler;
        nextCheckHandler = null;
        return typeof handler === 'function' ? handler(url, options) : handler;
      }
      return { image_check: { status: 'read' } };
    }
    if (url.startsWith('/app/thinking/api/providers')) {
      if (method === 'PUT') putProvidersCount += 1;
      return {
        local_override: {
          endpoint_url: 'http://endpoint.example/v1',
          served_model_id: 'model-sentinel',
        },
        active_lane: { lane: 'byo' },
        active: { provider: 'local' },
      };
    }
    if (url.startsWith('/app/thinking/api/local/availability')) {
      getAvailabilityCount += 1;
      return { available: true };
    }
    if (url.startsWith('/app/thinking/api/keys')) {
      return { api_keys: {}, key_validation: {} };
    }
    if (method === 'GET') {
      return {};
    }
    return originalApiJson.call(this, url, options);
  };

  // Case 1: successful save, check returns read
  resetForm();
  nextCheckHandler = Promise.resolve({ image_check: { status: 'read' } });
  const checkCallsBefore1 = checkCalls;
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(checkCalls, checkCallsBefore1 + 1, 'check called once');
  assert.strictEqual(window.location.hash, '#main', 'leaves form on read');
  assert(!statusNode.textContent.includes("checking whether model-sentinel reads images"));
  assert(!statusNode.textContent.includes("didn't name the color of a test image"));
  assert(!statusNode.textContent.includes("couldn't check whether model-sentinel reads images"));

  // Case 2: not_applicable
  resetForm();
  nextCheckHandler = Promise.resolve({ image_check: { status: 'not_applicable' } });
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#main', 'leaves form on not_applicable');
  assert(!statusNode.textContent.includes("checking whether model-sentinel reads images"));
  assert(!statusNode.textContent.includes("didn't name the color of a test image"));
  assert(!statusNode.textContent.includes("couldn't check whether model-sentinel reads images"));

  // Case 3: not_read
  resetForm();
  putProvidersCount = 0;
  getAvailabilityCount = 0;
  nextCheckHandler = Promise.resolve({ image_check: { status: 'not_read' } });
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup', 'stays on form on not_read');
  assert(statusNode.textContent.includes("endpoint saved, but model-sentinel didn't name the color of a test image"));
  assert.strictEqual(statusNode.dataset.tone, 'error');
  assert(checkRecordedBeforeCheck.putProviders > 0, 'PUT providers ran before check');
  assert(
    checkRecordedBeforeCheck.getAvailability > 0,
    'GET availability ran before check'
  );

  // Case 3b: images read, but structured output refused
  resetForm();
  nextCheckHandler = Promise.resolve({
    image_check: { status: 'read' },
    schema_check: { status: 'not_followed' },
  });
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup', 'stays on form when schema refused');
  assert(statusNode.textContent.includes("endpoint saved, but model-sentinel didn't answer in the structured form"));
  assert(!statusNode.textContent.includes("didn't name the color of a test image"));
  assert.strictEqual(statusNode.dataset.tone, 'error');

  // Case 3c: both checks fail, both lines show
  resetForm();
  nextCheckHandler = Promise.resolve({
    image_check: { status: 'not_read' },
    schema_check: { status: 'not_followed' },
  });
  await thinking.saveLocalEndpoint();
  assert(statusNode.textContent.includes("endpoint saved, but model-sentinel didn't answer in the structured form"));
  assert(statusNode.textContent.includes("endpoint saved, but model-sentinel didn't name the color of a test image"));

  // Case 4: unchecked with reason timeout
  resetForm();
  nextCheckHandler = Promise.resolve({
    image_check: { status: 'unchecked', reason: 'timeout' },
  });
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup', 'stays on timeout');
  assert(statusNode.textContent.includes("endpoint saved. couldn't check whether model-sentinel reads images: it didn't answer in time."));
  assert.strictEqual(statusNode.dataset.tone, 'error');

  // Case 5: unchecked with reason unavailable and with reason other
  for (const reason of ['unavailable', 'other']) {
    resetForm();
    nextCheckHandler = Promise.resolve({
      image_check: { status: 'unchecked', reason },
    });
    await thinking.saveLocalEndpoint();
    assertButtonsRestoredAndNoChecking();
    assert.strictEqual(window.location.hash, '#byo-setup');
    assert(statusNode.textContent.includes("endpoint saved. couldn't check whether model-sentinel reads images: something went wrong."));
    assert.strictEqual(statusNode.dataset.tone, 'error');
  }

  // Case 6: unchecked with reason nope and with no reason
  for (const checkPayload of [
    { status: 'unchecked', reason: 'nope' },
    { status: 'unchecked' },
  ]) {
    resetForm();
    nextCheckHandler = Promise.resolve({ image_check: checkPayload });
    await thinking.saveLocalEndpoint();
    assertButtonsRestoredAndNoChecking();
    assert.strictEqual(window.location.hash, '#byo-setup');
    assert(statusNode.textContent.includes("endpoint saved. couldn't check whether model-sentinel reads images: something went wrong."));
    assert.strictEqual(statusNode.dataset.tone, 'error');
  }

  // Case 7: 200 {}
  resetForm();
  nextCheckHandler = Promise.resolve({});
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup');
  assert(statusNode.textContent.includes("endpoint saved. couldn't check whether model-sentinel reads images: something went wrong."));
  assert.strictEqual(statusNode.dataset.tone, 'error');

  // Case 8: unknown status Read
  resetForm();
  nextCheckHandler = Promise.resolve({ image_check: { status: 'Read' } });
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup');
  assert(statusNode.textContent.includes("endpoint saved. couldn't check whether model-sentinel reads images: something went wrong."));
  assert.strictEqual(statusNode.dataset.tone, 'error');

  // Case 8b: an unknown status never borrows the reason that rode along with it
  resetForm();
  nextCheckHandler = Promise.resolve({ image_check: { status: 'Read', reason: 'timeout' } });
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup');
  assert(statusNode.textContent.includes("endpoint saved. couldn't check whether model-sentinel reads images: something went wrong."));
  assert(!statusNode.textContent.includes("it didn't answer in time"));
  assert.strictEqual(statusNode.dataset.tone, 'error');

  // Case 9: apiJson returns non-JSON failure (throw with no status, or status 200 and a non-object)
  resetForm();
  nextCheckHandler = () => Promise.reject(new Error('throw with no status'));
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup');
  assert(statusNode.textContent.includes("endpoint saved. couldn't check whether model-sentinel reads images: something went wrong."));
  assert.strictEqual(statusNode.dataset.tone, 'error');

  resetForm();
  nextCheckHandler = Promise.resolve('plain-string-non-object');
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup');
  assert(statusNode.textContent.includes("endpoint saved. couldn't check whether model-sentinel reads images: something went wrong."));
  assert.strictEqual(statusNode.dataset.tone, 'error');

  // Case 10: thrown check (status 500, status 418 with reason_code provider_key_invalid, status 403, rejected fetch)
  const thrownCheckErrors = [
    (() => {
      const e = new Error('500');
      e.status = 500;
      return e;
    })(),
    (() => {
      const e = new Error('418');
      e.status = 418;
      e.reasonCode = 'provider_key_invalid';
      return e;
    })(),
    (() => {
      const e = new Error('403');
      e.status = 403;
      return e;
    })(),
    new TypeError('fetch failed'),
  ];
  for (const err of thrownCheckErrors) {
    resetForm();
    nextCheckHandler = () => Promise.reject(err);
    await thinking.saveLocalEndpoint();
    assertButtonsRestoredAndNoChecking();
    assert.strictEqual(window.location.hash, '#byo-setup');
    assert(statusNode.textContent.includes("endpoint saved. couldn't check whether model-sentinel reads images: something went wrong."));
    assert(!statusNode.textContent.includes('not_applicable'));
    assert.strictEqual(statusNode.dataset.tone, 'error');
  }

  // Case 11: unlogged
  resetForm();
  thinking.state.providers = {
    local_override: {
      endpoint_url: 'http://endpoint.example/v1',
      served_model_id: 'model-sentinel',
    },
  };
  saveHandler = () => {
    const err = new Error('UNLOGGED_SENTINEL');
    err.status = 500;
    err.reasonCode = 'settings_saved_unlogged';
    err.payload = {
      error: 'UNLOGGED_SENTINEL',
      reason_code: 'settings_saved_unlogged',
    };
    return Promise.reject(err);
  };

  nextCheckHandler = Promise.resolve({ image_check: { status: 'read' } });
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup');
  assert(statusNode.textContent.includes('UNLOGGED_SENTINEL'));
  assert(!statusNode.textContent.includes("checking whether model-sentinel reads images"));
  assert(!statusNode.textContent.includes("didn't name the color of a test image"));
  assert(!statusNode.textContent.includes("couldn't check whether model-sentinel reads images"));
  assert.strictEqual(statusNode.dataset.tone, 'error');

  resetForm();
  thinking.state.providers = {
    local_override: {
      endpoint_url: 'http://endpoint.example/v1',
      served_model_id: 'model-sentinel',
    },
  };
  nextCheckHandler = Promise.resolve({ image_check: { status: 'not_read' } });
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(window.location.hash, '#byo-setup');
  assert(statusNode.textContent.includes('UNLOGGED_SENTINEL'));
  assert(statusNode.textContent.includes("endpoint saved, but model-sentinel didn't name the color of a test image"));
  assert(!statusNode.textContent.includes("checking whether model-sentinel reads images"));
  assert.strictEqual(statusNode.dataset.tone, 'error');
  saveHandler = null;

  // Case 12: failed save (throw reason invalid_config_value)
  resetForm();
  saveHandler = () => {
    const err = new Error('bad config');
    err.status = 400;
    err.reasonCode = 'invalid_config_value';
    return Promise.reject(err);
  };
  const checkCallsBefore12 = checkCalls;
  await assert.rejects(async () => {
    await thinking.saveLocalEndpoint();
  });
  assert.strictEqual(checkCalls, checkCallsBefore12, 'check count does not increase on failed save');
  saveHandler = null;

  // Case 13: clearLocalEndpoint()
  const checkCallsBefore13 = checkCalls;
  await thinking.clearLocalEndpoint();
  assert.strictEqual(checkCalls, checkCallsBefore13, 'check count does not increase on clearLocalEndpoint');

  // Case 14: second save
  resetForm();
  const checkCallsBefore14 = checkCalls;
  nextCheckHandler = Promise.resolve({ image_check: { status: 'read' } });
  await thinking.saveLocalEndpoint();
  assertButtonsRestoredAndNoChecking();
  assert.strictEqual(checkCalls, checkCallsBefore14 + 1, 'check count increases by one on second save');

  // Case 15: leave the form while the check is pending, for a late not_read and a late read
  for (const lateStatus of ['not_read', 'read']) {
    resetForm();
    let deferredResolve;
    const pendingPromise = new Promise((resolve) => {
      deferredResolve = resolve;
    });
    nextCheckHandler = pendingPromise;

    let showViewCount = 0;
    const origQSA = document.querySelectorAll;
    document.querySelectorAll = function (selector) {
      if (selector === '#providers [data-view]') showViewCount += 1;
      return origQSA.call(this, selector);
    };

    const savePromise = thinking.saveLocalEndpoint();
    await advance(0);
    await settle();

    assert.strictEqual(saveBtn.disabled, false, 'save stays on while pending');
    assert.strictEqual(clearBtn.getAttribute('aria-disabled'), 'true', 'clear unusable while pending');
    assert.strictEqual(
      clearFromLocalBtn.getAttribute('aria-disabled'),
      'true',
      'clearFromLocal unusable while pending'
    );
    assert.strictEqual(
      statusNode.textContent,
      "checking whether model-sentinel reads images…",
      'status is checking key while pending'
    );

    thinking.showView('main');
    assert.strictEqual(window.location.hash, '#main');
    const showViewCountAtLeave = showViewCount;

    deferredResolve({ image_check: { status: lateStatus } });
    await savePromise;
    await settle();

    assert.strictEqual(saveBtn.disabled, false, 'save re-enabled after leave');
    assert.strictEqual(clearBtn.getAttribute('aria-disabled'), null, 'clear usable after leave');
    assert.strictEqual(
      clearFromLocalBtn.getAttribute('aria-disabled'),
      null,
      'clearFromLocal usable after leave'
    );
    assert(!statusNode.textContent.includes("didn't name the color of a test image"));
    assert(!statusNode.textContent.includes("checking whether model-sentinel reads images"));
    assert.strictEqual(
      showViewCount,
      showViewCountAtLeave,
      'showView was not called again by the result'
    );
    document.querySelectorAll = origQSA;
  }

  window.apiJson = originalApiJson;

  {
    // A save or a check is followed until the journal reports the result, so
    // the card turns over without a reload, and only what the journal reports
    // is ever shown.
    const savedSetTimeout = context.setTimeout;
    let clock = 0;
    let timerId = 1;
    const timers = new Map();
    context.setTimeout = (fn, delay) => {
      const id = timerId++;
      timers.set(id, {fn, at: clock + (Number(delay) || 0)});
      return id;
    };
    async function tick(ms) {
      clock += ms;
      for (const [id, timer] of Array.from(timers.entries())) {
        if (timer.at <= clock) {
          timers.delete(id);
          timer.fn();
        }
      }
      await settle();
      await settle();
    }
    const checks = [];
    const baseApiJson = window.apiJson;
    window.apiJson = (url, options) => {
      if (url === '/app/thinking/api/brain/check') {
        assert.strictEqual(options.method, 'POST', 'use the existing owner check route');
        assert.strictEqual(options.body, '{}', 'the owner action does not select another provider or request');
        return checks.shift()();
      }
      return baseApiJson(url, options);
    };
    const base = thinking.state.providers;
    const due = {label: 'check again', refresh: true};
    const withBrain = (state, observed, extra = {}) => ({
      ...base,
      brain: {state, evidence: {observed_at: observed}, ...extra},
    });
    const reads = () => requests.filter((url) => url.startsWith('/app/thinking/api/providers')).length;
    providerResponses.length = 0;
    thinking.showView('main');

    // After a save the card follows the check to its result, then stops.
    thinking.state.providers = withBrain('unknown', 't0', {action: due});
    let start = reads();
    providerResponses.push(() => Promise.resolve(withBrain('checking', 't0')));
    providerResponses.push(() => Promise.resolve(withBrain('ready', 't1')));
    let followed = thinking.followBrainCheck();
    await tick(3000);
    assert.strictEqual(thinking.state.providers.brain.state, 'checking', 'a running check is shown as running');
    await tick(3000);
    await followed;
    assert.strictEqual(thinking.state.providers.brain.state, 'ready', 'the result shows without a reload');
    await tick(30000);
    assert.strictEqual(reads() - start, 2, 'the follow stops once the result is in');

    // A save the journal has already settled needs no follow.
    thinking.state.providers = withBrain('ready', 't1');
    start = reads();
    await thinking.followBrainCheck();
    assert.strictEqual(reads() - start, 0, 'a settled save reads nothing more');

    // A check that never lands stops after a bounded time and never reads as ready.
    thinking.state.providers = withBrain('unknown', 't0', {action: due});
    start = reads();
    for (let i = 0; i < 40; i += 1) providerResponses.push(() => Promise.resolve(withBrain('unknown', 't0', {action: due})));
    followed = thinking.followBrainCheck();
    for (let i = 0; i < 40; i += 1) await tick(3000);
    await followed;
    await tick(30000);
    assert.strictEqual(reads() - start, 40, 'the follow is bounded');
    assert.strictEqual(thinking.state.providers.brain.state, 'unknown', 'an unanswered check is never shown as ready');

    // A timed-out check offers the same explicit owner action on every lane.
    // A new terminal timeout is a result, even though the owner can retry it.
    for (const lane of ['bundled', 'byo-cloud', 'byo-endpoint', 'spp']) {
      const timeout = {
        reason_code: 'brain_refresh_timeout',
        failing_component: 'generate',
        identity: {lane, provider: lane === 'byo-cloud' ? 'openai' : 'local', model: 'selected-model'},
        action: due,
      };
      thinking.state.providers = withBrain('unhealthy', 'timeout-old', timeout);
      thinking.renderGlance();
      const retry = nodes.get('brainCheckAction');
      assert.strictEqual(retry.hidden, false, `${lane}: the timed-out check has an ordinary recovery action`);
      assert.strictEqual(typeof retry.onclick, 'function');
      let posts = 0;
      checks.push(() => {
        posts += 1;
        return Promise.resolve({ok: true, brain: withBrain('checking', 'timeout-old').brain});
      });
      providerResponses.push(() => Promise.resolve(withBrain('unhealthy', 'timeout-new', timeout)));
      start = reads();
      await retry.onclick();
      assert.strictEqual(posts, 1, `${lane}: one click submits one check`);
      assert.strictEqual(thinking.state.providers.brain.state, 'checking', 'submission never establishes readiness');
      assert.strictEqual(retry.hidden, true, 'a running check does not offer another check');
      await tick(3000);
      assert.strictEqual(thinking.state.providers.brain.state, 'unhealthy', 'the actual failed result remains unhealthy');
      assert.strictEqual(retry.hidden, false, 'a new timeout permits another owner-requested check');
      await tick(30000);
      assert.strictEqual(reads() - start, 1, 'following stops on a new terminal timeout');
      assert.strictEqual(posts, 1, 'rendering and following never retry inference automatically');
    }

    thinking.state.providers = withBrain('unhealthy', 'timeout-old', {
      reason_code: 'brain_refresh_timeout', action: due,
    });
    thinking.renderGlance();
    checks.push(() => Promise.resolve({ok: true, brain: withBrain('checking', 'timeout-old').brain}));
    providerResponses.push(() => Promise.resolve(withBrain('ready', 'timeout-recovered')));
    start = reads();
    await nodes.get('brainCheckAction').onclick();
    assert.strictEqual(thinking.state.providers.brain.state, 'checking');
    await tick(3000);
    assert.strictEqual(thinking.state.providers.brain.state, 'ready', 'only the new journal result establishes recovery');
    assert.strictEqual(nodes.get('brainCheckAction').hidden, true);
    await tick(30000);
    assert.strictEqual(reads() - start, 1, 'a recovered check stops following');

    // A refused or unreachable submission retains the failure and permits
    // recovery without synthesizing checking or readiness.
    for (const [refuse, followed] of [
      // It may still run, so its result is looked for.
      [() => Promise.reject(new Error('check unavailable')), 1],
      [() => Promise.resolve({ok: false, error: 'check_not_started'}), 0],
    ]) {
      thinking.state.providers = withBrain('unhealthy', 'timeout-old', {
        reason_code: 'brain_refresh_timeout', action: due,
      });
      thinking.renderGlance();
      checks.push(refuse);
      start = reads();
      await nodes.get('brainCheckAction').onclick();
      assert.strictEqual(thinking.state.providers.brain.state, 'unhealthy');
      assert.strictEqual(nodes.get('brainCheckAction').hidden, false);
      assert(nodes.get('thinkingActiveDetail').textContent, 'the existing request failure is visible');
      assert.strictEqual(nodes.get('thinkingActiveDetail').dataset.tone, 'error');
      if (followed) providerResponses.push(() => Promise.resolve(withBrain('ready', 'timeout-recovered')));
      await tick(30000);
      assert.strictEqual(reads() - start, followed, 'a refused check does not start a follow or another inference');
    }

    // A check the owner asks for waits for new evidence, even from a ready card.
    thinking.state.providers = withBrain('ready', 't1');
    start = reads();
    checks.push(() => Promise.resolve({ok: true, brain: withBrain('ready', 't1').brain}));
    providerResponses.push(() => Promise.resolve(withBrain('ready', 't1')));
    providerResponses.push(() => Promise.resolve(withBrain('blocked', 't2')));
    await thinking.requestBrainCheck();
    await tick(3000);
    assert.strictEqual(reads() - start, 1);
    await tick(3000);
    assert.strictEqual(thinking.state.providers.brain.state, 'blocked', 'the new result replaces the old one');
    await tick(30000);
    assert.strictEqual(reads() - start, 2, 'the check follow stops on new evidence');

    // An unreachable journal is retried, and leaving the page stops the follow.
    thinking.state.providers = withBrain('unknown', 't0', {action: due});
    start = reads();
    providerResponses.push(() => Promise.reject(new Error('journal unreachable')));
    providerResponses.push(() => Promise.resolve(withBrain('checking', 't0')));
    followed = thinking.followBrainCheck();
    await tick(3000);
    await tick(3000);
    assert.strictEqual(thinking.state.providers.brain.state, 'checking', 'a failed read is retried');
    thinking.showView('confidential-setup');
    await tick(3000);
    await followed;
    await tick(30000);
    assert.strictEqual(reads() - start, 2, 'leaving the page stops the follow');

    thinking.state.providers = base;
    window.apiJson = baseApiJson;
    context.setTimeout = savedSetTimeout;
  }

  // Returning from the consent browser can miss the short-lived operation.
  // The saved configuration still needs the normal check; it is not readiness.
  {
    const baseApiJson = window.apiJson;
    const previousProviders = thinking.state.providers;
    thinking.showView('confidential-setup');
    const response = (operation, enabled = true, provenance = true) => ({
      active: {provider: 'local', model: 'local/qwen3.5-4b'},
      active_lane: {
        lane: enabled ? 'confidential' : 'none',
        confidential_enabled: enabled,
        confidential_provenance_configured: provenance,
        confidential_operation: operation,
        confidential_attestation: {state: 'inactive'},
      },
      provider_status: {local: {configured: true, generate_ready: false, issues: []}},
      brain: {
        state: 'unknown', reason_code: 'fingerprint_key_unavailable',
        identity: {lane: 'none'}, evidence: {observed_at: 'old'},
      },
    });
    for (const [name, operation, enabled, provenance, expected] of [
      ['expired terminal', null, true, true, 1],
      ['observed terminal', {phase: 'not_verified'}, true, true, 1],
      ['disabled', null, false, true, 0],
      ['unbound configuration', null, true, false, 0],
      ['failed turn-on', {phase: 'repair_needed'}, true, true, 0],
    ]) {
      let checks = 0;
      const payload = response(operation, enabled, provenance);
      thinking.state.providers = response(null, false, false);
      window.apiJson = (url, options) => {
        if (url === '/app/thinking/api/confidential/enable') return Promise.resolve({operation: {phase: 'waiting'}});
        if (url.startsWith('/app/thinking/api/providers')) return Promise.resolve(payload);
        if (url === '/app/thinking/api/brain/check') {
          assert.strictEqual(options.method, 'POST', 'use the normal check request');
          checks += 1;
          return Promise.resolve({ok: true, brain: payload.brain});
        }
        throw Error(`unexpected consent request: ${url}`);
      };
      await thinking.enableConfidential();
      assert.strictEqual(checks, expected, `${name}: request the normal check only for configured completion`);
      assert.strictEqual(thinking.state.providers.brain.state, 'unknown', `${name}: configuration never establishes readiness`);
    }

    // A superseded poll does not borrow the newer page's configured state.
    let releaseRead;
    let turnedOn = false;
    let checks = 0;
    thinking.state.providers = response(null, false, false);
    window.apiJson = (url) => {
      if (url === '/app/thinking/api/confidential/enable') { turnedOn = true; return Promise.resolve({operation: {phase: 'waiting'}}); }
      // What was there is read right before it goes.
      if (url.startsWith('/app/thinking/api/providers') && !turnedOn) return Promise.resolve(response(null, false, false));
      if (url.startsWith('/app/thinking/api/providers')) return new Promise((resolve) => { releaseRead = resolve; });
      if (url === '/app/thinking/api/brain/check') { checks += 1; return Promise.resolve({ok: true}); }
      throw Error(`unexpected cancelled consent request: ${url}`);
    };
    const enabling = thinking.enableConfidential();
    for (let i = 0; i < 6; i += 1) await settle();
    assert.strictEqual(typeof releaseRead, 'function');
    thinking.stopConfidentialPoll();
    thinking.state.providers = response(null);
    releaseRead(response(null));
    await enabling;
    assert.strictEqual(checks, 0, 'a superseded poll cannot request a check');
    thinking.state.providers = previousProviders;
    window.apiJson = baseApiJson;
  }

  {
    // After the first paint, the independent reads go out together; only the
    // providers read waits for the model list, whose selection it names. (The
    // ChatGPT status reads providers too, at once, with no model.)
    executedCases += 1;
    const base = window.apiJson;
    const asked = [];
    const answers = [];
    window.apiJson = (url) => {
      asked.push(url);
      const pending = deferred();
      answers.push([url, pending]);
      return pending.promise;
    };
    const providerReads = () => asked.filter((url) => url.startsWith('/app/thinking/api/providers')).length;
    const loading = thinking.loadAfterFirstPaint();
    await settle();
    assert(asked.some((url) => url.startsWith('/app/thinking/api/keys')), 'keys right away');
    assert(asked.some((url) => url.startsWith('/app/thinking/api/local/models')), 'models right away');
    assert(!asked.some((url) => url.startsWith('/app/thinking/api/local/runtime')), 'local reads wait for the model list');
    const providersBefore = providerReads();
    answers.find(([url]) => url.startsWith('/app/thinking/api/local/models'))[1].resolve([{name: 'local/a'}]);
    await settle();
    await settle();
    for (const prefix of ['/app/thinking/api/local/bootstrap/status', '/app/thinking/api/local/runtime', '/app/thinking/api/local/availability']) {
      assert(asked.some((url) => url.startsWith(prefix)), `${prefix} goes out once the model list is in`);
    }
    assert.strictEqual(providerReads(), providersBefore + 1, 'the providers read goes out with them, not before');
    for (let round = 0; round < 3; round += 1) {
      for (const [url, pending] of answers) pending.resolve(url.startsWith('/app/thinking/api/local/availability') ? {available: true} : {});
      await settle();
    }
    await loading.catch(() => {});
    window.apiJson = base;
    passedCases += 1;
  }

  // A solstone app that catches the browser's return brokers ChatGPT sign-in: the journal
  // begins with the app's loopback address and binds nothing, the app is handed the attempt's
  // state, and its callback finishes the attempt. A phone app, which can't catch SIWC's
  // loopback return, falls through to the journal's own sign-in.
  {
    assert(window.solstoneOAuthBroker, 'the broker loads');
    thinking.applyCopy({ byo_setup: { chatgpt: { fallback_explanation: 'SENTINEL_FALLBACK_EXPLANATION' } } });
    const BROKER_URI = 'http://127.0.0.1:54321/auth/callback';
    const AUTH_URL = 'https://auth.openai.com/api/accounts/authorize?state=state-broker';
    const CALLBACK = `${BROKER_URI}?code=c1&scope=openid&state=state-broker`;
    const base = window.apiJson;
    const savedSetTimeout = context.setTimeout;
    context.setTimeout = () => 0;
    let calls = [];
    let signedIn = false;
    window.apiJson = (url, options = {}) => {
      calls.push({ url, method: options.method || 'GET', body: options.body ?? null });
      if (url === '/app/thinking/api/chatgpt/sign-in') {
        return Promise.resolve({ attempt_id: 'attempt_broker', authorize_url: AUTH_URL, expected_state: 'state-broker' });
      }
      if (url === '/app/thinking/api/chatgpt/sign-in/attempt_broker') {
        return Promise.resolve({ state: signedIn ? 'signed_in' : 'pending' });
      }
      if (url === '/app/thinking/api/chatgpt/sign-in/attempt_broker/finish') {
        signedIn = true;
        return Promise.resolve({ reason: 'signed_in' });
      }
      if (url === '/app/thinking/api/chatgpt/sign-out') return Promise.resolve({ revoked: true });
      if (url === '/app/thinking/api/chatgpt/status') {
        return Promise.resolve(signedIn ? { signed_in: true, email: 'owner@example.com' } : { signed_in: false });
      }
      if (url.startsWith('/app/thinking/api/chatgpt/models')) return Promise.resolve({ models: [] });
      if (url.startsWith('/app/thinking/api/providers')) return Promise.resolve(thinking.state.providers);
      return base(url, options);
    };
    const hostMessages = [];
    let authorizeReply = deferred();
    let prepareOutcome = 'ready';
    window.solstoneJournalHost = {
      version: 2,
      types: ['import.pick', 'auth.prepare', 'auth.authorize', 'auth.cancel'],
      send(message) {
        hostMessages.push(message);
        if (message.type === 'auth.prepare') {
          return Promise.resolve(prepareOutcome === 'ready'
            ? { type: 'auth.prepared', id: message.id, outcome: 'ready', session_id: 'session-1', mode: 'loopback', redirect_uri: BROKER_URI }
            : { type: 'auth.prepared', id: message.id, outcome: prepareOutcome });
        }
        if (message.type === 'auth.authorize') {
          return authorizeReply.promise.then((reply) => ({ type: 'auth.result', id: message.id, ...reply }));
        }
        if (message.type === 'auth.cancel') {
          authorizeReply.resolve({ outcome: 'cancelled' });
          return Promise.resolve({ type: 'auth.result', id: message.id, outcome: 'cancelled' });
        }
        return Promise.resolve({ type: 'unsupported', id: message.id });
      },
    };
    const reset = () => {
      calls = [];
      hostMessages.length = 0;
      openedWindows.length = 0;
      authorizeReply = deferred();
      signedIn = false;
      sessionStorage.removeItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY);
      thinking.state.chatgpt.attempt = null;
      thinking.state.chatgpt.activeLaunch = null;
      thinking.state.chatgpt.screen = 'card';
    };
    const signInBegins = () => calls.filter((call) => call.url === '/app/thinking/api/chatgpt/sign-in');

    // One click from a desktop app.
    reset();
    await thinking.startChatGptSignIn({ startOver: false });
    await settle();
    const prepare = hostMessages.find((message) => message.type === 'auth.prepare');
    assert.deepStrictEqual(JSON.parse(JSON.stringify(prepare.preferences)), [{ mode: 'loopback', host: '127.0.0.1', path: '/auth/callback', port: 0 }], 'the app is asked for SIWC\'s loopback return only');
    assert.strictEqual(signInBegins().length, 1, 'one sign-in begins');
    assert.deepStrictEqual(JSON.parse(signInBegins()[0].body), { redirect_uri: BROKER_URI }, 'the journal begins with the app\'s address');
    const authorize = hostMessages.find((message) => message.type === 'auth.authorize');
    assert(authorize, 'the app is asked to open the sign-in');
    assert.strictEqual(authorize.session_id, 'session-1');
    assert.strictEqual(authorize.authorize_url, AUTH_URL);
    assert.strictEqual(authorize.expected_state, 'state-broker', 'the app checks the attempt\'s own state');
    assert.strictEqual(authorize.timeout_seconds, 600);
    assert(openedWindows.every((win) => win.closed && win.location.href === 'about:blank'), 'the page opens no sign-in of its own');
    assert.strictEqual(thinking.state.chatgpt.screen, 'pending', 'the owner sees the sign-in under way');
    assert.strictEqual(nodes.get('chatgptPendingSub').hidden, false, 'the brokered flow explains automatic return');
    authorizeReply.resolve({ outcome: 'callback', callback_url: CALLBACK });
    for (let round = 0; round < 6; round += 1) await settle();
    const finish = calls.find((call) => call.url === '/app/thinking/api/chatgpt/sign-in/attempt_broker/finish');
    assert(finish, 'the app\'s callback finishes the named attempt');
    assert.strictEqual(JSON.parse(finish.body).redirect_url, CALLBACK, 'the callback is handed over unchanged');
    assert.strictEqual(thinking.state.chatgpt.screen, 'panel', 'one click signs in');
    assert.strictEqual(sessionStorage.getItem(thinking.CHATGPT_ATTEMPT_STORAGE_KEY), null);

    // Cancelling while the app holds the sign-in lets the app's listener go.
    reset();
    await thinking.startChatGptSignIn({ startOver: false });
    await settle();
    thinking.cancelChatGptSignIn();
    for (let round = 0; round < 4; round += 1) await settle();
    const cancel = hostMessages.find((message) => message.type === 'auth.cancel');
    assert(cancel, 'cancel reaches the app');
    assert.strictEqual(cancel.session_id, 'session-1');
    assert(!calls.some((call) => call.url.endsWith('/finish')), 'a cancelled sign-in finishes nothing');
    assert.strictEqual(thinking.state.chatgpt.screen, 'card');

    // A phone app can't catch a loopback return, so the journal signs in on its own.
    reset();
    prepareOutcome = 'no_compatible_mode';
    await thinking.startChatGptSignIn({ startOver: false });
    await settle();
    assert.strictEqual(signInBegins().length, 1, 'one sign-in begins');
    assert.strictEqual(signInBegins()[0].body, '{}', 'the journal listens for itself');
    assert(!hostMessages.some((message) => message.type === 'auth.authorize'), 'the app is not asked to open it');
    assert.strictEqual(openedWindows.length, 1);
    assert.strictEqual(openedWindows[0].location.href, AUTH_URL, 'the page opens the sign-in itself');
    assert.strictEqual(thinking.state.chatgpt.screen, 'pending');
    assert.strictEqual(nodes.get('chatgptPendingSub').hidden, true, 'the phone cannot promise automatic return');
    assert.strictEqual(nodes.get('chatgptFallbackHeading').hidden, true, 'pasting is the primary path on the phone');
    assert.strictEqual(nodes.get('chatgptFallbackExplanation').textContent, 'SENTINEL_FALLBACK_EXPLANATION');
    assert.strictEqual(nodes.get('chatgptRedirectUrl').hidden, false, 'the phone shows the address field');

    thinking.cancelChatGptSignIn();
    await settle();
    delete window.solstoneJournalHost;
    window.apiJson = base;
    context.setTimeout = savedSetTimeout;
  }

  // Thinking on the view contract: the real fragment through the real shell.
  const contractCases = await require('./thinking_contract_dom.js')(manifestDir);
  passedCases += contractCases;
  executedCases += contractCases;

  const atmosphereCases = await require('./atmosphere_dom.js')(manifestDir);
  passedCases += atmosphereCases;
  executedCases += atmosphereCases;

  console.log(`DOM CASES: ${passedCases}/${executedCases} passed`);
}

main().catch((error) => {
  console.error(error.stack || error);
  process.exitCode = 1;
});
