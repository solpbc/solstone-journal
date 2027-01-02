// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

import { t, locale, formatLocale } from './i18n.js';
import { renderMarkCard, markIconImages, sameMark, validMark, displayableMark } from './mark.js';

const COPY = {
  panes: {
    home: t('panes.home'),
    journal: t('panes.journal'),
    run: t('panes.run'),
    devices: t('panes.devices'),
    backup: t('panes.backup'),
    startup: t('panes.startup'),
    updates: t('panes.updates'),
  },
  adminTerminal: t('admin.terminal'),
  quit: t('quit'),
  quitting: t('quitting'),
  homeTitle: t('home.title'),
  homeLine: t('home.line'),
  openJournal: t('open.journal'),
  pageUnopened: t('page.unopened'),
  openPageAgain: t('open.page.again'),
  start: t('start'),
  stop: t('stop'),
  restart: t('restart'),
  runStateLink: t('run.state.link'),
  confirmedLine: t('confirmed.line'),
  display: {
    starting: t('display.starting'),
    running: t('display.running'),
    stopping: t('display.stopping'),
    stopped: t('display.stopped'),
    'not-running': t('display.not.running'),
    'other-account': t('display.other.account'),
  },
  otherAccountTitle: t('other.account.title'),
  otherAccountBody: t('other.account.body'),
  health: t('health'),
  unknown: t('unknown'),
  statusFailed: t('status.failed'),
  unexpectedError: t('error.journal.unexpected'),
  folderPickerFailed: t('error.folder.picker.failed'),
  location: t('location'),
  showInExplorer: t('show.in.explorer'),
  locationCopy: {
    startNewJournal: t('location.start.new.journal'),
    startNewJournalHelp: t('location.start.new.journal.help'),
    continuationLock: t('error.setup.continuation'),
    continuationUnreadable: t('error.setup.continuation.unreadable'),
    shellOpenFailed: t('error.shell.open.failed'),
    handoffChoice: t('location.handoff.choice'),
    dismissHandoff: t('location.handoff.dismiss'),
    startNewJournalConfirmTitle: t('location.start.new.journal.confirm.title'),
    startNewJournalConfirm: path => t('location.start.new.journal.confirm', { path }),
    otherJournals: t('location.other.journals'),
    switchToJournal: t('location.switch.to.journal'),
    switchConfirmTitle: path => t('location.switch.confirm.title', { path }),
    switchConfirm: path => t('location.switch.confirm', { path }),
    leaveSetupConfirm: t('location.leave.setup.confirm'),
    switchButton: t('location.switch.button'),
    goBackToJournal: path => t('setup.go.back.to.journal', { path }),
    restoreFromBackup: t('setup.restore.from.backup'),
  },
  copyAbout: t('copy.about'),
  copiedAbout: t('copied.about'),
  copyAboutFailed: t('copy.about.failed'),
  diskUsed: t('disk.used'),
  browserTitle: t('browser.title'),
  browserLine: t('browser.line'),
  openBrowser: t('open.browser'),
  browserFailed: t('browser.failed'),
  modelsMissing: t('models.missing'),
  modelsDownloading: t('models.downloading'),
  devicesTitle: t('devices.title'),
  yourDevices: t('your.devices'),
  devicesLoading: t('devices.loading'),
  devicesEmptyTitle: t('devices.empty.title'),
  devicesEmptyBody: t('devices.empty.body'),
  devicesNotRunningTitle: t('devices.not.running.title'),
  devicesNotRunningBody: t('devices.not.running.body'),
  devicesLoadFailed: t('devices.load.failed'),
  addDevice: t('add.device'),
  unnamedDevice: t('unnamed.device'),
  peerJournals: t('peer.journals'),
  remove: t('remove'),
  removeTitle: name => t('remove.title', { name }),
  removeBody: name => t('remove.body', { name }),
  removeFailed: t('remove.failed'),
  cancel: t('cancel'),
  close: t('close'),
  pairThisPc: t('pair.this.pc'),
  pairingOpening: t('pairing.opening'),
  pairingInstructions: t('pairing.instructions'),
  pairingThisPc: t('pairing.this.pc'),
  pairingThisPcCopy: t('pairing.this.pc.copy'),
  pairingCode: t('pairing.code'),
  copyLink: t('copy.link'),
  copied: t('copied'),
  countdown: seconds => t('countdown', { time: `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}` }),
  linkExpiredTitle: t('link.expired.title'),
  linkExpiredBody: t('link.expired.body'),
  openFreshLink: t('open.fresh.link'),
  pairingFailedTitle: t('pairing.failed.title'),
  pairedHeading: label => t('paired.heading', { label }),
  pairedHeadingUnnamed: t('paired.heading.unnamed'),
  pairedNote: t('paired.note'),
  pairedNoteAnywhere: t('paired.note.anywhere'),
  pairedNoteThisPc: t('paired.note.this.pc'),
  pairedDone: t('paired.done'),
  pairedUnpair: t('paired.unpair'),
  pairedRemoved: t('paired.removed'),
  pairedRemoveFailed: t('paired.remove.failed'),
  pairingClosed: t('pairing.closed'),
  relaySetup: t('relay.setup'),
  // whether the journal is open to devices on the network (the journal's own words)
  network: {
    closed: t('network.closed'),
    open: t('network.open'),
    notReachable: t('network.not.reachable'),
    openCta: t('network.open.cta'),
    closeCta: t('network.close.cta'),
    closeConfirm: t('network.close.confirm'),
    failed: t('network.failed'),
    loadFailed: t('network.load.failed'),
  },
  tryAgain: t('try.again'),
  backupTitle: t('backup.title'),
  backupLine: t('backup.line'),
  openBackup: t('open.backup'),
  startupTitle: t('startup.title'),
  startAtSignIn: t('start.at.sign.in'),
  // first run
  locationTitle: t('location.title'),
  chooseLocation: t('choose.location'),
  continueButton: t('continue.button'),
  continueInSolstone: t('continue.in.solstone'),
  downloadSolstone: t('download.solstone'),
  journalFound: t('journal.found'),
  setupTitle: t('setup.title'),
  setupSubtitle: t('setup.subtitle'),
  setupStopped: t('setup.stopped'),
  whatHappened: t('what.happened'),
  steps: {
    doctor: t('steps.doctor'),
    journal: t('steps.journal'),
    install_models: t('steps.install.models'),
    service: t('steps.service'),
    brain: t('steps.brain'),
  },
  adoptLandingLine: t('adopt.landing.line'),
  setup: {
    band: t('setup.band'),
    fitsTitle: t('setup.fits.title'),
    journalTerm: t('setup.journal.term'),
    journalText: t('setup.journal.text'),
    appTerm: t('setup.app.term'),
    appText: t('setup.app.text'),
    thinkingTerm: t('setup.thinking.term'),
    thinkingText: t('setup.thinking.text'),
    signIn: t('setup.sign.in'),
    start: t('setup.start'),
    folderTitle: t('setup.folder.title'),
    folderText: t('setup.folder.text'),
    folderLabel: t('setup.folder.label'),
    thinkingTitle: t('setup.thinking.title'),
    thinkingLead: t('setup.thinking.lead'),
    onThisPc: t('setup.on.this.pc'),
    localDesc: t('setup.local.desc'),
    nameLabel: t('setup.name.label'),
    namePlaceholder: t('setup.name.placeholder'),
    nameHelp: t('setup.name.help'),
    step: n => t('setup.step', { n: String(n) }),
  },
  // updates (the Mac app's update words)
  updates: {
    header: version => t('updates.header', { version }),
    checkNow: t('updates.check.now'),
    checkAgain: t('updates.check.again'),
    checking: t('updates.checking'),
    checkingWithDownloaded: downloaded => t('updates.checking.with.downloaded', { downloaded }),
    neverChecked: t('updates.never.checked'),
    justNow: t('updates.just.now'),
    upToDate: t('updates.up.to.date'),
    lastChecked: relative => t('updates.last.checked', { relative }),
    availableTitle: target => t('updates.available.title', { target }),
    availableSubtitle: t('updates.available.subtitle'),
    deferral: {
      metered: t('updates.deferral.metered'),
      roaming: t('updates.deferral.roaming'),
      restricted: t('updates.deferral.restricted'),
      unknown: t('updates.deferral.unknown'),
    },
    download: t('updates.download'),
    downloadingTitle: target => t('updates.downloading.title', { target }),
    downloadingRetainsDownloaded: downloaded => t('updates.downloading.retains.downloaded', { downloaded }),
    readyTitle: downloaded => t('updates.ready.title', { downloaded }),
    install: t('updates.install'),
    installingTitle: downloaded => t('updates.installing.title', { downloaded }),
    installingSubtitle: t('updates.installing.subtitle'),
    failureCheckTitle: t('updates.failure.check.title'),
    failureCheckBody: t('updates.failure.check.body'),
    retryCheck: t('updates.retry.check'),
    failureDownloadTitle: t('updates.failure.download.title'),
    failureDownloadBody: t('updates.failure.download.body'),
    retryDownload: t('updates.retry.download'),
    failureStopTitle: t('updates.failure.stop.title'),
    failureStopBody: t('updates.failure.stop.body'),
    failureInstallTitle: t('updates.failure.install.title'),
    failureInstallBody: t('updates.failure.install.body'),
    failureInstallMissing: t('updates.failure.install.missing'),
    unavailableTitle: t('updates.unavailable.title'),
    unavailableSubtitle: t('updates.unavailable.subtitle'),
    automatic: t('updates.automatic'),
    autoCheck: t('updates.auto.check'),
    autoDownload: t('updates.auto.download'),
    howOften: t('updates.how.often'),
    day: t('updates.day'),
    week: t('updates.week'),
    month: t('updates.month'),
    privacy: t('updates.privacy'),
    actionFailed: t('updates.action.failed'),
  },
};

// --- the channel to the app ----------------------------------------------

const waiting = new Map();
let nextId = 1;

function call(cmd, args = {}) {
  return new Promise((resolve, reject) => {
    const id = nextId++;
    waiting.set(id, { resolve, reject, cmd });
    window.chrome.webview.postMessage(JSON.stringify({ id, cmd, args }));
  });
}

const listeners = { setup: [], update: [], shown: [], flow: [], status: [], 'sign-in-launch': [] };

listeners.status.push(({ status }) => {
  if (!status) return;
  applyStatus(status);
  if (!$('firstrun').hidden && state.flow) renderFlow(state.flow);
  else render();
});

listeners['sign-in-launch'].push(data => {
  state.message = data.error || data.message || t('signin.failed');
  render();
});

// Any message can rebuild the page, and one that lands between pressing a button
// and letting go takes the button away with the press. They wait for the release,
// in order, and never longer than a moment.
const held = [];
let pressTimer = null;
function letGo() {
  pressTimer = null;
  if (!held.length) return;
  try {
    window.journalApp.take(held.shift());
  } finally {
    letGo();
  }
}
window.addEventListener('pointerdown', () => {
  clearTimeout(pressTimer);
  pressTimer = setTimeout(letGo, 1000);
}, true);
for (const end of ['pointerup', 'pointercancel', 'blur']) {
  // The click comes straight after the release, so the page is rebuilt after that.
  // Blur counts only when the window loses focus: a press moves focus between
  // controls too, and not capturing leaves those out.
  window.addEventListener(end, () => {
    if (pressTimer === null) return;
    clearTimeout(pressTimer);
    pressTimer = setTimeout(letGo, 0);
  });
}

window.journalApp = {
  receive(message) {
    if (pressTimer === null) this.take(message);
    else held.push(message);
  },
  take(message) {
    if (message.type === 'reply') {
      const entry = waiting.get(message.id);
      if (!entry) return;
      waiting.delete(message.id);
      if (entry.cmd === 'flow' && state.init?.setup_sequence_enabled === true) {
        if (message.ok) {
          applyFlowUpdate(message, message.value);
        } else {
          const text = typeof message.error === 'string' ? message.error : String(message.error ?? '');
          if (state.flow) renderFlow({ ...state.flow, busy: false, error: text });
          else $('loading').replaceChildren(el('p', { class: 'error', role: 'alert' }, document.createTextNode(text)));
        }
      }
      if (message.ok) {
        // Dismissal also needs the folder guards from this exact reply.
        entry.resolve(entry.cmd === 'dismissHandoff' ? message : message.value);
      } else {
        // A journal refusal keeps its status and reason code.
        const error = new Error(message.error);
        error.status = message.status ?? null;
        error.code = message.code ?? null;
        entry.reject(error);
      }
      return;
    }
    for (const listener of listeners[message.type] || []) listener(message);
  },
};

// --- state ---------------------------------------------------------------

function journalPinRecovery(journalPath) {
  const confirm = state.pinResetTarget === journalPath;
  const result = state.pinResetResult;
  return el('div', {},
    confirm ? el('div', { class: 'notice' },
      el('h2', {}, t('lock.title')),
      el('p', {}, t('lock.body')),
      el('div', { class: 'actions' },
        el('button', { type: 'button', on: { click: () => {
          state.pinResetTarget = null;
          render();
        } } }, t('cancel')),
        el('button', { type: 'button', on: { click: async () => {
          state.pinResetTarget = null;
          state.pinResetBusy = true;
          render();
          let text;
          try {
            await call('resetDashboardPin', { expectedRoot: journalPath });
            text = t('lock.off');
          } catch {
            text = t('lock.failed');
          }
          state.pinResetResult = { path: journalPath, text };
          state.pinResetBusy = false;
          render();
        } } }, t('lock.clear'))))
      : el('button', { type: 'button', disabled: state.pinResetBusy, on: { click: () => {
        state.pinResetResult = null;
        state.pinResetTarget = journalPath;
        render();
      } } }, t('lock.action')),
    result?.path === journalPath ? el('p', { role: 'status' }, result.text) : null);
}

const state = {
  pinResetTarget: null,
  pinResetBusy: false,
  pinResetResult: null,
  init: null,
  status: null,
  statusError: null,
  pending: null,
  mark: null,
  diskBytes: null,
  devices: null,
  devicesError: null,
  network: null,
  networkBusy: false,
  networkError: null,
  confirmClose: false,
  removing: null,
  update: null,
  pane: 'home',
  message: null,
  flow: null,
  modelsMissing: false,
  downloadingModels: false,
  folders: null,
  folderBusy: false,
  folderError: null,
  dismissHandoffError: null,
  confirmNewJournal: false,
  switchConfirmPath: null,
  setupReturnConfirm: false,
  switchingJournal: false,
  journalEpoch: 0,
  folderStatusEpoch: 0,
};

function clearJournalCaches() {
  state.journalEpoch += 1;
  statusRead = null;
  signInChange = null;
  state.dismissHandoffError = null;
  clearTimeout(setupHomeCheck?.timer);
  setupHomeCheck = null;
  state.mark = null;
  state.markUnavailable = false;
  state.diskBytes = null;
  state.devices = null;
  state.devicesError = null;
  state.network = null;
  state.networkError = null;
  state.networkLoadFailed = false;
  state.updateActionError = null;
  state.confirmClose = false;
  state.removing = null;
  state.confirmNewJournal = false;
  state.switchConfirmPath = null;
  state.setupReturnConfirm = false;
  state.pinResetTarget = null;
  state.pinResetResult = null;
}

function resetForJournalTransition() {
  state.status = null;
  state.statusError = null;
  setupRunningArmed = false;
  homeLanded = false;
  state.folderError = null;
  clearJournalCaches();
  applyIcon(null);
}

function applyStatus(nextStatus) {
  if (nextStatus?.status_error) {
    statusRead = null;
    state.statusError = new Error(nextStatus.status_error);
    return;
  }
  const prevJournal = state.status?.service?.journal ?? null;
  const nextJournal = nextStatus?.service?.journal ?? null;
  const wasContinuationLocked = continuationLocked();
  statusRead = null;
  state.statusError = null;
  state.status = nextStatus;
  if (nextStatus?.folders !== undefined) state.folders = nextStatus.folders;
  clearStaleContinuationError(wasContinuationLocked);
  if (prevJournal && nextJournal && prevJournal.toLowerCase() !== nextJournal.toLowerCase()) {
    clearJournalCaches();
  }
}

function canChangeJournal(flow = state.flow) {
  if (state.folderBusy || state.pending || state.pinResetBusy) return false;
  if (setupHomeCheck?.busy || flow?.busy || flow?.setup_running || flow?.continuation_pending) return false;
  if (state.folders && state.folders.can_change_journal === false) return false;
  return true;
}

function continuationLocked(flow = state.flow) {
  return !canChangeJournal(flow)
    && (flow?.continuation_pending === true
      || state.folders?.can_change_journal_reason === 'continuation');
}

function continuationUnreadable() {
  return !canChangeJournal()
    && state.folders?.can_change_journal_reason === 'continuation_unreadable';
}

function dismissibleHandoffID() {
  const id = state.flow?.dismiss_handoff_id;
  return typeof id === 'string' && id && state.status?.service?.journal && continuationLocked()
    && state.folders?.can_change_journal_reason === 'continuation' ? id : null;
}

function handoffBusy() {
  return Boolean(state.folderBusy || state.pending || state.pinResetBusy || state.flow?.busy || state.flow?.setup_running);
}

async function dismissHandoff(id, root) {
  if (!root || root !== state.status?.service?.journal) return;
  if (id !== dismissibleHandoffID() || handoffBusy() || state.dismissHandoffError?.claimed) return;
  const epoch = state.journalEpoch;
  const hadFocus = document.activeElement?.id === 'dismiss-handoff';
  state.folderBusy = true;
  state.dismissHandoffError = null;
  state.folderError = null;
  state.confirmNewJournal = false;
  state.switchConfirmPath = null;
  render();
  try {
    const reply = await call('dismissHandoff', { handoff_id: id, journal_root: root });
    if (epoch === state.journalEpoch && state.flow?.dismiss_handoff_id === id) {
      state.folderStatusEpoch += 1;
      statusRead = null;
      applyFlowUpdate(reply, reply.value);
    }
  } catch (error) {
    if (epoch === state.journalEpoch && dismissibleHandoffID() === id) {
      state.dismissHandoffError = {
        message: error.message || t('error.handoff.dismiss'),
        claimed: error.code === 'handoff_claimed',
      };
    }
  } finally {
    state.folderBusy = false;
    if (state.pane === 'journal' && !$('main').hidden) {
      render();
      if (hadFocus && epoch === state.journalEpoch && document.activeElement === document.body) {
        const target = canChangeJournal()
          ? $('start-new-journal') ?? $('pane').querySelector('[data-switch-journal]')
          : $('dismiss-handoff');
        target?.focus();
      }
    }
  }
}

// `error.setup.continuation` and `error.setup.continuation.unreadable` take zero Fluent
// arguments, so JS and Rust render identical strings for exact equality.
function clearStaleContinuationError(wasLocked, flow = state.flow) {
  if (wasLocked && !continuationLocked(flow) && state.folderError === COPY.locationCopy.continuationLock) {
    state.folderError = null;
  }
  if (!continuationUnreadable(flow) && state.folderError === COPY.locationCopy.continuationUnreadable) {
    state.folderError = null;
  }
}

function syncCanChangeJournal(value, reason) {
  if (!state.folders || typeof value !== 'boolean') return false;
  const nextReason = value ? null : (typeof reason === 'string' ? reason : null);
  if (state.folders.can_change_journal === value
    && (state.folders.can_change_journal_reason ?? null) === nextReason) {
    return false;
  }
  state.folders = {
    ...state.folders,
    can_change_journal: value,
    can_change_journal_reason: nextReason,
  };
  return true;
}

function applyFlowUpdate(message, view) {
  const prevAllowed = canChangeJournal();
  const prevContinuation = continuationLocked();
  const prevHandoff = dismissibleHandoffID();
  const prevBusy = handoffBusy();
  // Reactivation during dismissal can repaint Home without the selected ID
  // while native is busy. Keep the disabled selection until its reply, but
  // always accept a replacement ID or an actual change to the folder guard.
  if (state.folderBusy && prevHandoff && view?.phase === 'home' && !view.dismiss_handoff_id
    && message.can_change_journal_reason === 'continuation') return;
  const changed = syncCanChangeJournal(message.can_change_journal, message.can_change_journal_reason);
  // Clear before `renderFlow` so `#firstrun` and `resting` renders never paint
  // a stale continuation refusal, without mutating `state.flow` early.
  clearStaleContinuationError(prevContinuation, view || state.flow);
  if (view?.dismiss_handoff_id !== state.flow?.dismiss_handoff_id) state.dismissHandoffError = null;
  renderFlow(view);
  if ((changed || prevAllowed !== canChangeJournal() || prevContinuation !== continuationLocked()
    || prevHandoff !== dismissibleHandoffID() || prevBusy !== handoffBusy())
    && !$('main').hidden && state.pane === 'journal') {
    render(false);
  }
}

function syncSetupReturnDisabled(root) {
  const disabled = !canChangeJournal();
  const returnBtn = root.querySelector('[data-setup-action="return-journal"]');
  if (returnBtn) returnBtn.disabled = disabled;
  const confirmBtn = root
    .querySelector('[data-confirm="return-journal"]')
    ?.querySelector('[data-confirm-action="switch"]');
  if (confirmBtn) confirmBtn.disabled = disabled;
}

function renderParagraphs(text) {
  return String(text || '')
    .split('\n\n')
    .map(part => part.trim())
    .filter(Boolean)
    .map(part => el('p', {}, document.createTextNode(part)));
}

async function startNewJournalAction() {
  if (!canChangeJournal()) return;
  state.folderBusy = true;
  state.folderError = null;
  state.confirmNewJournal = false;
  render();
  try {
    const reply = await call('startNewJournal');
    state.folderBusy = false;
    resetForJournalTransition();
    if (reply?.status) applyStatus(reply.status);
    if (reply?.folders !== undefined) state.folders = reply.folders;
    firstRun.location = reply?.flow?.journal_path || '';
    firstRun.holdsJournal = false;
    firstRun.adopted = false;
    firstRun.steps = [];
    firstRun.ownerName = '';
    firstRun.ownerNameTouched = false;
    firstRun.lastNameError = null;
    if (reply?.flow) renderFlow(reply.flow);
  } catch (error) {
    state.folderBusy = false;
    state.folderError = error?.message || COPY.unexpectedError;
    render();
  }
}

async function switchJournalAction(targetPath, fromSetup = false) {
  if (!canChangeJournal() || !targetPath) return;
  if (setupHomeCheck?.busy) return;
  state.folderBusy = true;
  state.folderError = null;
  state.switchConfirmPath = null;
  state.setupReturnConfirm = false;
  if (fromSetup && state.flow) renderFlow(state.flow);
  else render();
  try {
    const reply = await call('switchJournal', { path: targetPath });
    state.folderBusy = false;
    resetForJournalTransition();
    firstRun.location = '';
    firstRun.holdsJournal = false;
    firstRun.adopted = false;
    firstRun.steps = [];
    firstRun.ownerName = '';
    firstRun.ownerNameTouched = false;
    firstRun.lastNameError = null;
    if (reply?.status) applyStatus(reply.status);
    if (reply?.folders !== undefined) state.folders = reply.folders;
    state.message = reply?.error ?? null;
    state.switchingJournal = true;
    if (reply?.flow) renderFlow(reply.flow);
  } catch (error) {
    state.folderBusy = false;
    state.folderError = error?.message || COPY.unexpectedError;
    if (fromSetup && state.flow) renderFlow(state.flow);
    else render();
  }
}

function renderSetupReturnConfirm(ret) {
  if (!ret || !state.setupReturnConfirm) return null;
  return el('div', { class: 'confirm setup-return-confirm', role: 'alertdialog', 'data-confirm': 'return-journal' },
    el('h2', {}, document.createTextNode(ret.confirm_title || COPY.locationCopy.switchConfirmTitle(ret.path))),
    ...renderParagraphs(ret.confirm_body || COPY.locationCopy.leaveSetupConfirm),
    el('div', { class: 'actions' },
      el('button', {
        type: 'button',
        disabled: state.folderBusy,
        on: {
          click: () => {
            state.setupReturnConfirm = false;
            if (state.flow) renderFlow(state.flow);
          }
        }
      }, document.createTextNode(COPY.cancel)),
      el('button', {
        type: 'button',
        class: 'primary',
        disabled: !canChangeJournal(),
        'data-confirm-action': 'switch',
        on: { click: () => switchJournalAction(ret.path, true) }
      }, document.createTextNode(COPY.locationCopy.switchButton)))
  );
}

function renderSetupReturnButton(ret) {
  if (!ret) return null;
  return el('button', {
    type: 'button',
    class: 'link setup-return',
    'data-setup-action': 'return-journal',
    'data-focus-key': 'setup:return',
    disabled: !canChangeJournal(),
    on: {
      click: () => {
        state.folderError = null;
        state.setupReturnConfirm = !state.setupReturnConfirm;
        if (state.flow) renderFlow(state.flow);
      }
    }
  }, document.createTextNode(ret.label || COPY.locationCopy.goBackToJournal(ret.path)));
}

const $ = id => document.getElementById(id);

function el(tag, attrs = {}, ...children) {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(attrs)) {
    if (key === 'on') for (const [event, handler] of Object.entries(value)) node.addEventListener(event, handler);
    else if (key === 'class') node.className = value;
    else if (value === true) node.setAttribute(key, '');
    else if (value !== false && value != null) node.setAttribute(key, value);
  }
  for (const child of children.flat()) {
    if (child == null || child === false) continue;
    node.append(child instanceof Node ? child : document.createTextNode(String(child)));
  }
  return node;
}

// Append children, skipping the null and false a conditional leaves.
function put(parent, ...children) {
  parent.append(...children.flat().filter(child => child != null && child !== false));
}

// A failure in plain words, with what the journal or setup said one tap down.
function failure(verdict, detail) {
  return [
    el('p', { class: 'error', role: 'alert' }, verdict),
    detail && detail !== verdict
      ? el('details', { class: 'detail' }, el('summary', {}, COPY.whatHappened), el('p', { class: 'faint' }, detail))
      : null,
  ];
}

function port() {
  return state.status?.service?.port ?? null;
}

function display() {
  if (state.pending) return state.pending;
  if (state.status?.display === 'other-account') return 'other-account';
  if (state.statusError) return 'unknown';
  return state.status?.display ?? 'not-running';
}

function show(section) {
  for (const id of ['loading', 'firstrun', 'main']) $(id).hidden = id !== section;
  syncSetupGround();
}

// The sun arc behind the setup frame. It lives outside #firstrun, which is rebuilt on every
// refresh, and is torn down (its clock and listeners stopped) whenever the frame is not showing.
let setupSun = null;

function syncSetupGround() {
  const ground = $('setup-ground');
  const root = $('firstrun');
  if (!ground || !root) return;
  const framed = !root.hidden && root.getAttribute('data-phase') != null;
  if (framed && !setupSun && window.SunArc) {
    ground.hidden = false;
    setupSun = window.SunArc.mount(ground);
    if (!setupSun) ground.hidden = true;
  } else if (!framed && setupSun) {
    setupSun.teardown();
    setupSun = null;
    ground.hidden = true;
  }
}

// --- status --------------------------------------------------------------

// Share one read across timer ticks, activation and a manual retry.
// A newer action or a folder change supersedes even a late failure.
let signInChange = null;
let statusRead = null;

function refreshStatus(throwOnError = false, loadFacts = false) {
  if (!statusRead) {
    const check = { epoch: state.journalEpoch, folders: state.folderStatusEpoch, loadFacts };
    statusRead = check;
    check.promise = readStatus(check);
  }
  if (loadFacts) statusRead.loadFacts = true;
  return throwOnError ? statusRead.promise : statusRead.promise.catch(() => null);
}

async function readStatus(check) {
  const current = () => statusRead === check && check.epoch === state.journalEpoch
    && check.folders === state.folderStatusEpoch;
  try {
    const next = await call('status');
    if (!current()) return null;
    const loadFacts = check.loadFacts || (booted && state.statusError);
    applyStatus(next);
    if (loadFacts && display() === 'running') await loadJournalFacts();
    return next;
  } catch (error) {
    if (!current()) return null;
    state.statusError = error;
    throw error;
  } finally {
    if (statusRead === check) statusRead = null;
    if (check.epoch === state.journalEpoch && (state.flow?.creating_new_journal !== true || $('firstrun').hidden)) render();
  }
}

function statusFailure(error, retry, disabled = false) {
  return el('div', { class: 'notice', 'data-notice': 'status' },
    failure(t('status.retrying'), error.message),
    el('button', { type: 'button', class: 'primary', disabled, on: { click: retry } }, COPY.tryAgain)
  );
}

let syncRetryNeeded = false;
async function syncAppRunEntry(on) {
  try {
    await call('syncSignInLaunch', { on });
    syncRetryNeeded = false;
    state.message = null;
  } catch (error) {
    state.message = error.message;
    syncRetryNeeded = true;
  }
  render();
}

async function retrySyncSignIn() {
  try {
    const status = await refreshStatus(true);
    if (!status) return;
    const on = status?.service?.starts_at_sign_in;
    if (typeof on !== 'boolean') throw new Error(t('status.failed'));
    await call('syncSignInLaunch', { on });
    syncRetryNeeded = false;
    state.message = null;
  } catch (error) {
    if (error !== state.statusError) state.message = error.message;
    syncRetryNeeded = true;
  }
  render();
}

async function stopFailed(error) {
  state.pending = null;
  statusRead = null;
  state.statusError = new Error(COPY.statusFailed);
  state.stopNotice = el('div', { class: 'notice', 'data-notice': 'stop', tabindex: '-1' },
    failure(t('stop.failed'), error.message));
  $('overlay').hidden = true;
  $('main').hidden = false;
  $('pane').focus();
  openPane('run');
  state.stopNotice.focus();
  await refreshStatus();
}

async function quitJournal() {
  if (state.pending) return;
  state.pending = 'stopping';
  statusRead = null;
  $('overlay-text').textContent = COPY.quitting;
  $('announcer').textContent = COPY.quitting;
  $('overlay').hidden = false;
  $('main').hidden = true;
  try {
    await call('quit');
  } catch (error) {
    $('announcer').textContent = '';
    await stopFailed(error);
  }
}

async function serviceAction(action) {
  state.stopNotice = null;
  statusRead = null;
  state.pending = action === 'stop' ? 'stopping' : 'starting';
  state.message = null;
  render();
  try {
    applyStatus(await call(action));
  } catch (error) {
    if (action === 'stop') return stopFailed(error);
    state.message = error.message;
    state.pending = null;
    render();
    return;
  }
  state.pending = null;
  render();
  if (state.init?.setup_sequence_enabled === true && (action === 'start' || action === 'restart')) {
    call('flow', { intent: 'retry-state' }).catch(() => {});
    return;
  }
  if (display() !== 'running') return;
  if (state.init?.setup_sequence_enabled !== true && !await firstRunDone()) {
    waitForFirstRun();
    return;
  }
  await loadJournalFacts();
}

async function loadJournalFacts() {
  const epoch = state.journalEpoch;
  try {
    const identity = await call('convey', { method: 'GET', path: '/app/link/api/identity', port: port() });
    if (epoch !== state.journalEpoch) return;
    if (identity?.committed === true && displayableMark(identity.mark)) {
      state.mark = identity.mark;
      state.markUnavailable = false;
      await applyIcon(state.mark);
    } else if (identity?.committed === true) {
      holdMarkAfterFailedRead();
    } else {
      state.mark = null;
      state.markUnavailable = false;
    }
  } catch {
    if (epoch !== state.journalEpoch) return;
    holdMarkAfterFailedRead();
  }
  if (epoch !== state.journalEpoch) return;
  render();
}

// A read that failed says nothing new about the journal's identity: keep the
// locked mark already held, and with none say so instead of "not set up yet".
function holdMarkAfterFailedRead() {
  if (!displayableMark(state.mark)) state.mark = null;
  state.markUnavailable = state.mark === null;
}

let iconMark = null;
async function applyIcon(mark) {
  if (sameMark(mark, iconMark)) return;
  try {
    const images = await markIconImages(mark, [16, 20, 24, 32, 40, 48, 64, 256]);
    await call('setIcon', { mark, images });
    iconMark = mark;
  } catch { /* the app keeps its own icon */ }
}

// A cheap check that the journal answers, often; the full reading of the
// scheduled task, now and then and after anything changes.
let polling = false;
function startPolling() {
  if (polling) return;
  polling = true;
  let ticks = 0;
  let checking = false;
  let retrying = false;
  setInterval(async () => {
    if (state.pending || state.folderBusy) return;
    // These reads are independent. A slow scheduler must not hold up
    // setup, nor can a missing journal starve service-state refreshes.
    if (!retrying && state.flow?.retry_read && !state.flow.busy && !setupHomeCheck
        && display() !== 'other-account' && !(state.flow.resting && display() === 'stopped')) {
      retrying = true;
      call('flow', { intent: 'retry-state' })
        .catch(() => {}) // The next tick can retry a refused read.
        .finally(() => { retrying = false; });
    }
    if (checking || $('main').hidden || statusRead) return;
    checking = true;
    const epoch = state.journalEpoch;
    try {
      if (state.statusError || ++ticks % 10 === 0) {
        await refreshStatus();
        return;
      }
      const ping = await call('ping', { port: port() });
      if (epoch !== state.journalEpoch || state.pending || state.folderBusy) return;
      if (Boolean(ping.answering) !== Boolean(state.status?.answering)) {
        if (await refreshStatus() && display() === 'running') await loadJournalFacts();
      }
    } catch { /* the next tick tries again */ }
    finally { checking = false; }
  }, 3000);
}

function renderFirstRun(step) {
  const root = $('firstrun');
  root.replaceChildren();
  const card = el('div', { class: 'firstrun-card' });
  root.append(card);
  if (step === 'location') {
    const locationInput = el('input', { type: 'text', value: firstRun.location, 'aria-label': COPY.location });
    locationInput.addEventListener('change', async () => {
      firstRun.location = locationInput.value;
      firstRun.holdsJournal = await call('holdsJournal', { path: firstRun.location }).catch(() => false);
      renderFirstRun('location');
    });
    put(card,
      el('h1', {}, COPY.locationTitle),
      el('div', { class: 'field' },
        el('h2', {}, COPY.location),
        el('div', { class: 'row' }, locationInput,
          el('button', { type: 'button', on: { click: async () => {
            try {
              const picked = await call('pickFolder', { start: firstRun.location });
              if (picked) {
                firstRun.location = picked.path;
                firstRun.holdsJournal = picked.holds_journal;
                firstRun.error = null;
                renderFirstRun('location');
              }
            } catch (error) {
              firstRun.error = error?.message || COPY.folderPickerFailed;
              renderFirstRun('location');
            }
          } } }, COPY.chooseLocation)),
        firstRun.holdsJournal ? el('p', { class: 'faint' }, COPY.journalFound) : null),
      firstRun.error ? el('p', { class: 'error', role: 'alert' }, firstRun.error) : null,
      el('div', { class: 'actions' },
        el('button', { type: 'button', class: 'primary', on: { click: runSetup } }, COPY.continueButton)),
    );
    locationInput.focus();
  } else if (step === 'setup') {
    put(card,
      el('h1', {}, COPY.setupTitle),
      el('p', { class: 'muted' }, COPY.setupSubtitle),
      // Only the steps that do something on Windows have words; the rest
      // pass by unseen.
      el('div', {}, el('ul', { class: 'steps' }, firstRun.steps.filter(item => COPY.steps[item.step]).map(item =>
        el('li', { class: item.state }, COPY.steps[item.step])))),
      firstRun.error ? failure(COPY.setupStopped, firstRun.error) : null,
      firstRun.error ? el('div', { class: 'actions centered' },
        el('button', { type: 'button', on: { click: runSetup } }, COPY.tryAgain)) : null,
    );
  } else if (step === 'browser') {
    put(card,
      el('h1', {}, COPY.browserTitle),
      el('p', { class: 'muted' }, COPY.browserLine),
      firstRun.error ? el('p', { class: 'error', role: 'alert' }, firstRun.error) : null,
      el('div', { class: 'actions centered' },
        el('button', { type: 'button', on: { click: openFirstRunPage } }, COPY.openBrowser)),
    );
  }
  show('firstrun');
}

function beginFirstRun(journalPath) {
  firstRun.location = journalPath || state.init.default_location;
  firstRun.error = null;
  call('holdsJournal', { path: firstRun.location }).then(holds => {
    firstRun.holdsJournal = holds;
    renderFirstRun('location');
  });
  renderFirstRun('location');
}

async function runSetup() {
  if (!firstRun.location.trim()) return;
  firstRun.adopted = firstRun.holdsJournal;
  firstRun.steps = [];
  firstRun.error = null;
  renderFirstRun('setup');
  try {
    const result = await call('setup', { path: firstRun.location });
    state.status = result.status;
    setModelsMissing(result.models_missing != null);
  } catch (error) {
    firstRun.error = error.message;
    renderFirstRun('setup');
    return;
  }
  await routeAfterSetup();
}

// The same reading of the journal's first run the Mac app makes.
async function routeAfterSetup() {
  let probe;
  try {
    probe = await call('initProbe', { port: port() });
  } catch (error) {
    firstRun.error = error.message;
    renderFirstRun('setup');
    return;
  }
  if (probe === 'complete') {
    try { await landLegacyHome(); } catch { waitForFirstRun(); }
    return;
  }
  waitForFirstRun();
}

// A completed reading is required; a failed probe keeps browser setup available.
async function firstRunDone() {
  return await call('initProbe').catch(() => 'incomplete') === 'complete';
}

// The rest of the first run is the journal's own page, the one every journal
// shows, in the owner's browser. The window waits until the journal says it
// is done, then lands home. A sign-in start opens the page only once the
// owner opens the window.
const firstRunWait = { timer: null, opened: false, checking: false };

function waitForFirstRun() {
  firstRun.error = null;
  renderFirstRun('browser');
  if (firstRunWait.timer === null) firstRunWait.timer = setInterval(checkFirstRunDone, 2000);
  if (!firstRunWait.opened && state.init.launch !== 'sign-in') openFirstRunPage();
}

async function openFirstRunPage() {
  firstRunWait.opened = true;
  firstRun.error = null;
  try {
    await call('open', { target: 'init', base: state.status?.base });
  } catch {
    firstRun.error = COPY.browserFailed;
  }
  if (firstRunWait.timer !== null) renderFirstRun('browser');
}

async function checkFirstRunDone() {
  if (firstRunWait.checking || firstRunWait.timer === null) return;
  firstRunWait.checking = true;
  try {
    if (await call('initProbe', { port: port() }) === 'complete' && firstRunWait.timer !== null) {
      await landLegacyHome();
      clearInterval(firstRunWait.timer);
      firstRunWait.timer = null;
    }
  } catch { /* the next check asks again */ } finally {
    firstRunWait.checking = false;
  }
}

async function landLegacyHome() {
  if (firstRun.adopted) state.message = COPY.adoptLandingLine;
  state.pane = 'home';
  await refreshStatus(true);
  const on = state.status?.service?.starts_at_sign_in;
  if (state.status?.service?.installed === true && typeof on === 'boolean') {
    await syncAppRunEntry(on);
  }
  show('main');
  startPolling();
  await loadJournalFacts();
}


// --- first-run flow: the window finishes setup ----------------------------

const firstRun = {
  location: '',
  holdsJournal: false,
  steps: [],
  adopted: false,
  error: null,
  ownerName: '',
  ownerNameTouched: false,
  lastNameError: null,
};

function canContinueMarkStep(view) {
  if (!view || view.authoritative === false) return false;
  return view.mark?.state === 'locked' || displayableMark(view.mark?.render);
}

function syncSetupNameFieldUi(nameInput, nameErrorEl, nameHelpEl, errorText, busy) {
  if (!nameInput) return;
  nameInput.disabled = Boolean(busy);
  const hasError = typeof errorText === 'string' && errorText.length > 0;
  nameInput.setAttribute('aria-invalid', hasError ? 'true' : 'false');
  nameInput.classList.toggle('input-error', hasError);
  const describedBy = [];
  if (hasError && nameErrorEl) describedBy.push(nameErrorEl.id);
  if (nameHelpEl && !nameHelpEl.hidden) describedBy.push(nameHelpEl.id);
  if (describedBy.length > 0) {
    nameInput.setAttribute('aria-describedby', describedBy.join(' '));
  } else {
    nameInput.removeAttribute('aria-describedby');
  }
  if (nameErrorEl) {
    nameErrorEl.textContent = hasError ? errorText : '';
    nameErrorEl.hidden = !hasError;
  }
}

function submitMarkStep() {
  const currentView = state.flow;
  if (!currentView || currentView.phase !== 'mark') return;
  if (Boolean(currentView.busy) || !canContinueMarkStep(currentView)) return;
  const proposalId = typeof currentView.mark?.proposal_id === 'string' ? currentView.mark.proposal_id : '';
  call('flow', {
    intent: 'continue-mark',
    proposal_id: proposalId,
    name: firstRun.ownerName,
  });
}

let downloadWatchTimer = null;
function syncDownloadWatch(watch) {
  if (watch && downloadWatchTimer === null) {
    downloadWatchTimer = setInterval(() => {
      call('flow', { intent: 'refresh' }).catch(() => {});
    }, 2000);
  } else if (!watch && downloadWatchTimer !== null) {
    clearInterval(downloadWatchTimer);
    downloadWatchTimer = null;
  }
}

let signInTouched = false;
let signInOn = true;
let signInScreen = false;
let flowFocus = null;
let paneFocus = null;

function continueThinking(choice) {
  let timezone = null;
  try { timezone = Intl.DateTimeFormat().resolvedOptions().timeZone; } catch { /* the journal can place the day */ }
  return call('flow', { intent: 'continue-thinking', choice, timezone });
}
let homeLanded = false;

function clearSetupFrame() {
  const root = $('firstrun');
  if (root) {
    root.replaceChildren();
    root.removeAttribute('data-phase');
  }
  syncSetupGround();
}

function setupStep(view) {
  if (view.phase === 'welcome' || view.phase === 'sign-in') return 1;
  if (view.phase === 'folder') return 2;
  if (view.phase === 'setup' && (view.setup_running || view.setup_failed)) return 2;
  if (view.phase === 'mark') return 3;
  if (view.phase === 'thinking') return 4;
  return null;
}

// Line glyphs for the welcome card's tiles (24-unit boxes, stroked in the orange text colour).
const SETUP_GLYPHS = {
  journal: ['M5 4h11a3 3 0 0 1 3 3v13H8a3 3 0 0 1-3-3z', 'M5 17a3 3 0 0 1 3-3h11'],
  app: ['M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8z', 'M12 2v3', 'M12 19v3', 'M2 12h3', 'M19 12h3', 'M4.9 4.9l2.1 2.1', 'M17 17l2.1 2.1', 'M4.9 19.1l2.1-2.1', 'M17 7l2.1-2.1'],
  thinking: ['M9 18h6', 'M10 21h4', 'M12 3a6 6 0 0 0-3.5 10.9c.6.5 1 1.2 1 2.1h5c0-.9.4-1.6 1-2.1A6 6 0 0 0 12 3z'],
};

function setupGlyph(name) {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', '0 0 24 24');
  svg.setAttribute('aria-hidden', 'true');
  for (const d of SETUP_GLYPHS[name]) {
    const path = document.createElementNS(ns, 'path');
    path.setAttribute('d', d);
    svg.append(path);
  }
  return el('span', { class: 'setup-tile' }, svg);
}

function renderProgress(step) {
  if (step == null) return null;
  const dots1 = [];
  for (let i = 1; i <= 4; i++) {
    const cls = i < step ? 'setup-dot-done' : (i === step ? 'setup-dot-current' : 'setup-dot-future');
    dots1.push(el('span', { class: `setup-dot ${cls}` }));
  }
  const dots2 = [];
  for (let i = 5; i <= 8; i++) {
    dots2.push(el('span', { class: 'setup-dot setup-dot-future' }));
  }
  return el('div', { class: 'setup-progress', role: 'img', 'aria-label': COPY.setup.step(step) },
    ...dots1,
    el('span', { class: 'setup-progress-gap' }),
    ...dots2,
    el('span', { class: 'setup-progress-label', 'aria-hidden': 'true' }, document.createTextNode(COPY.setup.step(step))),
  );
}

function renderFooterDownloads(view) {
  const flow = view;
  const copy = flow.copy?.downloads || {};
  const rows = [];

  // Speech row
  const speech = flow.downloads?.speech;
  if (speech && (speech.state === 'downloading' || speech.state === 'error' || flow.speech_retry)) {
    const parts = [el('span', { class: 'setup-download-name' }, document.createTextNode(copy.speech || ''))];
    if (speech.state === 'downloading') {
      if (typeof speech.bytes_total === 'number' && speech.bytes_total > 0) {
        const done = speech.bytes_done || 0;
        const total = speech.bytes_total;
        parts.push(el('span', { class: 'setup-download-bytes' }, document.createTextNode(t('downloads.progress', { done: formatBytes(done), total: formatBytes(total) }))));
        const pct = Math.max(0, Math.min(100, Math.round((done / total) * 100)));
        const fill = el('span', { class: 'setup-download-fill' });
        fill.style.width = `${pct}%`;
        parts.push(el('div', {
          class: 'setup-download-bar',
          role: 'progressbar',
          'aria-valuemin': '0',
          'aria-valuemax': '100',
          'aria-valuenow': String(pct)
        }, fill));
      } else {
        if (typeof speech.bytes_done === 'number' && speech.bytes_done > 0) {
          parts.push(el('span', { class: 'setup-download-bytes' }, document.createTextNode(formatBytes(speech.bytes_done))));
        }
        parts.push(el('div', { class: 'setup-download-bar setup-download-bar-indeterminate' }));
      }
    } else if (speech.state === 'error') {
      if (speech.error?.detail) {
        parts.push(el('span', { class: 'setup-download-detail' }, document.createTextNode(speech.error.detail)));
      }
      if (flow.speech_retry) {
        parts.push(el('button', {
          type: 'button',
          'data-focus-key': 'speech:retry',
          disabled: Boolean(flow.busy) || flow.authoritative === false,
          on: {
            click: () => {
              if (flow.authoritative === false) return;
              call('flow', { intent: 'retry-speech-download' });
            }
          }
        }, document.createTextNode(copy.retry || COPY.tryAgain)));
      }
    } else if (flow.speech_retry) {
      parts.push(el('button', {
        type: 'button',
        'data-focus-key': 'speech:retry',
        disabled: Boolean(flow.busy) || flow.authoritative === false,
        on: {
          click: () => {
            if (flow.authoritative === false) return;
            call('flow', { intent: 'retry-speech-download' });
          }
        }
      }, document.createTextNode(copy.retry || COPY.tryAgain)));
    }
    rows.push(el('div', { class: 'setup-download', 'data-download': 'speech' }, ...parts));
  }

  // Thinking row
  const thinking = flow.downloads?.thinking;
  if (thinking && (thinking.state === 'downloading' || thinking.state === 'error' || flow.thinking_retry)) {
    const parts = [el('span', { class: 'setup-download-name' }, document.createTextNode(copy.thinking || ''))];
    if (thinking.state === 'downloading') {
      if (typeof thinking.bytes_total === 'number' && thinking.bytes_total > 0) {
        const done = thinking.bytes_done || 0;
        const total = thinking.bytes_total;
        parts.push(el('span', { class: 'setup-download-bytes' }, document.createTextNode(t('downloads.progress', { done: formatBytes(done), total: formatBytes(total) }))));
        const pct = Math.max(0, Math.min(100, Math.round((done / total) * 100)));
        const fill = el('span', { class: 'setup-download-fill' });
        fill.style.width = `${pct}%`;
        parts.push(el('div', {
          class: 'setup-download-bar',
          role: 'progressbar',
          'aria-valuemin': '0',
          'aria-valuemax': '100',
          'aria-valuenow': String(pct)
        }, fill));
      } else {
        if (typeof thinking.bytes_done === 'number' && thinking.bytes_done > 0) {
          parts.push(el('span', { class: 'setup-download-bytes' }, document.createTextNode(formatBytes(thinking.bytes_done))));
        }
        parts.push(el('div', { class: 'setup-download-bar setup-download-bar-indeterminate' }));
      }
      const paintedAttempt = typeof thinking.attempt_id === 'string' ? thinking.attempt_id : '';
      if (flow.thinking_cancel && paintedAttempt.trim()) {
        parts.push(el('button', {
          type: 'button',
          'data-focus-key': 'thinking:cancel',
          disabled: Boolean(flow.busy) || flow.authoritative === false,
          on: {
            click: () => {
              if (flow.authoritative === false) return;
              call('flow', { intent: 'cancel-thinking-download', attempt_id: paintedAttempt });
            }
          }
        }, document.createTextNode(copy.cancel || COPY.cancel)));
      }
    } else if (thinking.state === 'error') {
      if (thinking.error?.detail) {
        parts.push(el('span', { class: 'setup-download-detail' }, document.createTextNode(thinking.error.detail)));
      }
      if (flow.thinking_retry) {
        parts.push(el('button', {
          type: 'button',
          'data-focus-key': 'thinking:retry',
          disabled: Boolean(flow.busy) || flow.authoritative === false,
          on: {
            click: () => {
              if (flow.authoritative === false) return;
              call('flow', { intent: 'start-thinking-download' });
            }
          }
        }, document.createTextNode(copy.retry || COPY.tryAgain)));
      }
    } else if (flow.thinking_retry) {
      parts.push(el('button', {
        type: 'button',
        'data-focus-key': 'thinking:retry',
        disabled: Boolean(flow.busy) || flow.authoritative === false,
        on: {
          click: () => {
            if (flow.authoritative === false) return;
            call('flow', { intent: 'start-thinking-download' });
          }
        }
      }, document.createTextNode(copy.retry || COPY.tryAgain)));
    }
    rows.push(el('div', { class: 'setup-download', 'data-download': 'thinking' }, ...parts));
  }

  // Models row
  if (flow.models?.showing) {
    const parts = [
      el('span', { class: 'setup-download-detail' }, document.createTextNode(flow.models.detail || '')),
      el('button', {
        type: 'button',
        'data-focus-key': 'models:retry',
        disabled: Boolean(flow.models.pending) || Boolean(flow.busy),
        on: { click: () => call('flow', { intent: 'retry-models' }) }
      }, document.createTextNode(COPY.tryAgain))
    ];
    rows.push(el('div', { class: 'setup-download', 'data-download': 'models' }, ...parts));
  }

  if (rows.length === 0) return null;
  return el('div', { class: 'setup-downloads' }, ...rows);
}

let setupRunningArmed = false;

// A repaint, the retry button and the timer share one check. Once this
// transition ends no outstanding timer or reply can finish a later one.
let setupHomeCheck = null;

async function finishSetupToHome(check = { attempts: 0 }) {
  if (check.busy) return;
  setupHomeCheck = check;
  clearTimeout(check.timer);
  const retry = () => {
    if (setupHomeCheck === check) finishSetupToHome(check);
  };
  if (state.folderBusy || state.setupReturnConfirm) {
    check.timer = setTimeout(retry, 1000);
    return;
  }
  check.busy = true;
  if (check.error) renderSetupStatusError(check);
  let status;
  try {
    status = await call('status');
  } catch (error) {
    if (setupHomeCheck !== check) return;
    check.busy = false;
    check.error = error;
    renderSetupStatusError(check);
    const delay = Math.min(30000, 1000 * 2 ** check.attempts++);
    check.timer = setTimeout(retry, delay);
    return;
  }
  if (setupHomeCheck !== check) return;
  setupRunningArmed = false;
  setupHomeCheck = null;
  applyStatus(status);
  syncDownloadWatch(state.flow.watch_downloads);
  landHome(state.flow);
  if (status?.service?.installed === true && typeof status.service.starts_at_sign_in === 'boolean') {
    await syncAppRunEntry(status.service.starts_at_sign_in);
  }
}

function renderSetupStatusError(check) {
  const error = check.error;
  const root = $('firstrun');
  root.setAttribute('data-phase', 'home');
  root.replaceChildren();

  const band = el('header', { class: 'setup-band' },
    el('img', { class: 'setup-lockup', src: '/lockup-solstone-horizontal.svg', alt: t('brand') }),
    el('span', { class: 'setup-band-label' }, document.createTextNode(COPY.setup.band))
  );
  const lead = el('div', { class: 'setup-lead' });
  const card = el('div', { class: 'setup-card' },
    statusFailure(error, () => {
      if (setupHomeCheck === check) finishSetupToHome(check);
    }, state.folderBusy || state.setupReturnConfirm || check.busy)
  );
  const columns = el('div', { class: 'setup-columns' }, lead, card);
  const sheet = el('div', { class: 'setup-sheet' }, band, columns);
  const ret = state.folders?.return_journal ?? null;
  if (state.folderError) {
    sheet.append(el('p', { class: 'error setup-folder-error', role: 'alert' }, document.createTextNode(state.folderError)));
  }
  const retConfirm = renderSetupReturnConfirm(ret);
  if (retConfirm) sheet.append(retConfirm);
  const errFooterBtn = renderSetupReturnButton(ret);
  sheet.append(el('footer', { class: 'setup-footer' }, ...(errFooterBtn ? [errFooterBtn] : [])));
  root.append(sheet);
  show('firstrun');
}

function renderFlow(view) {
  if (!view) return;
  const previousPhase = state.flow?.phase ?? null;
  const previousMarkState = state.flow?.mark?.state ?? null;
  const previousProposalId = state.flow?.mark?.proposal_id ?? null;
  const previousAuthoritative = state.flow?.authoritative ?? null;
  const previousError = state.flow?.error ?? null;
  state.flow = view;
  const resting = view.resting && view.creating_new_journal !== true;
  const finishing = setupRunningArmed && view.phase === 'home' && !resting;
  if (!finishing) {
    clearTimeout(setupHomeCheck?.timer);
    setupHomeCheck = null;
  }
  syncDownloadWatch(!finishing && view.watch_downloads);

  if (view.phase === 'mark' && !firstRun.ownerNameTouched) {
    firstRun.ownerName = typeof view.identity?.name === 'string' ? view.identity.name : '';
  }

  if (view.phase !== 'welcome' && view.phase !== 'sign-in') {
    signInTouched = false;
    signInScreen = false;
  } else if (!signInScreen && !signInTouched) {
    signInOn = view.sign_in !== false;
    signInScreen = true;
  }

  if (view.phase === 'setup' && view.setup_running === true) {
    setupRunningArmed = true;
  }

  if (view.phase !== 'opening') {
    state.switchingJournal = false;
  }

  if (resting) {
    clearSetupFrame();
    show('main');
    render();
    return;
  }
  if (view.phase === 'home') {
    if (previousPhase !== null && previousPhase !== 'home') {
      homeLanded = false;
    }
    if (finishing) {
      if (!setupHomeCheck) finishSetupToHome();
      else if (setupHomeCheck.error) renderSetupStatusError(setupHomeCheck);
      return;
    }
    const enteredFromSetup = previousPhase !== null && previousPhase !== 'home';
    landHome(view, !enteredFromSetup);
    if (enteredFromSetup) {
      refreshStatus(false, true);
    }
    return;
  }
  if (view.phase === 'opening' && !state.switchingJournal && view.creating_new_journal !== true) {
    const installed = state.status?.service?.installed === true;
    const hasPort = state.status?.service?.port != null;
    const disp = display();
    if (installed && hasPort && (disp === 'stopped' || disp === 'not-running')) {
      clearSetupFrame();
      show('main');
      render();
      return;
    }
  }

  const root = $('firstrun');
  const focused = document.activeElement;
  if (view.phase === previousPhase && focused && focused.tagName === 'INPUT' && root.contains(focused)) {
    if (view.phase === 'mark' && focused.id === 'setup-name') {
      const structuralChange =
        previousMarkState !== (view.mark?.state ?? null)
        || previousProposalId !== (view.mark?.proposal_id ?? null)
        || previousAuthoritative !== (view.authoritative ?? null)
        || previousError !== (view.error ?? null);
      if (!structuralChange) {
        syncSetupNameFieldUi(
          focused,
          $('setup-name-error'),
          $('setup-name-help'),
          view.name_error,
          view.busy
        );
        const primaryBtn = root.querySelector('[data-focus-key="primary"]');
        if (primaryBtn) primaryBtn.disabled = Boolean(view.busy) || !canContinueMarkStep(view);
        const tryBtn = root.querySelector('[data-focus-key="mark:try"]');
        if (tryBtn) tryBtn.disabled = Boolean(view.busy) || view.authoritative === false;
        const restoreBtn = root.querySelector('[data-setup-action="open-restore"]');
        if (restoreBtn) restoreBtn.disabled = Boolean(view.busy) || view.authoritative === false;
        syncSetupReturnDisabled(root);
        firstRun.lastNameError = typeof view.name_error === 'string' && view.name_error.length > 0 ? view.name_error : null;
        return;
      }
    } else {
      syncSetupReturnDisabled(root);
      return;
    }
  }

  if (view.phase !== previousPhase) {
    flowFocus = null;
  } else if (focused && root.contains(focused)) {
    const key = focused.getAttribute ? focused.getAttribute('data-focus-key') : null;
    flowFocus = key || null;
  } else if (focused && focused !== document.body) {
    flowFocus = null;
  }

  root.replaceChildren();
  root.setAttribute('data-phase', view.phase);

  const band = el('header', { class: 'setup-band' },
    el('img', { class: 'setup-lockup', src: '/lockup-solstone-horizontal.svg', alt: t('brand') }),
    el('span', { class: 'setup-band-label' }, document.createTextNode(COPY.setup.band))
  );

  const lead = el('div', { class: 'setup-lead' });
  const card = el('div', { class: 'setup-card' });
  const columns = el('div', { class: 'setup-columns' }, lead, card);
  const sheet = el('div', { class: 'setup-sheet' }, band, columns);

  let footerProgress = null;
  let footerDownloads = null;
  let footerPrimary = null;

  const step = setupStep(view);
  if (step !== null) {
    footerProgress = renderProgress(step);
  }

  const copy = view.copy || {};

  if (view.phase === 'welcome' || view.phase === 'sign-in') {
    const welcome = copy.welcome || {};
    const login = copy.login || {};
    put(lead,
      el('h1', {}, document.createTextNode(welcome.title || copy.heading || '')),
      welcome.body ? el('p', {}, document.createTextNode(welcome.body)) : null,
      Array.isArray(welcome.how_it_fits) && typeof welcome.how_it_fits[2] === 'string'
        ? el('p', {}, document.createTextNode(welcome.how_it_fits[2]))
        : null
    );

    const fit = (glyph, term, text) => el('div', { class: 'setup-fit' },
      setupGlyph(glyph),
      el('div', {},
        el('span', { class: 'setup-fit-term' }, document.createTextNode(term)),
        el('span', { class: 'setup-fit-text' }, document.createTextNode(text))
      )
    );
    put(card,
      el('h2', { class: 'setup-card-h' }, document.createTextNode(COPY.setup.fitsTitle)),
      fit('journal', COPY.setup.journalTerm, COPY.setup.journalText),
      fit('app', COPY.setup.appTerm, COPY.setup.appText),
      fit('thinking', COPY.setup.thinkingTerm, COPY.setup.thinkingText),
      el('hr', { class: 'setup-sep' }),
      el('button', {
        type: 'button',
        id: 'sign-in-check',
        class: 'setup-switch-row',
        role: 'switch',
        'aria-checked': signInOn ? 'true' : 'false',
        'aria-label': login.label || COPY.startAtSignIn,
        'data-focus-key': 'sign-in',
        disabled: Boolean(view.busy),
        on: {
          click: () => {
            signInTouched = true;
            signInOn = !signInOn;
            renderFlow(state.flow);
          }
        }
      },
        el('span', { class: 'setup-switch', 'aria-hidden': 'true' }),
        el('span', { class: 'setup-switch-text' },
          el('span', { class: 'setup-switch-label' }, document.createTextNode(login.label || COPY.startAtSignIn)),
          el('span', { class: 'setup-switch-help' }, document.createTextNode(COPY.setup.signIn))
        )
      ),
      view.error ? el('p', { class: 'error', role: 'alert' }, document.createTextNode(view.error)) : null
    );

    footerPrimary = el('button', {
      type: 'button',
      class: 'primary',
      'data-focus-key': 'primary',
      disabled: Boolean(view.busy),
      on: {
        click: async () => {
          const on = signInOn;
          try {
            if (view.phase === 'welcome') await call('flow', { intent: 'acknowledge' });
            await call('flow', { intent: 'choose-sign-in', on });
            await call('flow', { intent: 'continue-sign-in' });
          } catch {
            // receive() already painted the error on this phase. Stop the sequence.
          }
        }
      }
    }, document.createTextNode(COPY.setup.start));
  } else if (view.phase === 'folder') {
    const folderCopy = copy.folder || {};
    put(lead,
      el('h1', {}, document.createTextNode(COPY.setup.folderTitle)),
      el('p', {}, document.createTextNode(COPY.setup.folderText))
    );

    if (!firstRun.location) {
      // Starting a new journal seeds the next free sibling path from Rust;
      // initial setup adopts a journal this install set up before if present.
      firstRun.location = view.creating_new_journal === true && view.journal_path
        ? view.journal_path
        : (state.status?.service?.journal || state.init?.default_location || '');
      call('holdsJournal', { path: firstRun.location }).then(holds => {
        if (holds !== firstRun.holdsJournal) {
          firstRun.holdsJournal = holds;
          renderFlow(state.flow);
        }
      }).catch(() => {});
    }
    const locationInput = el('input', {
      type: 'text',
      value: firstRun.location,
      'aria-label': COPY.location,
      disabled: Boolean(view.busy),
    });
    locationInput.addEventListener('change', async () => {
      firstRun.location = locationInput.value;
      firstRun.holdsJournal = await call('holdsJournal', { path: firstRun.location }).catch(() => false);
      renderFlow(state.flow);
    });

    const pickBtn = el('button', {
      type: 'button',
      'data-focus-key': 'folder:change',
      disabled: Boolean(view.busy),
      on: {
        click: async () => {
          try {
            const picked = await call('pickFolder', { start: firstRun.location });
            if (picked) {
              firstRun.location = picked.path;
              firstRun.holdsJournal = picked.holds_journal;
              firstRun.error = null;
              renderFlow(state.flow);
            }
          } catch (error) {
            firstRun.error = error?.message || COPY.folderPickerFailed;
            renderFlow(state.flow);
          }
        }
      }
    }, document.createTextNode(folderCopy.change || COPY.chooseLocation));

    put(card,
      el('h2', { class: 'setup-card-h' }, document.createTextNode(COPY.setup.folderLabel)),
      el('div', { class: 'row setup-folder-row' }, locationInput, pickBtn),
      firstRun.holdsJournal ? el('p', { class: 'faint' }, document.createTextNode(COPY.journalFound)) : null,
      (view.error || firstRun.error) ? el('p', { class: 'error', role: 'alert' }, document.createTextNode(view.error || firstRun.error)) : null
    );

    footerPrimary = el('button', {
      type: 'button',
      class: 'primary',
      'data-focus-key': 'primary',
      disabled: Boolean(view.busy),
      on: {
        click: () => {
          firstRun.adopted = firstRun.holdsJournal;
          firstRun.steps = [];
          call('flow', { intent: 'start-setup', path: firstRun.location });
        }
      }
    }, document.createTextNode(folderCopy.continue || COPY.continueButton));
  } else if (view.phase === 'setup') {
    if (view.setup_running || view.setup_failed) {
      put(lead,
        el('h1', {}, document.createTextNode(COPY.setupTitle)),
        el('p', { class: 'muted' }, document.createTextNode(COPY.setupSubtitle))
      );
      put(card,
        el('div', {}, el('ul', { class: 'steps' },
          firstRun.steps.filter(item => COPY.steps[item.step]).map(item =>
            el('li', { class: item.state }, document.createTextNode(COPY.steps[item.step]))
          )
        )),
        view.error ? failure(COPY.setupStopped, view.error) : null,
        view.error ? el('button', {
          type: 'button',
          class: 'primary',
          disabled: Boolean(view.busy),
          'data-focus-key': 'retry-setup',
          on: { click: () => call('flow', { intent: 'retry-setup' }) }
        }, document.createTextNode(COPY.tryAgain)) : null
      );
    } else {
      // Between steps (setup just finished, state loading) nothing has stopped.
      put(lead,
        el('h1', {}, document.createTextNode(COPY.setupTitle))
      );
      if (view.error) put(card,
        failure(COPY.setupStopped, view.error),
        el('button', {
          type: 'button',
          class: 'primary',
          disabled: Boolean(view.busy),
          'data-focus-key': 'retry-state',
        on: { click: () => call('flow', { intent: 'retry-state' }) }
        }, document.createTextNode(COPY.tryAgain))
      );
    }
  } else if (view.phase === 'opening') {
    // Opening is a moment, not a step: no heading unless something went wrong.
    if (view.error) put(lead, el('h1', {}, document.createTextNode(COPY.setupStopped)));
    if (view.error) {
      put(card,
        failure(COPY.setupStopped, view.error),
        el('button', {
          type: 'button',
          class: 'primary',
          disabled: Boolean(view.busy),
          'data-focus-key': 'retry-state',
        on: { click: () => call('flow', { intent: 'retry-state' }) }
        }, document.createTextNode(COPY.tryAgain))
      );
    }
  } else if (view.phase === 'mark') {
    const markCopy = copy.mark || {};
    const nameCopy = copy.name || {};
    const markLocked = view.mark?.state === 'locked';
    const markBox = el('div');
    const markMissing = view.mark?.render == null;
    if (!markMissing) renderMarkCard(markBox, view.mark.render);
    const canCommit = canContinueMarkStep(view);

    const nameLabelText = nameCopy.label || COPY.setup.nameLabel;
    const namePlaceholderText = nameCopy.placeholder || COPY.setup.namePlaceholder;
    const nameHelpText = nameCopy.help || COPY.setup.nameHelp;

    if (markLocked) {
      put(lead,
        el('h1', {}, document.createTextNode(nameLabelText)),
        el('p', { class: 'muted' }, document.createTextNode(nameHelpText))
      );
    } else {
      put(lead,
        el('h1', {}, document.createTextNode(markCopy.title || '')),
        markCopy.help ? el('p', { class: 'muted' }, document.createTextNode(markCopy.help)) : null
      );
    }

    const markBand = el('div', { class: 'setup-mark-band' });
    put(markBand,
      markMissing
        ? (view.busy
          ? el('progress', { 'aria-label': markCopy.title || COPY.setupTitle })
          : (!markLocked && markCopy.error ? el('p', { class: 'error', role: 'alert' }, document.createTextNode(markCopy.error)) : null))
        : markBox
    );
    if (!markLocked && markCopy.try_another) {
      markBand.append(el('button', {
        type: 'button',
        class: 'setup-secondary',
        'data-focus-key': 'mark:try',
        disabled: Boolean(view.busy) || view.authoritative === false,
        on: {
          click: () => {
            if (view.authoritative === false) return;
            call('flow', { intent: 'regenerate-mark' });
          }
        }
      }, document.createTextNode(markCopy.try_another)));
    }
    if (!markLocked && markCopy.permanence) {
      markBand.append(el('p', { class: 'faint' }, document.createTextNode(markCopy.permanence)));
    }
    if (view.authoritative === false) {
      markBand.append(el('button', {
        type: 'button',
        disabled: Boolean(view.busy),
        'data-focus-key': 'retry-state',
        on: { click: () => call('flow', { intent: 'retry-state' }) }
      }, document.createTextNode(COPY.tryAgain)));
    }
    if (view.error) {
      markBand.append(el('p', { class: 'error setup-mark-error', role: 'alert' }, document.createTextNode(view.error)));
    }

    const nameHelpEl = el('p', { id: 'setup-name-help', class: 'faint' }, document.createTextNode(nameHelpText));
    nameHelpEl.hidden = markLocked;
    const nameErrorEl = el('p', { id: 'setup-name-error', class: 'error', role: 'alert' });
    const nameInput = el('input', {
      id: 'setup-name',
      type: 'text',
      value: firstRun.ownerName,
      placeholder: namePlaceholderText,
      required: true,
      'aria-required': 'true',
      autocomplete: 'name',
      'data-focus-key': 'setup-name',
      disabled: Boolean(view.busy),
      on: {
        input: () => {
          const hadNameError = Boolean(state.flow?.name_error || firstRun.lastNameError);
          firstRun.ownerName = nameInput.value;
          firstRun.ownerNameTouched = true;
          firstRun.lastNameError = null;
          if (state.flow) state.flow.name_error = null;
          syncSetupNameFieldUi(nameInput, nameErrorEl, nameHelpEl, null, state.flow?.busy);
          if (hadNameError) {
            call('flow', { intent: 'dismiss-name-error' }).catch(() => {});
          }
        },
        keydown: event => {
          if (event.key === 'Enter') {
            if (typeof event.preventDefault === 'function') event.preventDefault();
            submitMarkStep();
          }
        },
      },
    });
    syncSetupNameFieldUi(nameInput, nameErrorEl, nameHelpEl, view.name_error, view.busy);

    const nameBand = el('div', { class: 'setup-name-band' },
      el('label', { for: 'setup-name', class: 'setup-card-h' }, document.createTextNode(nameLabelText)),
      nameInput,
      nameHelpEl,
      nameErrorEl
    );

    put(card, markBand, el('hr', { class: 'setup-sep' }), nameBand);

    if (!markLocked) {
      card.append(el('button', {
        type: 'button',
        class: 'link setup-restore-link',
        'data-setup-action': 'open-restore',
        'data-focus-key': 'mark:restore',
        disabled: Boolean(view.busy) || view.authoritative === false,
        on: {
          click: () => {
            if (Boolean(view.busy) || view.authoritative === false) return;
            call('flow', { intent: 'open-restore' });
          }
        }
      }, document.createTextNode(COPY.locationCopy.restoreFromBackup)));
    }
    if (view.waiting_for_restore === true) {
      card.append(el('p', { class: 'faint setup-restore-waiting' }, document.createTextNode(COPY.browserLine)));
    }

    footerPrimary = el('button', {
      type: 'button',
      class: 'primary',
      'data-focus-key': 'primary',
      disabled: Boolean(view.busy) || !canCommit,
      on: {
        click: () => {
          submitMarkStep();
        }
      }
    }, document.createTextNode(markCopy.continue || COPY.continueButton));
  } else if (view.phase === 'thinking') {
    const thinkingCopy = copy.thinking || {};
    const choices = Array.isArray(thinkingCopy.choices) ? thinkingCopy.choices : [];
    const saved = Boolean(view.thinking_saved) && ['local', 'spp', 'byo', 'later'].includes(view.thinking_choice);
    const localCapable = view.thinking_capability === 'ok';
    const showLocal = localCapable || (Boolean(view.thinking_saved) && view.thinking_choice === 'local');
    const fitBand = typeof view.thinking_fit_band === 'string' ? view.thinking_fit_band : null;
    const isTightOrBlocked = fitBand === 'tight' || fitBand === 'blocked';
    const recommendedChoice = typeof view.thinking_recommended_choice === 'string'
      && ['local', 'spp', 'byo', 'later'].includes(view.thinking_recommended_choice)
      ? view.thinking_recommended_choice
      : null;

    let selectedChoice = null;
    if (Boolean(view.thinking_saved) && ['local', 'spp', 'byo'].includes(view.thinking_choice)) {
      selectedChoice = view.thinking_choice;
    } else if (!view.thinking_saved) {
      if (recommendedChoice && (recommendedChoice !== 'local' || localCapable)) {
        selectedChoice = recommendedChoice;
      } else if (localCapable) {
        selectedChoice = 'local';
      }
    }

    put(lead,
      el('h1', {}, document.createTextNode(COPY.setup.thinkingTitle)),
      el('p', {}, document.createTextNode(COPY.setup.thinkingLead))
    );

    if (isTightOrBlocked && typeof view.thinking_fit_summary === 'string' && view.thinking_fit_summary.length > 0) {
      card.append(el('p', { class: 'setup-fit-note' }, document.createTextNode(view.thinking_fit_summary)));
    } else if (!saved && !localCapable && !selectedChoice && typeof thinkingCopy.choose_later === 'string' && thinkingCopy.choose_later.length > 0) {
      card.append(el('p', {}, document.createTextNode(thinkingCopy.choose_later)));
    }

    const choiceGroup = el('div', { role: 'radiogroup', 'aria-label': COPY.setup.thinkingTitle });
    for (const choice of choices) {
      if (choice.id === 'local' && !showLocal) continue;
      const isSelected = selectedChoice === choice.id;
      const label = choice.id === 'local' ? COPY.setup.onThisPc : (choice.label || choice.id);
      let sub = null;
      if (choice.id === 'local') {
        if (typeof view.thinking_download_bytes === 'number' && view.thinking_download_bytes > 0) {
          sub = formatBytes(view.thinking_download_bytes);
        }
      } else if (typeof choice.sub === 'string' && choice.sub.length > 0) {
        sub = choice.sub;
      }
      const desc = choice.id === 'local'
        ? COPY.setup.localDesc
        : (typeof choice.description === 'string' && choice.description.length > 0 ? choice.description : null);

      choiceGroup.append(el('button', {
        type: 'button',
        class: 'setup-choice',
        role: 'radio',
        'data-choice-id': choice.id,
        'data-focus-key': choice.id,
        'aria-checked': isSelected ? 'true' : 'false',
        'aria-label': label,
        disabled: Boolean(view.busy) || view.authoritative === false,
        on: {
          click: () => {
            if (view.authoritative === false || Boolean(view.busy)) return;
            call('flow', { intent: 'choose-thinking', choice: choice.id });
          }
        }
      },
        el('span', { class: 'setup-radio', 'aria-hidden': 'true' }),
        el('span', { class: 'setup-choice-body' },
          el('span', { class: 'setup-choice-head' },
            el('span', { class: 'setup-choice-label' }, document.createTextNode(label)),
            sub ? el('span', { class: 'setup-choice-sub' }, document.createTextNode(sub)) : null
          ),
          desc ? el('span', { class: 'setup-choice-desc' }, document.createTextNode(desc)) : null
        )
      ));
    }
    card.append(choiceGroup);

    if (isTightOrBlocked
      && typeof thinkingCopy.spare_computer_summary === 'string' && thinkingCopy.spare_computer_summary.length > 0
      && typeof thinkingCopy.spare_computer_body === 'string' && thinkingCopy.spare_computer_body.length > 0) {
      card.append(el('details', { class: 'setup-spare-disclosure' },
        el('summary', {}, document.createTextNode(thinkingCopy.spare_computer_summary)),
        el('p', {}, document.createTextNode(thinkingCopy.spare_computer_body))
      ));
    }

    if (typeof thinkingCopy.later === 'string' && thinkingCopy.later.length > 0) {
      const laterSaved = Boolean(view.thinking_saved) && view.thinking_choice === 'later';
      card.append(el('button', {
        type: 'button',
        class: laterSaved ? 'setup-text setup-text-chosen' : 'setup-text',
        'aria-pressed': laterSaved ? 'true' : 'false',
        'data-focus-key': 'later',
        disabled: Boolean(view.busy) || view.authoritative === false,
        on: {
          click: () => {
            if (view.authoritative === false || Boolean(view.busy)) return;
            continueThinking('later');
          }
        }
      }, document.createTextNode(thinkingCopy.later)));
    }

    if (view.authoritative === false) {
      card.append(el('button', {
        type: 'button',
        disabled: Boolean(view.busy),
        'data-focus-key': 'retry-state',
        on: { click: () => call('flow', { intent: 'retry-state' }) }
      }, document.createTextNode(COPY.tryAgain)));
    }

    if (view.error) {
      card.append(el('p', { class: 'error', role: 'alert' }, document.createTextNode(view.error)));
    }

    footerDownloads = renderFooterDownloads(view);

    if (!view.thinking_saved && selectedChoice && (selectedChoice !== 'local' || localCapable)) {
      footerPrimary = el('button', {
        type: 'button',
        class: 'primary',
        'data-focus-key': 'primary',
        disabled: Boolean(view.busy) || view.authoritative === false,
        on: {
          click: () => {
            if (view.authoritative === false || Boolean(view.busy)) return;
            continueThinking(selectedChoice);
          }
        }
      }, document.createTextNode(thinkingCopy.continue || COPY.continueButton));
    } else if (Boolean(view.thinking_saved) && ['local', 'spp', 'byo', 'later'].includes(view.thinking_choice) && view.can_finalize) {
      footerPrimary = el('button', {
        type: 'button',
        class: 'primary',
        'data-focus-key': 'primary',
        disabled: Boolean(view.busy) || view.authoritative === false,
        on: {
          click: () => {
            if (view.authoritative === false || Boolean(view.busy)) return;
            continueThinking(view.thinking_choice);
          }
        }
      }, document.createTextNode(thinkingCopy.continue || COPY.continueButton));
    }
  }

  const returnJournal = state.folders?.return_journal ?? null;
  if (state.folderError) {
    sheet.append(el('p', { class: 'error setup-folder-error', role: 'alert' }, document.createTextNode(state.folderError)));
  }
  const returnConfirm = renderSetupReturnConfirm(returnJournal);
  if (returnConfirm) sheet.append(returnConfirm);

  const footerChildren = [];
  if (footerProgress) footerChildren.push(footerProgress);
  const returnButton = renderSetupReturnButton(returnJournal);
  if (returnButton) footerChildren.push(returnButton);
  if (footerDownloads) footerChildren.push(footerDownloads);
  if (footerPrimary) footerChildren.push(footerPrimary);
  const footer = el('footer', { class: 'setup-footer' }, ...footerChildren);
  sheet.append(footer);

  root.append(sheet);

  show('firstrun');
  const hasNameError = view.phase === 'mark' && typeof view.name_error === 'string' && view.name_error.length > 0;
  firstRun.lastNameError = hasNameError ? view.name_error : null;
  if (hasNameError) {
    const nameInput = $('setup-name');
    if (nameInput && !nameInput.disabled) {
      nameInput.focus();
    }
    flowFocus = null;
  } else if (view.phase !== previousPhase) {
    const heading = lead.querySelector('h1');
    if (heading) {
      heading.tabIndex = -1;
      heading.focus();
    }
  } else if (flowFocus) {
    // A control disabled by a busy round-trip keeps its claim until it is enabled again.
    const candidate = root.querySelector(`[data-focus-key="${flowFocus}"]`);
    if (candidate && !candidate.disabled) {
      candidate.focus();
      flowFocus = null;
    } else if (!view.busy) {
      flowFocus = null;
    }
  }
}

function landHome(view, loadFacts = true) {
  state.flow = view;
  firstRun.ownerName = '';
  firstRun.ownerNameTouched = false;
  firstRun.lastNameError = null;
  clearSetupFrame();
  if (!homeLanded) {
    homeLanded = true;
    state.pane = 'home';
    show('main');
    if (firstRun.adopted) state.message = COPY.adoptLandingLine;
    render(true);
    const heading = $('pane').querySelector('h1');
    if (heading) {
      heading.tabIndex = -1;
      heading.focus();
    }
    if (loadFacts && display() === 'running') loadJournalFacts();
    return;
  }
  show('main');
  if (state.pane === 'home') render(false);
}

listeners.flow.push((message) => {
  if (state.init?.setup_sequence_enabled !== true) return;
  applyFlowUpdate(message, message.view);
});

listeners.setup.push(({ progress }) => {
  if (progress.kind === 'step-started') {
    firstRun.steps = firstRun.steps.filter(item => item.step !== progress.step);
    firstRun.steps.push({ step: progress.step, state: 'active' });
  } else if (progress.kind === 'step-finished') {
    const item = firstRun.steps.find(entry => entry.step === progress.step);
    if (item) item.state = progress.outcome === 'skipped' ? 'skipped' : 'done';
    firstRun.steps = firstRun.steps.filter(entry => entry.state !== 'skipped');
  } else if (progress.kind === 'step-failed') {
    const item = firstRun.steps.find(entry => entry.step === progress.step);
    if (item) item.state = 'failed';
  }
  if (state.init?.setup_sequence_enabled !== true) {
    renderFirstRun('setup');
  } else if (state.flow?.phase === 'setup') {
    renderFlow(state.flow);
  }
});

// --- the main window -----------------------------------------------------

function renderSidebar() {
  const list = $('panes');
  list.replaceChildren(...Object.entries(COPY.panes).map(([key, title]) =>
    el('li', { role: 'presentation' }, el('button', {
      type: 'button', role: 'tab', 'aria-selected': String(state.pane === key),
      on: { click: () => openPane(key) },
    }, title))));
  $('admin-terminal').textContent = COPY.adminTerminal;
  $('quit').textContent = COPY.quit;
  $('quit').disabled = Boolean(state.pending);
}

function openPane(key) {
  if (key !== 'journal') {
    state.pinResetTarget = null;
    state.confirmNewJournal = false;
    state.switchConfirmPath = null;
    state.folderError = null;
  }
  if (key !== 'devices') closePairing();
  state.updateActionError = null;
  state.pane = key;
  state.message = key === 'home' ? state.message : null;
  if (key === 'journal' && state.status?.service?.journal) {
    const epoch = state.journalEpoch;
    const requestedPath = state.status.service.journal;
    call('diskUsage', { path: requestedPath }).then(bytes => {
      if (epoch !== state.journalEpoch) return;
      state.diskBytes = bytes;
      render();
    }).catch(() => {});
  }
  if (key === 'devices') loadDevices();
  if (key === 'updates') {
    call('update', { action: 'view' })
      .then(view => { state.update = view; render(); })
      .catch(error => {
        state.updateActionError = error?.message || COPY.updates.actionFailed;
        if (state.pane === 'updates') render();
      });
  }
  render();
}

function statusLine() {
  const key = display();
  return el('p', { class: `status ${key}` }, COPY.display[key] ?? COPY.unknown);
}

function message() {
  const other = actionMessage();
  if (!state.statusError) return other;
  return el('div', {}, statusFailure(state.statusError, () => refreshStatus()), other);
}

function actionMessage() {
  if (syncRetryNeeded) {
    return el('div', { class: 'field' },
      state.message ? el('p', { class: 'error', role: 'alert' }, state.message) : null,
      el('button', {
        type: 'button',
        on: { click: () => retrySyncSignIn() }
      }, COPY.tryAgain)
    );
  }
  return state.message ? el('p', { class: 'muted' }, state.message) : null;
}

function flowError() {
  const text = state.flow?.error;
  return text ? el('p', { class: 'error', role: 'alert' }, document.createTextNode(text)) : null;
}

function info(label, value) {
  return el('div', { class: 'info' }, el('h2', {}, label), el('div', { class: 'value' }, value));
}

function openPage(target) {
  return call('open', { target, base: state.status?.base }).catch(error => {
    state.message = error.message;
    render();
  });
}

function retryWord(copy) {
  return typeof copy.retry === 'string' && copy.retry ? copy.retry : COPY.tryAgain;
}

function showsBytes(download) {
  return typeof download.bytes_total === 'number'
    || (typeof download.bytes_done === 'number' && download.bytes_done > 0)
    || download.state === 'downloading';
}

function byteText(download) {
  const done = typeof download.bytes_done === 'number' ? download.bytes_done : 0;
  if (typeof download.bytes_total === 'number' && download.bytes_total > 0) {
    return t('downloads.progress', { done: formatBytes(done), total: formatBytes(download.bytes_total) });
  }
  return done > 0 ? formatBytes(done) : '';
}

function speechBlock() {
  const flow = state.flow;
  const speech = flow?.downloads?.speech;
  if (!speech) return null;
  const copy = flow.copy?.downloads || {};
  const parts = [];
  if (copy.speech) parts.push(el('p', {}, document.createTextNode(copy.speech)));
  if (speech.state === 'idle' && copy.idle) parts.push(el('p', { class: 'muted' }, document.createTextNode(copy.idle)));
  if (speech.state === 'complete' && copy.complete) parts.push(el('p', { class: 'muted' }, document.createTextNode(copy.complete)));
  if (speech.state === 'cancelled' && copy.cancelled) parts.push(el('p', { class: 'muted' }, document.createTextNode(copy.cancelled)));
  if (speech.state === 'error' && speech.error?.detail) {
    parts.push(el('p', {}, document.createTextNode(speech.error.detail)));
  }
  if (showsBytes(speech)) parts.push(el('p', { class: 'bytes' }, document.createTextNode(byteText(speech))));
  if (speech.state === 'error' && flow.speech_retry) {
    parts.push(el('button', {
      type: 'button',
      disabled: Boolean(flow.busy) || flow.authoritative === false,
      on: { click: () => {
        if (flow.authoritative === false) return;
        call('flow', { intent: 'retry-speech-download' });
      } },
    }, document.createTextNode(retryWord(copy))));
  }
  if (!parts.length) return null;
  return el('div', { class: 'notice', 'data-download': 'speech' }, ...parts);
}

function thinkingBlock() {
  const flow = state.flow;
  const thinking = flow?.downloads?.thinking;
  // A download nobody asked for isn't something waiting to start.
  if (!thinking || (thinking.state === 'idle' && !flow.thinking_retry)) return null;
  const copy = flow.copy?.downloads || {};
  const parts = [];
  if (copy.thinking) parts.push(el('p', {}, document.createTextNode(copy.thinking)));
  if (thinking.state === 'idle' && copy.idle) parts.push(el('p', { class: 'muted' }, document.createTextNode(copy.idle)));
  if (thinking.state === 'complete' && copy.complete) parts.push(el('p', { class: 'muted' }, document.createTextNode(copy.complete)));
  if (thinking.state === 'cancelled' && copy.cancelled) parts.push(el('p', { class: 'muted' }, document.createTextNode(copy.cancelled)));
  if (thinking.state === 'error' && thinking.error?.detail) {
    parts.push(el('p', {}, document.createTextNode(thinking.error.detail)));
  }
  if (showsBytes(thinking)) parts.push(el('p', { class: 'bytes' }, document.createTextNode(byteText(thinking))));
  if (flow.thinking_retry && ['error', 'cancelled', 'idle'].includes(thinking.state)) {
    parts.push(el('button', {
      type: 'button',
      disabled: Boolean(flow.busy) || flow.authoritative === false,
      on: { click: () => {
        if (flow.authoritative === false) return;
        call('flow', { intent: 'start-thinking-download' });
      } },
    }, document.createTextNode(retryWord(copy))));
  }
  const paintedAttempt = typeof thinking.attempt_id === 'string' ? thinking.attempt_id : '';
  if (flow.thinking_cancel && paintedAttempt.trim()) {
    parts.push(el('button', {
      type: 'button',
      disabled: Boolean(flow.busy) || flow.authoritative === false,
      on: { click: () => {
        if (flow.authoritative === false) return;
        call('flow', { intent: 'cancel-thinking-download', attempt_id: paintedAttempt });
      } },
    }, document.createTextNode(copy.cancel || COPY.cancel)));
  }
  if (!parts.length) return null;
  return el('div', { class: 'notice', 'data-download': 'thinking' }, ...parts);
}

function modelsBlock() {
  const flow = state.flow;
  if (!flow?.models?.showing) return null;
  return el('div', { class: 'notice' },
    el('p', {}, document.createTextNode(flow.models.detail || '')),
    el('button', {
      type: 'button',
      disabled: Boolean(flow.models.pending) || Boolean(flow.busy),
      on: { click: () => call('flow', { intent: 'retry-models' }) },
    }, document.createTextNode(COPY.tryAgain))
  );
}

// The browser was handed the journal's page and never asked the journal for it.
function canOpenJournal() {
  // A failed scheduler query isn't evidence that the journal stopped.
  // The native side verifies the active journal again on every press.
  return display() === 'running' || (state.statusError && state.status?.display === 'running' && !state.pending);
}

function pageNeverOpened() {
  return state.flow?.page_never_opened === true && canOpenJournal();
}

function pageNeverOpenedBlock() {
  if (state.flow?.page_pending) {
    return el('p', { class: 'muted', role: 'status', 'data-notice': 'page-pending' }, t('page.pending'));
  }
  const error = state.flow?.page_error;
  if (!pageNeverOpened() && !error) return null;
  return el('div', { class: 'notice', 'data-notice': error ? 'page-error' : 'page-unopened' },
    error ? failure(t('page.failed'), error) : el('p', {}, COPY.pageUnopened),
    el('button', {
      type: 'button',
      'data-intent': 'open-page-again',
      disabled: Boolean(state.folderBusy || state.flow?.busy),
      on: { click: () => call('flow', { intent: 'open-journal' }) },
    }, COPY.openPageAgain)
  );
}

// Panes are rebuilt on every refresh, so the words are spoken from here: once,
// and when the owner is at this window to hear them.
function announcePageNeverOpened() {
  const text = state.pane === 'home' && pageNeverOpened() ? COPY.pageUnopened : '';
  if (text && !document.hasFocus()) return;
  if ($('announcer').textContent !== text) $('announcer').textContent = text;
}

window.addEventListener('focus', announcePageNeverOpened);

const panes = {
  home() {
    const markBox = el('div');
    renderMarkCard(markBox, state.mark, COPY.confirmedLine, state.markUnavailable);
    const key = display();
    let offer = null;
    if (canOpenJournal()) {
      offer = el('button', {
        type: 'button',
        'data-intent': 'open-journal',
        disabled: Boolean(state.folderBusy || state.flow?.busy || state.flow?.page_dispatching),
        on: { click: () => state.init?.setup_sequence_enabled === true
          ? call('flow', { intent: 'open-journal' }) : openPage('journal') }
      }, COPY.openJournal);
    } else if (key === 'stopped' || key === 'not-running') {
      offer = el('button', { type: 'button', on: { click: () => serviceAction('start') } }, COPY.start);
    } else {
      offer = el('button', { type: 'button', on: { click: () => openPane('run') } }, COPY.runStateLink);
    }
    const continueBtn = state.init?.setup_sequence_enabled === true ? el('button', {
      type: 'button',
      class: 'primary',
      'data-intent': 'continue-solstone',
      disabled: state.flow?.authoritative !== true || Boolean(state.flow?.busy),
      on: { click: () => call('flow', { intent: 'continue-solstone' }) }
    }, COPY.continueInSolstone) : null;
    const downloadBtn = state.flow?.solstone_download ? el('button', {
      type: 'button',
      'data-intent': 'download-solstone',
      on: { click: () => call('flow', { intent: 'download-solstone' }) }
    }, COPY.downloadSolstone) : null;
    const authRetry = state.flow?.authoritative === false ? el('div', { class: 'actions centered' },
      el('button', {
        type: 'button',
        disabled: Boolean(state.flow?.busy),
        'data-focus-key': 'retry-state',
        on: { click: () => call('flow', { intent: 'retry-state' }) },
      }, COPY.tryAgain)
    ) : null;
    return [
      el('h1', {}, COPY.homeTitle),
      markBox,
      statusLine(),
      message(),
      authRetry,
      flowError(),
      pageNeverOpenedBlock(),
      el('p', { class: 'muted' }, COPY.homeLine),
      el('div', { class: 'actions' }, continueBtn, downloadBtn, offer),
      speechBlock(),
      thinkingBlock(),
      state.init?.setup_sequence_enabled === true ? modelsBlock() :
        state.modelsMissing ? el('div', { class: 'notice' },
          el('p', {}, COPY.modelsMissing),
          el('button', { type: 'button', disabled: state.downloadingModels, on: { click: downloadModels } }, COPY.tryAgain)) : null,
    ];
  },

  journal() {
    const journalPath = state.status?.service?.journal ?? '';
    const allowed = canChangeJournal();
    const lockedByContinuation = continuationLocked();
    const lockedByUnreadable = !lockedByContinuation && continuationUnreadable();
    const handoffID = dismissibleHandoffID();
    const refusal = handoffID && state.dismissHandoffError;
    const newConfirm = state.folders?.new_journal_confirm ?? (journalPath ? {
      title: COPY.locationCopy.startNewJournalConfirmTitle,
      body: COPY.locationCopy.startNewJournalConfirm(journalPath),
      hosted: false,
    } : null);
    const others = Array.isArray(state.folders?.other_journals) ? state.folders.other_journals : [];
    const lockNoteId = (lockedByContinuation || lockedByUnreadable) && (journalPath || others.length > 0)
      ? 'folder-change-lock-note'
      : null;
    const lockNote = lockNoteId
      ? el('p', {
          id: lockNoteId,
          class: (refusal || lockedByUnreadable) ? 'error' : 'muted',
          role: (refusal || lockedByUnreadable) ? 'alert' : null,
          'data-folder-lock': lockedByUnreadable ? 'continuation_unreadable' : 'continuation',
        }, document.createTextNode(
          lockedByUnreadable
            ? COPY.locationCopy.continuationUnreadable
            : (refusal?.message ?? (handoffID ? COPY.locationCopy.handoffChoice : COPY.locationCopy.continuationLock))
        ))
      : null;
    const skip = handoffID && !refusal?.claimed ? el('div', { class: 'actions tight' },
      el('button', {
        type: 'button',
        id: 'dismiss-handoff',
        disabled: handoffBusy(),
        'aria-describedby': lockNoteId,
        on: { click: () => dismissHandoff(handoffID, journalPath) },
      }, COPY.locationCopy.dismissHandoff))
      : null;
    const showFolderError = Boolean(state.folderError)
      && !(lockedByContinuation && state.folderError === COPY.locationCopy.continuationLock)
      && !(lockedByUnreadable && state.folderError === COPY.locationCopy.continuationUnreadable);
    return [
      el('h1', {}, COPY.panes.journal),
      message(),
      info(COPY.location, journalPath),
      el('div', { class: 'actions tight' },
        el('button', {
          type: 'button',
          disabled: !journalPath,
          on: {
            click: () => {
              if (!journalPath) return;
              state.folderError = null;
              call('open', { target: 'folder', path: journalPath }).catch(error => {
                state.folderError = error?.message || COPY.locationCopy.shellOpenFailed;
                render();
              });
            }
          }
        }, COPY.showInExplorer)),
      info(COPY.diskUsed, state.diskBytes == null ? COPY.unknown : formatBytes(state.diskBytes)),
      journalPath && journalPinRecovery(journalPath),
      journalPath && el('section', { class: 'another-journal' },
        lockNote,
        skip,
        el('button', {
          type: 'button',
          id: 'start-new-journal',
          disabled: !allowed,
          'aria-describedby': lockNoteId,
          on: {
            click: () => {
              state.folderError = null;
              state.switchConfirmPath = null;
              state.confirmNewJournal = !state.confirmNewJournal;
              render();
            }
          }
        }, document.createTextNode(COPY.locationCopy.startNewJournal)),
        el('p', { class: 'muted another-journal-help' }, document.createTextNode(COPY.locationCopy.startNewJournalHelp)),
        state.confirmNewJournal && newConfirm ? el('div', { class: 'confirm', role: 'alertdialog', 'data-confirm': 'start-new' },
          el('h2', {}, document.createTextNode(newConfirm.title)),
          ...renderParagraphs(newConfirm.body),
          el('div', { class: 'actions' },
            el('button', {
              type: 'button',
              disabled: state.folderBusy,
              on: {
                click: () => {
                  state.confirmNewJournal = false;
                  render();
                }
              }
            }, document.createTextNode(COPY.cancel)),
            el('button', {
              type: 'button',
              class: 'primary',
              disabled: !allowed,
              'aria-describedby': lockNoteId,
              'data-confirm-action': 'start-new',
              on: { click: () => startNewJournalAction() }
            }, document.createTextNode(COPY.locationCopy.startNewJournal)))) : null,
        showFolderError ? el('p', { class: 'error', role: 'alert' }, document.createTextNode(state.folderError)) : null
      ),
      others.length > 0 ? el('section', { class: 'other-journals-section' },
        el('h2', {}, document.createTextNode(COPY.locationCopy.otherJournals)),
        !journalPath ? lockNote : null,
        !journalPath ? skip : null,
        !journalPath && showFolderError ? el('p', { class: 'error', role: 'alert' }, document.createTextNode(state.folderError)) : null,
        el('ul', { class: 'other-journals' }, ...others.map(entry => {
          const confirming = state.switchConfirmPath === entry.path;
          return el('li', { 'data-journal-path': entry.path },
            el('div', { class: 'other-journal-row' },
              el('div', { class: 'value' }, document.createTextNode(entry.path)),
              el('button', {
                type: 'button',
                'data-switch-journal': entry.path,
                disabled: !allowed,
                'aria-describedby': lockNoteId,
                on: {
                  click: () => {
                    state.folderError = null;
                    state.confirmNewJournal = false;
                    state.switchConfirmPath = confirming ? null : entry.path;
                    render();
                  }
                }
              }, document.createTextNode(COPY.locationCopy.switchToJournal))),
            confirming ? el('div', { class: 'confirm', role: 'alertdialog', 'data-confirm': 'switch-journal' },
              el('h2', {}, document.createTextNode(entry.confirm_title || COPY.locationCopy.switchConfirmTitle(entry.path))),
              ...renderParagraphs(entry.confirm_body || COPY.locationCopy.switchConfirm(journalPath)),
              el('div', { class: 'actions' },
                el('button', {
                  type: 'button',
                  disabled: state.folderBusy,
                  on: {
                    click: () => {
                      state.switchConfirmPath = null;
                      render();
                    }
                  }
                }, document.createTextNode(COPY.cancel)),
                el('button', {
                  type: 'button',
                  class: 'primary',
                  disabled: !allowed,
                  'aria-describedby': lockNoteId,
                  'data-confirm-action': 'switch',
                  on: { click: () => switchJournalAction(entry.path, false) }
                }, document.createTextNode(COPY.locationCopy.switchButton)))) : null
          );
        }))
      ) : null,
    ];
  },

  run() {
    const busy = Boolean(state.pending);
    const key = display();
    const about = state.status?.about || state.init.about;
    return [
      el('h1', {}, COPY.panes.run),
      statusLine(),
      state.stopNotice,
      message(),
      flowError(),
      el('div', { class: 'actions spaced' },
        el('button', { type: 'button', disabled: busy, on: { click: () => serviceAction('start') } }, COPY.start),
        el('button', { type: 'button', disabled: busy, on: { click: () => serviceAction('stop') } }, COPY.stop),
        el('button', { type: 'button', disabled: busy, on: { click: () => serviceAction('restart') } }, COPY.restart)),
      info(COPY.health, COPY.display[key] ?? COPY.unknown),
      el('pre', { class: 'about-block' }, about),
      el('button', { type: 'button', on: { click: async (event) => {
        const button = event.currentTarget;
        if (await copyText(about)) button.textContent = COPY.copiedAbout;
        else { state.message = COPY.copyAboutFailed; render(); }
      } } }, COPY.copyAbout),
    ];
  },

  devices() {
    return renderDevices();
  },

  backup() {
    return [
      el('h1', {}, COPY.backupTitle),
      el('p', { class: 'muted' }, COPY.backupLine),
      message(),
      el('div', { class: 'actions' },
        el('button', { type: 'button', on: { click: () => openPage('backup') } }, COPY.openBackup)),
    ];
  },

  startup() {
    const on = state.status?.service?.starts_at_sign_in ?? true;
    const toggle = el('input', { type: 'checkbox', checked: on, disabled: Boolean(state.pending || signInChange) });
    toggle.addEventListener('change', async () => {
      toggle.disabled = true;
      const change = { epoch: state.journalEpoch };
      signInChange = change;
      const current = () => signInChange === change && change.epoch === state.journalEpoch;
      try {
        const next = await call('signIn', { on: toggle.checked });
        if (current()) applyStatus(next);
      } catch (error) {
        if (current()) state.message = error.message;
      } finally {
        if (current()) {
          signInChange = null;
          render();
        }
      }
    });
    return [
      el('h1', {}, COPY.startupTitle),
      el('label', { class: 'switch' }, toggle, COPY.startAtSignIn),
      message(),
    ];
  },

  updates() {
    return renderUpdates();
  },
};

function setModelsMissing(missing) {
  state.modelsMissing = missing;
  try {
    if (missing) localStorage.setItem('modelsMissing', '1'); else localStorage.removeItem('modelsMissing');
  } catch { /* the notice still shows for this run */ }
}

async function downloadModels() {
  state.downloadingModels = true;
  render();
  try {
    await call('installModels');
    setModelsMissing(false);
    state.message = null;
  } catch (error) {
    state.message = error.message;
  }
  state.downloadingModels = false;
  render();
}

// --- devices and pairing --------------------------------------------------

// The device list, and whether the journal is open to devices on the
// network, read together each time the pane opens.
async function loadDevices() {
  const epoch = state.journalEpoch;
  state.devicesError = null;
  state.removing = null;
  const [devices, network] = await Promise.allSettled([
    call('convey', { method: 'GET', path: '/app/network/api/devices', port: port() }),
    call('convey', { method: 'GET', path: '/app/network/api/local-network', port: port() }),
  ]);
  if (epoch !== state.journalEpoch) return;
  if (devices.status === 'fulfilled') {
    state.devices = Array.isArray(devices.value?.devices) ? devices.value.devices : [];
  } else {
    state.devices = null;
    state.devicesError = COPY.devicesLoadFailed;
  }
  state.network = network.status === 'fulfilled' ? network.value : null;
  state.networkLoadFailed = network.status !== 'fulfilled';
  if (state.network?.open === true && state.network?.listening_on === 'local_network' && state.network?.bind_failed !== true) {
    state.networkError = null;
  }
  render();
}

function isPeerJournal(device) {
  return String(device.role ?? '').trim().toLowerCase() === 'peer';
}

function deviceName(device) {
  if (isPeerJournal(device)) return t('devices.peer');
  const name = [device.display_label, device.device_label]
    .map(value => String(value ?? '').trim()).find(Boolean);
  return name || COPY.unnamedDevice;
}

// The journal writes these as UTC timestamps; a number is seconds.
function deviceTime(value) {
  if (value == null || value === '') return null;
  const time = typeof value === 'number' ? value * 1000 : Date.parse(String(value).trim());
  return Number.isFinite(time) ? new Date(time) : null;
}

function deviceDetail(device) {
  const paired = deviceTime(device.paired_at);
  const args = {};
  let key;
  if (device.last_seen_at == null) key = 'never.connected';
  else {
    const seen = deviceTime(device.last_seen_at);
    if (!seen) key = 'last.seen.unknown';
    else if (Date.now() - seen.getTime() < 60000) key = 'last.seen.just.now';
    else {
      key = 'last.seen';
      args.relative = relative(seen.getTime() / 1000);
    }
  }
  if (paired) {
    args.date = paired.toLocaleDateString(formatLocale, { month: 'short', day: 'numeric', year: 'numeric' });
    key += '.paired';
  }
  return t(key, args);
}

// Devices that have connected first, as the Mac app lists them.
function sortedDevices(devices) {
  return [...devices].sort((left, right) => {
    const leftNever = left.last_seen_at == null;
    const rightNever = right.last_seen_at == null;
    if (leftNever !== rightNever) return leftNever ? 1 : -1;
    return String(left.fingerprint).localeCompare(String(right.fingerprint));
  });
}

function deviceRow(device) {
  const name = deviceName(device);
  const detail = deviceDetail(device);
  const asking = state.removing?.fingerprint === device.fingerprint;
  const busy = asking && state.removing.busy;
  const row = el('li', { class: device.last_seen_at == null ? 'never' : null },
    el('div', { class: 'device-line' },
      el('div', {}, el('div', { class: 'device-name' }, name), el('div', { class: 'faint' }, detail)),
      asking ? null : el('button', { type: 'button', on: { click: () => {
        state.removing = { fingerprint: device.fingerprint, busy: false, error: null };
        render();
      } } }, COPY.remove)));
  if (asking) {
    row.append(el('div', { class: 'confirm', role: 'alertdialog', 'aria-label': COPY.removeTitle(name) },
      el('h2', {}, COPY.removeTitle(name)),
      el('p', { class: 'muted' }, COPY.removeBody(name)),
      state.removing.error ? el('p', { class: 'error', role: 'alert' }, state.removing.error) : null,
      el('div', { class: 'actions tight' },
        el('button', { type: 'button', class: 'danger', disabled: busy, on: { click: () => removeDevice(device) } }, COPY.remove),
        el('button', { type: 'button', disabled: busy, on: { click: () => { state.removing = null; render(); } } }, COPY.cancel))));
  }
  return row;
}

async function removeDevice(device) {
  state.removing = { fingerprint: device.fingerprint, busy: true, error: null };
  render();
  try {
    await call('convey', { method: 'POST', path: '/app/network/unpair', port: port(),
      body: { fingerprint: device.fingerprint } });
  } catch (error) {
    // Already gone is what the owner asked for.
    if (error.code !== 'paired_device_not_found') {
      state.removing = { fingerprint: device.fingerprint, busy: false, error: COPY.removeFailed };
      render();
      return;
    }
  }
  await loadDevices();
}

function networkSection() {
  const network = state.network;
  const bindFailed = network?.bind_failed === true;
  // Shown where it is a choice, as on the journal's own page, or when binding failed.
  if (!network || !(network.windows_asks === true || network.open === false || bindFailed)) return null;
  const n = COPY.network;
  const windows = network.windows_asks === true;
  let title = n.notReachable;
  let note = '';
  if (network.listening_on === 'local_network') {
    title = n.open;
    // Agents is what holds it open only when the owner's own choice is closed.
    let explanation = 'network.open.direct';
    if (network.agents_on_network === true) {
      explanation = network.source === 'agents_on_network' ? 'network.open.until' : 'network.open.agents';
    }
    note = t(windows ? explanation + '.windows' : explanation);
  } else if (network.listening_on === 'this_pc') {
    title = n.closed;
    note = t(windows ? 'network.closed.help.windows' : 'network.closed.help');
  }
  const canClose = network.open === true && !bindFailed;
  if (!canClose) state.confirmClose = false;
  const section = el('section', { class: 'network' }, el('h2', {}, title), note ? el('p', { class: 'muted' }, note) : null);
  if (state.confirmClose && canClose) {
    section.append(el('div', { class: 'confirm', role: 'alertdialog', 'aria-label': n.closeConfirm },
      el('p', {}, n.closeConfirm),
      el('div', { class: 'actions tight' },
        el('button', { type: 'button', class: 'danger', disabled: state.networkBusy, on: { click: () => setNetwork(false) } }, n.closeCta),
        el('button', { type: 'button', disabled: state.networkBusy, on: { click: () => { state.confirmClose = false; render(); } } }, COPY.cancel))));
  } else if (network.agents_on_network !== true || bindFailed) {
    // Agents on your network keeps the journal open while bound; closing is turned off in agents.
    // When binding failed, keep opening directly retryable.
    section.append(el('div', { class: 'actions tight' },
      el('button', { type: 'button', disabled: state.networkBusy, on: { click: () => {
        if (canClose) { state.confirmClose = true; render(); } else setNetwork(true);
      } } }, canClose ? n.closeCta : n.openCta)));
  }
  if (state.networkError) section.append(el('p', { class: 'error', role: 'alert' }, state.networkError));
  return section;
}

async function setNetwork(open) {
  state.networkBusy = true;
  state.networkError = null;
  render(true);
  let changed = true;
  try {
    await call('convey', { method: 'POST', path: `/app/network/local-network/${open ? 'open' : 'close'}`, port: port() });
  } catch {
    state.networkError = COPY.network.failed;
    changed = false;
  }
  state.networkBusy = false;
  state.confirmClose = false;
  try {
    state.network = await call('convey', { method: 'GET', path: '/app/network/api/local-network', port: port() });
    state.networkLoadFailed = false;
  } catch {
    if (changed) {
      state.network = null;
      state.networkLoadFailed = true;
    }
  }
  render(true);
  return changed;
}

function renderDevices() {
  const body = [el('h1', {}, COPY.devicesTitle)];
  if (display() !== 'running') {
    body.push(el('h2', {}, COPY.devicesNotRunningTitle), el('p', { class: 'muted' }, COPY.devicesNotRunningBody), message());
    return body;
  }
  if (pairing.phase) return [...body, message(), pairingPanel()];
  if (state.devicesError) {
    body.push(el('p', { class: 'error', role: 'alert' }, state.devicesError),
      el('button', { type: 'button', on: { click: loadDevices } }, COPY.tryAgain),
      message());
    return body;
  }
  if (state.devices == null) {
    body.push(el('p', { class: 'muted' }, COPY.devicesLoading), message());
    return body;
  }
  const yours = sortedDevices(state.devices.filter(device => !isPeerJournal(device)));
  const peers = sortedDevices(state.devices.filter(isPeerJournal));
  if (state.devices.length === 0) {
    body.push(el('h2', {}, COPY.devicesEmptyTitle), el('p', { class: 'muted' }, COPY.devicesEmptyBody));
  }
  for (const [title, rows] of [[COPY.yourDevices, yours], [COPY.peerJournals, peers]]) {
    if (rows.length) body.push(el('h2', {}, title), el('ul', { class: 'devices' }, rows.map(deviceRow)));
  }
  body.push(
    message(),
    el('div', { class: 'actions' },
      el('button', { type: 'button', class: 'primary', on: { click: () => openPairing('device') } }, COPY.addDevice),
      el('button', { type: 'button', 'data-pairing': 'this-pc', on: { click: () => openPairing('this-pc') } }, COPY.pairThisPc)),
    state.networkLoadFailed
      ? el('section', { class: 'network' },
          el('p', { class: 'error', role: 'alert' }, COPY.network.loadFailed),
          el('div', { class: 'actions tight' },
            el('button', { type: 'button', on: { click: loadDevices } }, COPY.tryAgain)))
      : networkSection());
  return body;
}

// --- a pairing link ---------------------------------------------------------

// One link at a time. `phase` is null while no link is open; `generation`
// retires the answers to a link the owner has moved past.
const pairing = { generation: 0, kind: null, phase: null, link: null, nonce: null, deadline: 0, copied: false,
  relay: false, device: null, unpair: null, error: null };
let pairingTimer = null;

function stopPairingTimer() {
  if (pairingTimer !== null) clearInterval(pairingTimer);
  pairingTimer = null;
}

function closePairing() {
  stopPairingTimer();
  pairing.generation += 1;
  Object.assign(pairing, { kind: null, phase: null, link: null, nonce: null, copied: false,
    relay: false, device: null, unpair: null, error: null });
}

function remainingSeconds() {
  return Math.max(0, Math.ceil((pairing.deadline - Date.now()) / 1000));
}

async function openPairing(kind) {
  stopPairingTimer();
  const generation = ++pairing.generation;
  Object.assign(pairing, { kind, phase: 'opening', link: null, nonce: null, copied: false,
    relay: false, device: null, unpair: null, error: null });
  render(true);
  let material;
  try {
    material = await call('convey', { method: 'POST', path: '/app/network/pair-start', port: port(),
      body: kind === 'this-pc' ? { same_machine: true } : {} });
  } catch (error) {
    if (generation !== pairing.generation) return;
    pairing.phase = error.code === 'local_network_closed' ? 'network-closed' : 'failed';
    pairing.error = typeof error?.message === 'string' && error.message.trim() ? error.message.trim() : null;
    render(true);
    return;
  }
  if (generation !== pairing.generation) return;
  if (!material || typeof material.pair_link !== 'string' || !material.pair_link ||
      typeof material.nonce !== 'string' || !material.nonce || !(material.expires_in > 0)) {
    pairing.phase = 'failed';
    pairing.error = null;
    render(true);
    return;
  }
  Object.assign(pairing, { phase: 'open', link: material.pair_link, nonce: material.nonce,
    deadline: Date.now() + material.expires_in * 1000, relay: material.relay === true });
  render(true);
  // The link for this PC is copied at once: the solstone app is where it goes.
  if (kind === 'this-pc') {
    pairing.copied = await copyText(material.pair_link);
    if (generation !== pairing.generation) return;
    render(true);
  }
  let tick = 0;
  pairingTimer = setInterval(async () => {
    if (generation !== pairing.generation || pairing.phase !== 'open') return;
    const remaining = remainingSeconds();
    if (remaining <= 0) {
      stopPairingTimer();
      pairing.phase = 'expired';
      render(true);
      return;
    }
    const countdown = $('pairing-countdown');
    if (countdown) countdown.textContent = COPY.countdown(remaining);
    tick += 1;
    if (tick % 2 !== 0) return;
    try {
      const status = await call('pairingStatus', { nonce: pairing.nonce, port: port() });
      if (generation !== pairing.generation || pairing.phase !== 'open') return;
      // The other device used the link. It asks its owner to confirm this
      // journal's mark before it sends anything, so the mark stays on screen.
      if (status?.used) {
        stopPairingTimer();
        Object.assign(pairing, { phase: 'paired', link: null, nonce: null, device: pairedDevice(status) });
        render(true);
        await loadDevices();
      }
    } catch { /* the next tick asks again */ }
  }, 1000);
}

// The device a used link added, when the journal still holds it.
function pairedDevice(status) {
  const device = status.device;
  if (!device || typeof device.cid !== 'string' || !device.cid) return null;
  return { cid: device.cid, label: typeof device.display_label === 'string' ? device.display_label.trim() : '' };
}

async function unpairPairedDevice() {
  const generation = pairing.generation;
  pairing.unpair = 'busy';
  render(true);
  let removed = true;
  try {
    await call('convey', { method: 'POST', path: '/app/network/unpair', port: port(),
      body: { fingerprint: pairing.device.cid } });
  } catch (error) {
    // Already gone is what the owner asked for.
    removed = error.code === 'paired_device_not_found';
  }
  if (generation !== pairing.generation) return;
  pairing.unpair = removed ? 'removed' : 'failed';
  render(true);
  if (removed) await loadDevices();
}

function pairedPanel(panel, markBox) {
  const removed = pairing.unpair === 'removed';
  const label = pairing.device?.label;
  let note = COPY.pairedNote;
  if (pairing.kind === 'this-pc') note = COPY.pairedNoteThisPc;
  else if (pairing.relay) note = COPY.pairedNoteAnywhere;
  put(panel,
    removed ? null : el('h2', { tabindex: '-1' }, label ? COPY.pairedHeading(label) : COPY.pairedHeadingUnnamed),
    markBox,
    removed ? null : el('p', { class: 'muted', 'data-pairing': 'paired-note' }, note),
    removed ? el('p', { role: 'status', 'data-pairing': 'unpaired' }, COPY.pairedRemoved) : null,
    pairing.unpair === 'failed' ? el('p', { class: 'error', role: 'alert' }, COPY.pairedRemoveFailed) : null,
    el('div', { class: 'pair-actions' },
      el('button', { type: 'button', class: 'primary', on: { click: () => { closePairing(); loadDevices(); } } }, COPY.pairedDone),
      pairing.device && !removed
        ? el('button', { type: 'button', class: 'danger', 'data-pairing': 'unpair', disabled: pairing.unpair === 'busy',
          on: { click: unpairPairedDevice } }, COPY.pairedUnpair)
        : null));
  return panel;
}

// The journal's own QR code maker, drawn as shapes rather than markup.
function qrCode(link) {
  const make = (prefix, payload) => {
    const qr = window.qrcode(0, 'M');
    qr.addData(prefix, 'Byte');
    if (payload) qr.addData(payload, 'Alphanumeric');
    qr.make();
    return qr;
  };
  const split = link.indexOf('#');
  let qr;
  try {
    qr = split >= 0 ? make(link.slice(0, split + 1), link.slice(split + 1)) : make(link, '');
  } catch {
    qr = make(link, '');
  }
  const count = qr.getModuleCount();
  const margin = 2;
  let d = '';
  for (let row = 0; row < count; row += 1) {
    for (let column = 0; column < count; column += 1) {
      if (qr.isDark(row, column)) d += `M${column + margin},${row + margin}h1v1h-1z`;
    }
  }
  const svgNs = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(svgNs, 'svg');
  const side = count + margin * 2;
  svg.setAttribute('viewBox', `0 0 ${side} ${side}`);
  svg.setAttribute('shape-rendering', 'crispEdges');
  const plate = document.createElementNS(svgNs, 'rect');
  plate.setAttribute('width', side);
  plate.setAttribute('height', side);
  plate.setAttribute('fill', '#ffffff');
  const modules = document.createElementNS(svgNs, 'path');
  modules.setAttribute('d', d);
  modules.setAttribute('fill', '#000000');
  svg.append(plate, modules);
  return el('div', { class: 'qr', role: 'img', 'aria-label': COPY.pairingCode }, svg);
}

function pairingPanel() {
  const panel = el('section', { class: 'pairing' });
  const thisPc = pairing.kind === 'this-pc';
  // This journal's mark, the whole time a link is open: the device being
  // added shows the same mark and asks its owner to confirm it. With no link
  // there is nothing to confirm, so no mark.
  const markBox = el('div');
  renderMarkCard(markBox, state.mark, COPY.confirmedLine, state.markUnavailable);
  const closeButton = el('button', { type: 'button', on: { click: () => { closePairing(); loadDevices(); } } }, COPY.close);
  if (pairing.phase === 'paired') return pairedPanel(panel, markBox);
  put(panel, el('h2', { tabindex: '-1' }, thisPc ? COPY.pairThisPc : COPY.addDevice));
  if (pairing.phase === 'opening') {
    put(panel, markBox, el('p', { class: 'muted' }, COPY.pairingOpening));
  } else if (pairing.phase === 'open') {
    const copiedNote = el('span', { class: 'faint', 'aria-live': 'polite' }, pairing.copied ? COPY.copied : '');
    closeButton.classList.add('end');
    put(panel,
      el('p', { class: 'muted' }, thisPc ? (pairing.copied ? COPY.pairingThisPc : COPY.pairingThisPcCopy) : COPY.pairingInstructions),
      el('div', { class: 'pair-show' }, thisPc ? null : qrCode(pairing.link), markBox),
      el('p', { class: 'pair-link' }, pairing.link),
      el('div', { class: 'pair-actions' },
        el('button', { type: 'button', on: { click: async () => {
          pairing.copied = await copyText(pairing.link);
          copiedNote.textContent = pairing.copied ? COPY.copied : '';
        } } }, COPY.copyLink),
        copiedNote,
        el('span', { class: 'muted', id: 'pairing-countdown' }, COPY.countdown(remainingSeconds())),
        closeButton));
    return panel;
  } else if (pairing.phase === 'expired') {
    put(panel,
      el('h2', {}, COPY.linkExpiredTitle),
      el('p', { class: 'muted' }, COPY.linkExpiredBody),
      el('div', { class: 'actions tight' },
        el('button', { type: 'button', class: 'primary', on: { click: () => openPairing(pairing.kind) } }, COPY.openFreshLink)));
  } else if (pairing.phase === 'network-closed') {
    const bindFailed = state.network?.bind_failed === true;
    put(panel,
      el('p', {}, bindFailed ? COPY.network.notReachable : COPY.pairingClosed),
      state.networkError ? el('p', { class: 'error', role: 'alert' }, state.networkError) : null,
      el('div', { class: 'actions tight' },
        el('button', { type: 'button', class: 'primary', disabled: state.networkBusy, on: { click: async () => {
          if (await setNetwork(true)) openPairing('device');
        } } }, COPY.network.openCta),
        el('button', { type: 'button', on: { click: () => openPage('devices') } }, COPY.relaySetup),
        bindFailed ? null : el('button', { type: 'button', on: { click: () => openPairing('this-pc') } }, COPY.pairThisPc)));
  } else {
    put(panel,
      el('h2', {}, COPY.pairingFailedTitle),
      pairing.error
        ? el('details', { class: 'detail' },
            el('summary', {}, COPY.whatHappened),
            el('p', {}, pairing.error))
        : null,
      el('div', { class: 'actions tight' },
        el('button', { type: 'button', on: { click: () => openPairing(pairing.kind) } }, COPY.tryAgain)));
  }
  put(panel, el('div', { class: 'actions' }, closeButton));
  return panel;
}

async function copyText(text) {
  try {
    if (navigator.clipboard?.writeText) {
      // A clipboard the window can't reach may never answer; don't wait on it.
      const copied = await Promise.race([
        navigator.clipboard.writeText(text).then(() => true),
        new Promise(resolve => setTimeout(() => resolve(false), 2000)),
      ]);
      if (copied) return true;
    }
  } catch { /* fall back to a selection copy */ }
  const area = el('textarea');
  area.value = text;
  document.body.append(area);
  area.select();
  try {
    return document.execCommand('copy');
  } catch {
    return false;
  } finally {
    area.remove();
  }
}

function formatBytes(bytes) {
  const units = ['size.bytes', 'size.kb', 'size.mb', 'size.gb', 'size.tb'];
  let value = bytes;
  let unit = 0;
  while (value >= 1000 && unit < units.length - 1) {
    value /= 1000;
    unit += 1;
  }
  if (unit === 0) return t('size.bytes', { quantity: value });
  const digits = value < 10 ? 1 : 0;
  const formatted = new Intl.NumberFormat(locale, { numberingSystem: 'latn', useGrouping: false,
    minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value);
  return t(units[unit], { value: formatted });
}

function relative(seconds) {
  const elapsed = Date.now() / 1000 - seconds;
  if (elapsed < 60) return COPY.updates.justNow;
  const format = new Intl.RelativeTimeFormat(formatLocale, { numeric: 'auto' });
  for (const [unit, size] of [['day', 86400], ['hour', 3600], ['minute', 60]]) {
    if (elapsed >= size) return format.format(-Math.floor(elapsed / size), unit);
  }
  return COPY.updates.justNow;
}

function renderUpdates() {
  const u = COPY.updates;
  const view = state.update;
  const body = [el('h1', {}, COPY.panes.updates), message()];
  if (!view) {
    if (state.updateActionError) {
      body.push(el('p', { class: 'error', role: 'alert' }, state.updateActionError));
    }
    return body;
  }

  const action = (label, act, primary) => el('button', {
    type: 'button', class: primary ? 'primary' : null,
    on: {
      click: () => {
        state.startupFailure = null;
        const hadError = Boolean(state.updateActionError);
        state.updateActionError = null;
        if (hadError && state.pane === 'updates') render();
        call('update', { action: act }).catch(error => {
          state.updateActionError = error?.message || u.actionFailed;
          if (state.pane === 'updates') render();
        });
      }
    },
  }, label);

  // 1. Installed version
  body.push(el('h2', {}, u.header(view.current ?? state.init?.app_version ?? '')));
  if (state.updateActionError) {
    body.push(el('p', { class: 'error', role: 'alert' }, state.updateActionError));
  }

  if (view.restore_error) {
    body.push(el('div', { class: 'notice' },
      failure(t('updates.restore.failed'), view.restore_error),
      el('button', { type: 'button', on: { click: () => openPane('run') } }, COPY.panes.run)));
  }

  // 2. Last completed check line in every phase including unavailable when last_checked_at is set
  if (view.last_checked_at || view.phase !== 'unavailable') {
    const checked = view.last_checked_at
      ? u.lastChecked(relative(view.last_checked_at))
      : u.neverChecked;
    body.push(el('p', { class: 'muted' }, checked));
  }
  if (view.up_to_date) {
    body.push(el('p', { class: 'muted' }, u.upToDate));
  }

  // 3. Status, progress, actions by phase
  switch (view.phase) {
    case 'unavailable':
      body.push(el('h2', {}, u.unavailableTitle), el('p', { class: 'muted' }, u.unavailableSubtitle));
      break;

    case 'checking':
      if (view.downloaded_version) {
        body.push(el('p', {}, u.checkingWithDownloaded(view.downloaded_version)));
      } else {
        body.push(el('p', {}, u.checking));
      }
      break;

    case 'available': {
      const target = view.target_version ?? '';
      body.push(el('h2', {}, u.availableTitle(target)));
      if (view.downloaded_version && view.downloaded_version !== target) {
        body.push(el('p', { class: 'muted' }, u.downloadingRetainsDownloaded(view.downloaded_version)));
      }
      if (view.auto_download && !view.deferral) {
        body.push(el('p', { class: 'muted' }, u.availableSubtitle));
      } else if (view.deferral) {
        body.push(el('p', { class: 'muted' }, u.deferral[view.deferral] || u.deferral.unknown));
      }
      const actions = [
        action(u.download, 'download', true),
        action(view.last_checked_at ? u.checkAgain : u.checkNow, 'check', false),
      ];
      if (view.downloaded_version && view.next_start) {
        actions.push(action(u.install, 'install', false));
      }
      body.push(el('div', { class: 'actions' }, ...actions));
      break;
    }

    case 'downloading': {
      const target = view.target_version ?? '';
      body.push(el('h2', {}, u.downloadingTitle(target)));
      if (view.downloaded_version && view.downloaded_version !== target) {
        body.push(el('p', { class: 'muted' }, u.downloadingRetainsDownloaded(view.downloaded_version)));
      }
      const pct = view.percent ?? 0;
      body.push(el('progress', {
        'aria-label': u.downloadingTitle(target),
        'aria-valuemin': '0',
        'aria-valuemax': '100',
        'aria-valuenow': String(pct),
        max: 100,
        value: pct,
      }));
      break;
    }

    case 'ready':
      body.push(el('h2', {}, u.readyTitle(view.downloaded_version ?? '')));
      body.push(el('div', { class: 'actions' },
        action(u.install, 'install', true),
        action(view.last_checked_at ? u.checkAgain : u.checkNow, 'check', false),
      ));
      break;

    case 'installing':
      body.push(el('h2', {}, u.installingTitle(view.downloaded_version ?? '')));
      body.push(el('p', { class: 'muted' }, u.installingSubtitle));
      break;

    case 'failed': {
      if (view.failure === 'stop' || view.failure === 'install') {
        const retained = view.downloaded_version && view.next_start;
        const stopped = view.failure === 'stop';
        const verdict = stopped ? u.failureStopBody : u.failureInstallBody;
        body.push(el('h2', {}, stopped ? u.failureStopTitle : u.failureInstallTitle),
          ...failure(retained ? verdict : u.failureInstallMissing, view.detail).filter(Boolean));
        body.push(el('div', { class: 'actions' }, retained ? action(u.install, 'install', true) : action(u.checkAgain, 'check', true)));
      } else if (view.failure === 'download') {
        body.push(el('h2', {}, u.failureDownloadTitle));
        const bodyMsg = view.downloaded_version
          ? t('updates.failure.download.retained.body', { downloaded: view.downloaded_version })
          : u.failureDownloadBody;
        body.push(el('p', { class: 'muted' }, bodyMsg));
        const actions = [action(u.retryDownload, 'download', true)];
        if (view.downloaded_version && view.next_start) {
          actions.push(action(u.install, 'install', false));
        }
        body.push(el('div', { class: 'actions' }, ...actions));
      } else {
        body.push(el('h2', {}, u.failureCheckTitle));
        const bodyMsg = view.downloaded_version
          ? t('updates.failure.check.retained.body')
          : u.failureCheckBody;
        body.push(el('p', { class: 'muted' }, bodyMsg));
        const actions = [action(u.retryCheck, 'check', true)];
        if (view.downloaded_version && view.next_start) {
          actions.push(action(u.install, 'install', false));
        }
        body.push(el('div', { class: 'actions' }, ...actions));
      }
      break;
    }

    default: // idle
      if (view.downloaded_version && view.next_start) {
        body.push(el('h2', {}, u.readyTitle(view.downloaded_version)));
        body.push(el('div', { class: 'actions' },
          action(u.install, 'install', true),
          action(view.last_checked_at ? u.checkAgain : u.checkNow, 'check', false)
        ));
      } else {
        body.push(el('div', { class: 'actions' }, action(view.last_checked_at ? u.checkAgain : u.checkNow, 'check')));
      }
      break;
  }

  const prefs = (changes) => {
    state.updateActionError = null;
    return call('update', { action: 'prefs',
      auto_check: view.auto_check, auto_download: view.auto_download, interval: view.interval, ...changes })
      .then(next => { state.update = next; render(); })
      .catch(error => {
        state.updateActionError = error?.message || u.actionFailed;
        if (state.pane === 'updates') render();
      });
  };
  const autoCheck = el('input', { type: 'checkbox', checked: view.auto_check });
  autoCheck.addEventListener('change', () => prefs({ auto_check: autoCheck.checked }));
  const autoDownload = el('input', { type: 'checkbox', checked: view.auto_download });
  autoDownload.addEventListener('change', () => prefs({ auto_download: autoDownload.checked }));
  const interval = el('select', { 'aria-label': u.howOften },
    ['day', 'week', 'month'].map(value => el('option', { value, selected: view.interval === value }, u[value])));
  interval.addEventListener('change', () => prefs({ interval: interval.value }));
  body.push(
    el('h2', { class: 'section' }, u.automatic),
    el('label', { class: 'switch' }, autoCheck, u.autoCheck),
    el('label', { class: 'switch' }, autoDownload, u.autoDownload),
    el('div', { class: 'row pick' }, el('span', {}, u.howOften), interval),
    el('p', { class: 'faint' }, u.privacy),
  );
  return body;
}

listeners.update.push(({ view }) => {
  state.update = view;
  state.updateActionError = null;
  if (state.pane === 'updates') render();
  if (view.phase === 'failed' && view.detail) {
    statusRead = null;
    refreshStatus();
  }
});

listeners.shown.push(async () => {
  if (state.init?.setup_sequence_enabled !== true && firstRunWait.timer !== null) {
    if (!firstRunWait.opened) await openFirstRunPage();
    await checkFirstRunDone();
    return;
  }
  if (!$('main').hidden && !statusRead && !state.pending) {
    await refreshStatus(false, true);
    if (state.init?.setup_sequence_enabled !== true) await recheckModels();
  }
});

async function recheckModels() {
  if (state.downloadingModels) return;
  try {
    const ready = await call('modelsReady');
    setModelsMissing(ready !== true);
    render();
  } catch { /* retain the last required-asset reading */ }
}


function render(force = false) {
  if ($('main').hidden) return;
  announcePageNeverOpened();
  // An open pairing link is only redrawn by its own steps, so a status poll
  // doesn't move the owner's focus or the code they are scanning.
  if (!force && state.pane === 'devices' && pairing.phase) return;
  renderSidebar();
  const pane = $('pane');
  const focused = document.activeElement;
  const keepFocus = focused && pane.contains(focused) && focused.tagName === 'INPUT';
  if (keepFocus) return; // don't pull a field out from under the owner's typing
  if (paneFocus?.pane !== state.pane) paneFocus = null;
  if (focused && pane.contains(focused)) {
    paneFocus = { pane: state.pane, tag: focused.tagName, text: focused.textContent.trim() };
  } else if (focused && focused !== document.body) {
    paneFocus = null;
  }
  if (display() === 'other-account') {
    pane.replaceChildren(
      el('h2', {}, document.createTextNode(COPY.otherAccountTitle)),
      el('p', {}, document.createTextNode(COPY.otherAccountBody)),
      ...[state.stopNotice, message()].filter(Boolean),
      ...(state.statusError ? [] : [el('div', { class: 'actions spaced' },
        el('button', {
          type: 'button',
          on: { click: () => refreshStatus() },
        }, document.createTextNode(COPY.tryAgain)))])
    );
    return;
  }
  const content = [panes[state.pane]()].flat().filter(Boolean);
  const interrupted = state.startupFailure;
  if (interrupted && (state.pane !== 'updates' || state.update?.detail !== interrupted.detail)) {
    const title = interrupted.failure === 'stop' ? COPY.updates.failureStopTitle : COPY.updates.failureInstallTitle;
    content.unshift(el('div', { class: 'notice', 'data-notice': 'update' },
      failure(title, interrupted.detail),
      state.pane !== 'updates' && el('button', { type: 'button', on: { click: () => openPane('updates') } }, COPY.panes.updates)));
  }
  if (state.pane !== 'updates' && state.update?.restore_error) {
    content.unshift(el('div', { class: 'notice' },
      failure(t('updates.restore.failed'), state.update.restore_error),
      el('button', { type: 'button', on: { click: () => openPane('updates') } }, COPY.panes.updates)));
  }
  pane.replaceChildren(...content);
  if (paneFocus) {
    const candidate = [...pane.querySelectorAll(paneFocus.tag.toLowerCase())].find(
      el => el.textContent.trim() === paneFocus.text && !el.disabled
    );
    if (candidate) candidate.focus();
    // The notice's button goes when its page does; the ordinary one stays.
    else if (paneFocus.text === COPY.openPageAgain) pane.querySelector('[data-intent="open-journal"]')?.focus();
    if (candidate || (!state.flow?.busy && !state.flow?.page_dispatching)) paneFocus = null;
  }
  // The pairing panel replaces the list in place, so the button the owner
  // pressed is gone: start them at the panel's heading.
  if (pairing.phase && state.pane === 'devices' && !pane.contains(document.activeElement)) {
    pane.querySelector('.pairing h2')?.focus();
  }
}

// --- launch ---------------------------------------------------------------

let booted = false;

let startupTimer;
async function continueStartup() {
  if (statusRead || booted) return;
  clearTimeout(startupTimer);
  try {
    await refreshStatus(true);
    if (typeof state.status?.service?.installed !== 'boolean') throw new Error(COPY.statusFailed);
  } catch (error) {
    $('loading').replaceChildren(statusFailure(error, continueStartup));
    startupTimer = setTimeout(continueStartup, 5000);
    return;
  }

  // Opening the app starts the journal, as opening the Mac app does. A
  // sign-in start leaves that to the journal's own task, and an update puts
  // it back only if the owner had it running.
  if (state.init.launch === 'plain' && !state.init.interrupted_update && !['running', 'starting'].includes(display()) && state.status?.set_up) {
    await serviceAction('start');
  }

  if (state.init?.setup_sequence_enabled !== true) {
    if (!state.status?.set_up) {
      beginFirstRun(state.status?.service?.journal);
      return;
    }
    if (display() === 'running' && !await firstRunDone()) {
      waitForFirstRun();
      return;
    }
    await landLegacyHome();
    await recheckModels();
    return;
  }

  if (!booted) {
    booted = true;
    await call('flow', { intent: 'boot', task_installed: state.status.service.installed });
  }

  startPolling();

  if (state.status?.service?.installed === true && typeof state.status?.service?.starts_at_sign_in === 'boolean') {
    await syncAppRunEntry(state.status.service.starts_at_sign_in);
  }
  if (display() === 'running') {
    await loadJournalFacts();
  }
}

async function main() {
  $('admin-terminal').addEventListener('click', () => call('adminTerminal').catch(error => {
    state.message = error.message;
    render();
  }));
  $('quit').addEventListener('click', quitJournal);

  state.init = await call('init');
  if (state.init.update) state.update = state.init.update;
  if (state.init.interrupted_update) state.startupFailure = state.init.update;
  if (state.init?.folders !== undefined) state.folders = state.init.folders;
  // The locked mark the app last drew, until the running journal says.
  if (validMark(state.init?.mark)) state.mark = state.init.mark;
  else if (locale !== 'en-US') await applyIcon(null);
  await continueStartup();
}

main().catch(error => {
  $('loading').replaceChildren(el('p', { class: 'error', role: 'alert' }, error?.message || COPY.statusFailed));
});
