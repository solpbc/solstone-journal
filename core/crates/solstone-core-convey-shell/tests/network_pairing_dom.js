// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { journalContext } = require('./journal_catalog_dom.js');
globalThis.JournalI18n = journalContext({}).window.JournalI18n;
// network.js takes the shared focus helpers from the page, as the fragment loads them first.
require(path.join(__dirname, '../assets/static/focus.js'));

let cases = 0;
const networkCopy = JSON.parse(process.env.SOLSTONE_TEST_NETWORK_COPY);

const REQUIRED_COPY_KEYS = [
  'DEVICE_EMPTY_TITLE', 'DEVICE_EMPTY_BODY', 'DEVICE_PAIR_CTA', 'MODAL_TITLE', 'PAIR_TYPE_PROMPT',
  'PAIR_TYPE_PHONE', 'PAIR_TYPE_COMPUTER', 'PHONE_STEP_1', 'PHONE_STEP_2',
  'THIS_COMPUTER_APP_FINDS', 'THIS_COMPUTER_STEP_1', 'COMPUTER_STEP_1', 'COMPUTER_STEP_2', 'COMPUTER_LINUX_NOTE',
  'DETAILS_DISCLOSURE', 'CA_FP_LABEL', 'CA_FP_NOTE',
  'PAIR_LINK_FIELD_LABEL', 'PAIR_LINK_COPY_LABEL', 'CHECK_PAIRING_CTA', 'PAIR_START_FAIL_BODY',
  'PAIR_START_PAIRED_DEVICE_BODY', 'PRIVATE_LINK_TIMEOUT_BODY', 'PAIR_ERROR_BODY', 'CHECK_AGAIN_LABEL',
  'PRIVATE_LINK_NEEDS_REPAIR', 'SPL_NOT_ENROLLED_REPAIR_CTA', 'PRIVATE_LINK_DISABLE_CTA',
  'PRIVATE_LINK_RETRY_CTA',
  'EXPIRED_BUTTON', 'WINDOW_CLOSED_BUTTON',
  'SUCCESS_VERIFY_NOTE', 'SUCCESS_VERIFY_NOTE_THIS_COMPUTER', 'SUCCESS_DONE', 'PAIR_LINK_COPY_SUCCESS_TOAST', 'PAIR_LINK_COPY_FAIL_TOAST',
  'SUCCESS_HEADING_UNNAMED', 'SUCCESS_VERIFY_NOTE_ANYWHERE', 'SUCCESS_REMOVE_LABEL', 'SUCCESS_REMOVED',
  'SUCCESS_REMOVE_FAIL', 'LOCAL_NETWORK_WINDOWS_ASKS_NOTE', 'PAIR_LINK_ADDRESSES_LINE', 'REACH_DEVICE_ADDRESSES_LABEL',
  'REACH_DEVICE_ADDRESS_LOCAL', 'REACH_DEVICE_ADDRESS_VPN',
  'PAIR_LOCAL_NETWORK_CLOSED_BODY', 'PAIR_LOCAL_NETWORK_CLOSED_WITHOUT_LOCAL_BODY', 'PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY', 'LOCAL_NETWORK_OPEN_CTA', 'LOCAL_NETWORK_FAILED', 'MODE_HOSTED_SETUP_CTA',
  'PAIR_THIS_COMPUTER_CTA',
];

const MARKUP_COPY_KEYS = REQUIRED_COPY_KEYS.filter((key) => ![
  'DEVICE_EMPTY_TITLE', 'DEVICE_EMPTY_BODY', 'PAIR_LINK_COPY_SUCCESS_TOAST', 'PAIR_LINK_COPY_FAIL_TOAST',
  'SUCCESS_HEADING_UNNAMED', 'SUCCESS_VERIFY_NOTE_ANYWHERE', 'SUCCESS_VERIFY_NOTE_THIS_COMPUTER', 'SUCCESS_REMOVED',
  'SUCCESS_REMOVE_FAIL', 'LOCAL_NETWORK_WINDOWS_ASKS_NOTE',
  'PAIR_START_PAIRED_DEVICE_BODY', 'PRIVATE_LINK_TIMEOUT_BODY', 'PAIR_ERROR_BODY', 'PRIVATE_LINK_NEEDS_REPAIR',
  'REACH_DEVICE_ADDRESS_LOCAL', 'REACH_DEVICE_ADDRESS_VPN',
  'PAIR_LOCAL_NETWORK_CLOSED_BODY', 'PAIR_LOCAL_NETWORK_CLOSED_WITHOUT_LOCAL_BODY', 'PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY',
].includes(key));

function response(body, status = 200) {
  return {
    ok: status === 200,
    status,
    json: async () => body,
  };
}

function deferred() {
  let resolve;
  let reject;
  const promise = new Promise((resolvePromise, rejectPromise) => {
    resolve = resolvePromise;
    reject = rejectPromise;
  });
  return { promise, resolve, reject };
}

function settle() {
  return new Promise((resolve) => setImmediate(resolve));
}

// The page's write-on-a-difference helpers, which the functions sliced out of it call.
function quietHelpers(workspace) {
  const start = workspace.indexOf('    function setText(');
  const end = workspace.indexOf('    function revealStatusPanel(', start);
  assert.ok(start !== -1 && end !== -1, 'the page has its write-on-a-difference helpers');
  return workspace.slice(start, end);
}

function renderEmptyStateHTML(workspace, copy) {
  const start = workspace.indexOf('function emptyStateHTML() {');
  const end = workspace.indexOf('function clientStatsHTML', start);
  assert.notStrictEqual(start, -1);
  assert.notStrictEqual(end, -1);
  const context = journalContext({
    linkCopy: copy,
    window: {
      NetworkRender: { resolve: (values, key) => values[key] || '' },
      SurfaceState: {
        empty: ({ heading, desc, action }) => `${heading}|${desc}|${action}`,
      },
    },
    escapeHtml: (value) => String(value),
  });
  vm.runInContext(quietHelpers(workspace) + workspace.slice(start, end), context, { filename: 'workspace-empty-state.js' });
  return context.emptyStateHTML();
}

function localNetworkEnvironment(workspace, copy) {
  const start = workspace.indexOf('function renderLocalNetwork(data) {');
  const end = workspace.indexOf('async function refreshLocalNetwork()', start);
  assert.notStrictEqual(start, -1);
  assert.notStrictEqual(end, -1);
  const nodes = new Map();
  const context = journalContext({
    linkCopy: copy,
    window: {},
    document: { getElementById(id) {
      if (!nodes.has(id)) nodes.set(id, { hidden: false, textContent: '' });
      return nodes.get(id);
    } },
    localNetworkClosed: false,
    localNetworkBindFailed: false,
    localNetworkOpen: false,
    applyLocalNetworkToReach() {},
    refreshStatus() {},
  });
  vm.runInContext(quietHelpers(workspace) + workspace.slice(start, end), context, { filename: 'workspace-local-network.js' });
  return { nodes, render: context.renderLocalNetwork };
}

class ClassList {
  constructor(element) {
    this.element = element;
    this.values = new Set();
  }

  add(...names) {
    names.forEach((name) => this.values.add(name));
  }

  remove(...names) {
    names.forEach((name) => this.values.delete(name));
  }

  contains(name) {
    return this.values.has(name);
  }
}

class Element {
  constructor(document, tagName = 'div', id = '') {
    this.ownerDocument = document;
    this.tagName = tagName.toUpperCase();
    this.id = id;
    this.dataset = {};
    this.attributes = {};
    this.children = [];
    this.parentElement = null;
    this.listeners = {};
    this.style = {};
    this.classList = new ClassList(this);
    this.textContent = '';
    this._innerHTML = '';
    this._hidden = false;
    this.inert = false;
    this.disabled = false;
  }

  get hidden() {
    return this._hidden;
  }

  set hidden(value) {
    this._hidden = Boolean(value);
    if (this._hidden) this.attributes.hidden = '';
    else delete this.attributes.hidden;
    this.ownerDocument?.notifyMutation();
  }

  get isConnected() {
    return this.ownerDocument?.body?.contains(this) || false;
  }

  get innerHTML() {
    return this._innerHTML;
  }

  set innerHTML(value) {
    this._innerHTML = String(value);
    this.children = [];
    if (this._innerHTML.includes('<svg')) this.appendChild(new Element(this.ownerDocument, 'svg'));
    this.ownerDocument?.notifyMutation();
  }

  append(...children) {
    children.forEach((child) => this.appendChild(child));
  }

  appendChild(child) {
    child.parentElement = this;
    this.children.push(child);
    this.ownerDocument?.notifyMutation();
    return child;
  }

  removeChild(child) {
    this.children = this.children.filter((candidate) => candidate !== child);
    child.parentElement = null;
    this.ownerDocument?.notifyMutation();
  }

  addEventListener(name, listener) {
    (this.listeners[name] ||= []).push(listener);
  }

  emit(name, event = {}) {
    for (const listener of this.listeners[name] || []) {
      listener({
        target: this,
        preventDefault() {},
        stopPropagation() {},
        ...event,
      });
    }
  }

  focus() {
    this.ownerDocument.activeElement = this;
    this.ownerDocument.emit('focusin', { target: this });
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === 'hidden') this._hidden = true;
    if (!name.startsWith('data-convey-') && name !== 'inert' && name !== 'tabindex') {
      this.ownerDocument?.notifyMutation();
    }
  }

  removeAttribute(name) {
    delete this.attributes[name];
    if (name === 'hidden') this._hidden = false;
    if (!name.startsWith('data-convey-') && name !== 'inert' && name !== 'tabindex') {
      this.ownerDocument?.notifyMutation();
    }
  }

  getAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null;
  }

  hasAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name);
  }

  contains(node) {
    return node === this || this.children.some((child) => child.contains(node));
  }

  matches(selector) {
    if (selector.startsWith('.')) return this.classList.contains(selector.slice(1));
    if (selector === '[role="dialog"][aria-modal="true"]') {
      return this.getAttribute('role') === 'dialog' && this.getAttribute('aria-modal') === 'true';
    }
    if (selector === '[data-pairing-action]') return Object.hasOwn(this.dataset, 'pairingAction');
    const actionMatch = selector.match(/^\[data-pairing-action="([^"]+)"\]$/);
    if (actionMatch) return this.dataset.pairingAction === actionMatch[1];
    const copyMatch = selector.match(/^\[data-copy="([^"]+)"\]$/);
    if (copyMatch) return this.getAttribute('data-copy') === copyMatch[1];
    if (selector === '[tabindex]') return this.hasAttribute('tabindex');
    if (selector === '[contenteditable="true"]') return this.getAttribute('contenteditable') === 'true';
    if (selector === '[contenteditable=""]') return this.getAttribute('contenteditable') === '';
    if (selector === 'a[href]') return this.tagName === 'A' && this.hasAttribute('href');
    if (selector === 'area[href]') return this.tagName === 'AREA' && this.hasAttribute('href');
    return selector.toUpperCase() === this.tagName;
  }

  closest(selector) {
    for (let node = this; node; node = node.parentElement) {
      if (node.matches(selector)) return node;
    }
    return null;
  }

  // Walked in a loop, not a closure: while the engine compiles a closure in
  // the background it keeps the closure's matches, and through `parentNode`
  // the tree they came from.
  querySelectorAll(selector) {
    const selectors = selector.split(',').map((part) => part.trim());
    const matches = [];
    const pending = [this];
    while (pending.length) {
      const node = pending.pop();
      if (node !== this) {
        for (const part of selectors) {
          if (node.matches(part)) { matches.push(node); break; }
        }
      }
      const kids = node.children;
      for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
    }
    return matches;
  }

  querySelector(selector) {
    if (selector.startsWith('#')) return this.ownerDocument.getElementById(selector.slice(1));
    return this.querySelectorAll(selector)[0] || null;
  }
}

class MutationObserverShim {
  constructor(callback) {
    this.callback = callback;
  }

  observe(documentBody) {
    documentBody.ownerDocument.observers.push(this);
  }

  disconnect() {}
}

function createEnvironment(manifestDir, options = {}) {
  const nodes = new Map();
  const documentListeners = {};
  const document = {
    activeElement: null,
    observers: [],
    body: null,
    getElementById(id) { return nodes.get(id) || null; },
    createElement(tagName) { return new Element(document, tagName); },
    addEventListener(name, listener) { (documentListeners[name] ||= []).push(listener); },
    emit(name, event = {}) {
      for (const listener of documentListeners[name] || []) {
        listener({
          preventDefault() { this.defaultPrevented = true; },
          stopPropagation() { this.propagationStopped = true; },
          target: document,
          ...event,
        });
      }
    },
    notifyMutation() {
      this.observers.forEach((observer) => observer.callback([]));
    },
  };
  const body = new Element(document, 'body');
  document.body = body;
  const make = (id, tagName = 'div') => {
    const element = new Element(document, tagName, id);
    nodes.set(id, element);
    return element;
  };

  const root = make('link-workspace-root', 'main');
  root.setAttribute('tabindex', '-1');
  body.appendChild(root);
  const opener = make('link-empty-pairing-action', 'button');
  opener.dataset.pairingAction = 'open';
  root.appendChild(opener);
  const headerOpener = make('link-header-pairing-action', 'button');
  headerOpener.dataset.pairingAction = 'open';
  root.appendChild(headerOpener);
  const clientsList = make('clientsList');
  const errorSurface = new Element(document, 'div');
  errorSurface.textContent = 'failed to load devices';
  clientsList.appendChild(errorSurface);
  root.appendChild(clientsList);
  const dialog = make('link-pairing-dialog');
  dialog.setAttribute('role', 'dialog');
  dialog.setAttribute('aria-modal', 'true');
  dialog.hidden = true;
  root.appendChild(dialog);
  const close = make('link-pairing-close', 'button');
  close.dataset.pairingAction = 'close';
  dialog.appendChild(close);

  const starting = make('link-pairing-starting');
  const material = make('link-pairing-material');
  for (const name of ['compare', 'code', 'older', 'updated', 'confirm', 'close-failed', 'older-note']) {
    const control = make('link-pairing-' + name);
    control.dataset.pairingAction = name;
    material.appendChild(control);
  }
  const expired = make('link-pairing-expired');
  const unavailable = make('link-pairing-unavailable');
  const windowClosed = make('link-pairing-window-closed');
  const complete = make('link-pairing-complete');
  dialog.append(starting, material, expired, unavailable, windowClosed, complete);
  const labelRow = make('link-pairing-label-row');
  const label = make('link-device-label', 'span');
  labelRow.appendChild(label);
  const networkLine = make('link-pairing-network-line', 'p');
  const addresses = make('link-pairing-addresses');
  addresses.hidden = true;
  const addressesList = make('link-pairing-addresses-list', 'ul');
  addresses.appendChild(addressesList);
  const fingerprint = make('link-pairing-fingerprint', 'code');
  const linkValue = make('link-pairing-link-value', 'code');
  const qr = make('link-pairing-qr');
  const typeButtons = ['phone', 'computer'].map((type) => {
    const button = make(`link-pairing-type-${type}`, 'button');
    button.dataset.pairingAction = 'type';
    button.dataset.pairingType = type;
    return button;
  });
  const typeChooser = make('link-pairing-type-chooser', 'div');
  typeChooser.classList.add('link-pairing-type');
  typeChooser.append(...typeButtons);
  const typeBlocks = ['phone', 'computer'].map((type) => make(`link-pairing-for-${type}`));
  typeBlocks[0].appendChild(qr);
  const thisComputerAppFinds = make('link-pairing-this-computer-app-finds', 'p');
  thisComputerAppFinds.setAttribute('data-copy', 'THIS_COMPUTER_APP_FINDS');
  thisComputerAppFinds.hidden = true;
  const computerSteps = make('link-pairing-computer-steps', 'ol');
  computerSteps.classList.add('link-pairing-steps');
  const thisComputerStep1 = make('link-pairing-this-computer-step-1', 'li');
  thisComputerStep1.setAttribute('data-copy', 'THIS_COMPUTER_STEP_1');
  thisComputerStep1.hidden = true;
  const computerStep1 = make('link-pairing-computer-step-1', 'li');
  computerStep1.setAttribute('data-copy', 'COMPUTER_STEP_1');
  const computerStep2 = make('link-pairing-computer-step-2', 'li');
  computerStep2.setAttribute('data-copy', 'COMPUTER_STEP_2');
  computerSteps.append(thisComputerStep1, computerStep1, computerStep2);
  const linuxNote = make('link-pairing-computer-linux-note', 'p');
  linuxNote.setAttribute('data-copy', 'COMPUTER_LINUX_NOTE');
  const linuxSetup = make('link-pairing-computer-linux', 'div');
  linuxSetup.classList.add('link-pairing-linux');
  linuxSetup.appendChild(linuxNote);
  typeBlocks[1].append(thisComputerAppFinds, computerSteps, linuxSetup);
  const copyButton = make('link-pairing-copy', 'button');
  copyButton.dataset.pairingAction = 'copy';
  const check = make('link-pairing-check', 'button');
  check.dataset.pairingAction = 'check';
  const materialClose = make('link-pairing-material-close', 'button');
  materialClose.dataset.pairingAction = 'close';
  material.append(labelRow, typeChooser, ...typeBlocks, networkLine, addresses, fingerprint, linkValue, copyButton, check, materialClose);
  const expiredButton = make('link-pairing-expired-action', 'button');
  expiredButton.dataset.pairingAction = 'regenerate';
  expired.appendChild(expiredButton);
  const unavailableP = make('link-pairing-unavailable-p', 'p');
  unavailableP.setAttribute('data-copy', 'PAIR_START_FAIL_BODY');
  const retryButton = make('link-pairing-retry', 'button');
  retryButton.dataset.pairingAction = 'regenerate';
  const repairButton = make('link-pairing-repair', 'button');
  repairButton.dataset.pairingAction = 'private-link-repair';
  repairButton.hidden = true;
  const disableButton = make('link-pairing-disable', 'button');
  disableButton.dataset.pairingAction = 'private-link-disable';
  disableButton.hidden = true;
  const thisComputerButton = make('link-pairing-this-computer', 'button');
  thisComputerButton.dataset.pairingAction = 'this-computer';
  thisComputerButton.hidden = true;
  const localNetworkButton = make('link-pairing-local-network', 'button');
  localNetworkButton.dataset.pairingAction = 'local-network-open';
  localNetworkButton.hidden = true;
  unavailable.append(unavailableP, retryButton, thisComputerButton, localNetworkButton, repairButton, disableButton);
  const closedButton = make('link-pairing-window-action', 'button');
  closedButton.dataset.pairingAction = 'regenerate';
  windowClosed.appendChild(closedButton);
  const successHeading = make('link-pairing-success-heading', 'h3');
  const successVerify = make('link-pairing-success-verify', 'p');
  const removeResult = make('link-pairing-remove-result', 'p');
  removeResult.hidden = true;
  const completeClose = make('link-pairing-complete-close', 'button');
  completeClose.dataset.pairingAction = 'close';
  const removeButton = make('link-pairing-remove', 'button');
  removeButton.dataset.pairingAction = 'remove';
  removeButton.hidden = true;
  complete.append(successHeading, successVerify, removeResult, completeClose, removeButton);

  const timerQueue = new Map();
  const intervals = new Map();
  let timerId = 0;
  let clock = options.clock ?? 1_000_000;
  const requests = [];
  const fetchQueue = [];
  const linkListeners = new Set();
  const clipboardWrites = [];
  const toasts = [];
  const window = { createViewReady: () => () => {},
    document,
    location: { pathname: options.pathname || '/app/network/workspace' },
    LinkCopy: {
      ...Object.fromEntries(REQUIRED_COPY_KEYS.map((key) => [key, `copy-${key}`])),
      PAIR_NETWORK_LINE: 'network {time}',
      PAIR_PUBLIC_ADDRESS_LINE: 'public {time}',
      PAIR_RELAY_LINE: 'relay {time}',
      SUCCESS_HEADING: 'heading {label}',
    },
    appEvents: {
      listen(tract, callback) {
        assert.strictEqual(tract, 'link');
        linkListeners.add(callback);
        return () => linkListeners.delete(callback);
      },
    },
    navigator: { clipboard: { writeText: async () => {} } },
    qrcode: options.qrcode === false ? undefined : () => ({
      addData() {},
      make() {},
      createSvgTag() { return '<svg></svg>'; },
      getModuleCount() { return 23; },
    }),
    fetch(url, request) {
      requests.push({ url, request });
      const next = fetchQueue.shift();
      if (!next) return Promise.reject(new Error('unexpected fetch'));
      return next.promise || Promise.resolve(next);
    },
    clearTimeout(id) { timerQueue.delete(id); },
    setInterval(callback, delay) {
      const id = ++timerId;
      intervals.set(id, { callback, delay });
      return id;
    },
    clearInterval(id) { intervals.delete(id); },
    setTimeout(callback, delay) {
      const id = ++timerId;
      timerQueue.set(id, { callback, delay });
      return id;
    },
    requestAnimationFrame(callback) { callback(); },
    getComputedStyle(element) {
      return {
        display: element.hidden ? 'none' : (element.style.display || 'block'),
        position: element === dialog ? 'fixed' : 'static',
      };
    },
    whenShellReady(callback) { callback(); },
  };
  window.window = window;
  const context = journalContext({
    window,
    document,
    MutationObserver: MutationObserverShim,
    module: { exports: {} },
    console,
    encodeURIComponent,
    setImmediate,
  });
  const modalSource = fs.readFileSync(path.join(manifestDir, 'assets/static/modal_layer.js'), 'utf8');
  const networkSource = fs.readFileSync(path.join(manifestDir, 'assets/network/network.js'), 'utf8');
  vm.runInContext(modalSource, context, { filename: 'modal_layer.js' });
  vm.runInContext(fs.readFileSync(path.join(manifestDir, 'assets/static/focus.js'), 'utf8'), context, { filename: 'focus.js' });
  vm.runInContext(networkSource, context, { filename: 'network.js' });
  const repairs = [];
  const disables = [];
  const localNetworkOpens = [];
  const removedDevices = [];
  const controller = window.NetworkRender.initPairingCeremony({
    clipboardWriteText: options.clipboardWriteText || (async (value) => {
      clipboardWrites.push(value);
      return options.clipboardResult !== false;
    }),
    showToast: options.showToast || ((message) => toasts.push(message)),
    onPrivateLinkRepair: options.onPrivateLinkRepair || (() => repairs.push(true)),
    onPrivateLinkDisable: options.onPrivateLinkDisable || (() => disables.push(true)),
    onLocalNetworkOpen: options.onLocalNetworkOpen || (() => {
      localNetworkOpens.push(true);
      return options.localNetworkOpenResult ?? true;
    }),
    onDeviceRemoved: () => removedDevices.push(true),
    windowsAsks: () => options.windowsAsks === true,
    canPairThisComputer: () => options.canPairThisComputer !== false,
    canChangeLocalNetwork: () => options.canChangeLocalNetwork !== false,
    deviceType: options.deviceType,
    now: () => clock,
    renderInvitationMark: spec => Boolean(spec),
    ...(options.ceremony || {}),
  });

  function click(target) {
    root.emit('click', { target });
  }

  function emitLink() {
    linkListeners.forEach((listener) => listener({ event: 'pair_complete' }));
  }

  return {
    controller,
    dialog,
    document,
    nodes,
    root,
    opener,
    headerOpener,
    requests,
    fetchQueue,
    clipboardWrites,
    toasts,
    repairs,
    disables,
    localNetworkOpens,
    emitLink,
    click,
    timers: timerQueue,
    intervals,
    removedDevices,
    linkListenerCount: () => linkListeners.size,
    advance(ms) {
      clock += ms;
      intervals.forEach(({ callback }) => callback());
    },
    window,
  };
}

function material(overrides = {}) {
  return {
    nonce: 'nonce-a',
    pair_link: 'https://go.example/p#ALPHANUMERIC',
    expires_in: 125,
    device_label: 'sample device',
    ca_fingerprint: 'abcdef0123456789',
    home_address_is_public: false,
    ...overrides,
  };
}

async function testCase(_name, callback) {
  await callback();
  cases += 1;
}

async function main() {
  const manifestDir = path.resolve(process.argv[2]);
  if (!manifestDir) throw new Error('manifest directory required');
  const workspace = globalThis.JournalI18n.renderWorkspace(
    fs.readFileSync(path.join(manifestDir, 'assets/network/workspace.html'), 'utf8')
  );

  await testCase('a retained Windows Block rule replaces the open-network claim and clears after recovery', async () => {
    const copy = networkCopy;
    const env = localNetworkEnvironment(workspace, copy);
    const status = { open: true, can_change: true, listening_on: 'local_network', windows_asks: true, windows_firewall_blocked: true };
    env.render(status);
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_FIREWALL_BLOCKED);
    assert.strictEqual(env.nodes.get('link-local-network-note').textContent, copy.LOCAL_NETWORK_FIREWALL_BLOCKED_NOTE);
    assert.strictEqual(env.nodes.get('link-local-network-toggle').textContent, copy.LOCAL_NETWORK_CLOSE_CTA);
    env.render({ ...status, agents_on_network: true });
    assert.strictEqual(env.nodes.get('link-local-network-toggle').hidden, true);
    env.render({ ...status, windows_firewall_blocked: false });
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_OPEN);
    env.render({ ...status, windows_firewall_blocked: null });
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_OPEN);
  });

  await testCase('paired local-network status renders read-only across all five applies states and stays hidden otherwise', async () => {
    const copy = networkCopy;
    for (const key of ['LOCAL_NETWORK_PAIRED_CHANGE_NOTE', 'LOCAL_NETWORK_PAIRED_CLOSED_NOTE', 'PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY']) {
      assert.ok(typeof copy[key] === 'string' && copy[key].length > 0, `${key} is non-empty in networkCopy`);
    }
    assert.notStrictEqual(copy.LOCAL_NETWORK_PAIRED_CLOSED_NOTE, copy.LOCAL_NETWORK_OTHER_DEVICES_NOTE);
    assert.notStrictEqual(copy.PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY, copy.PAIR_LOCAL_NETWORK_CLOSED_WITHOUT_LOCAL_BODY);
    assert.ok(!copy.PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY.includes('$company'), 'company slot is interpolated');

    const env = localNetworkEnvironment(workspace, copy);
    const parent = { hidden: false };
    env.nodes.set('link-local-network-toggle', { hidden: false, textContent: '', parentElement: parent });
    env.nodes.set('link-local-network-error', { hidden: false, textContent: '' });

    // Ordinary open non-Windows journal stays hidden on paired view.
    env.render({ open: true, can_change: false, windows_asks: false, listening_on: 'local_network' });
    assert.strictEqual(env.nodes.get('link-local-network').hidden, true);

    // 1. Open Windows journal
    env.render({ open: true, can_change: false, windows_asks: true, listening_on: 'local_network' });
    assert.strictEqual(env.nodes.get('link-local-network').hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_OPEN);
    assert.strictEqual(env.nodes.get('link-local-network-note').hidden, false);
    assert.strictEqual(
      env.nodes.get('link-local-network-note').textContent,
      [copy.LOCAL_NETWORK_OPEN_NOTE, copy.LOCAL_NETWORK_FIREWALL_NOTE, copy.LOCAL_NETWORK_PAIRED_CHANGE_NOTE].join(' ')
    );
    assert.strictEqual(env.nodes.get('link-local-network-toggle').hidden, true);
    assert.strictEqual(parent.hidden, true);
    assert.strictEqual(env.nodes.get('link-local-network-error').hidden, true);

    // 2. Windows firewall blocked
    env.nodes.get('link-local-network-error').hidden = false;
    env.render({ open: true, can_change: false, windows_asks: true, listening_on: 'local_network', windows_firewall_blocked: true });
    assert.strictEqual(env.nodes.get('link-local-network').hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_FIREWALL_BLOCKED);
    assert.strictEqual(env.nodes.get('link-local-network-note').hidden, false);
    assert.strictEqual(
      env.nodes.get('link-local-network-note').textContent,
      [copy.LOCAL_NETWORK_FIREWALL_BLOCKED_NOTE, copy.LOCAL_NETWORK_PAIRED_CHANGE_NOTE].join(' ')
    );
    assert.strictEqual(env.nodes.get('link-local-network-toggle').hidden, true);
    assert.strictEqual(parent.hidden, true);
    assert.strictEqual(env.nodes.get('link-local-network-error').hidden, true);

    // 3. Agents on network (both source variants) — omits paired change note since the toggle is hidden on localhost too
    env.render({ open: true, can_change: false, windows_asks: true, listening_on: 'local_network', agents_on_network: true, source: 'agents_on_network' });
    assert.strictEqual(env.nodes.get('link-local-network').hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_OPEN);
    assert.strictEqual(
      env.nodes.get('link-local-network-note').textContent,
      [copy.LOCAL_NETWORK_AGENTS_NOTE, copy.LOCAL_NETWORK_AGENTS_CLOSES_NOTE, copy.LOCAL_NETWORK_FIREWALL_NOTE].join(' ')
    );
    assert.ok(!env.nodes.get('link-local-network-note').textContent.includes(copy.LOCAL_NETWORK_PAIRED_CHANGE_NOTE));
    assert.strictEqual(env.nodes.get('link-local-network-toggle').hidden, true);
    env.render({ open: false, can_change: false, windows_asks: false, listening_on: 'local_network', agents_on_network: true, source: 'config' });
    assert.strictEqual(
      env.nodes.get('link-local-network-note').textContent,
      copy.LOCAL_NETWORK_AGENTS_NOTE
    );
    assert.ok(!env.nodes.get('link-local-network-note').textContent.includes(copy.LOCAL_NETWORK_PAIRED_CHANGE_NOTE));

    // 4. Closed (this_pc) on Windows — omits LOCAL_NETWORK_WINDOWS_ASKS_NOTE
    env.render({ open: false, can_change: false, windows_asks: true, listening_on: 'this_pc', host_capabilities: { same_computer_pairing: true } });
    assert.strictEqual(env.nodes.get('link-local-network').hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_THIS_PC);
    assert.strictEqual(env.nodes.get('link-local-network-note').hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-note').textContent, copy.LOCAL_NETWORK_PAIRED_CLOSED_NOTE);
    assert.ok(!env.nodes.get('link-local-network-note').textContent.includes(copy.LOCAL_NETWORK_WINDOWS_ASKS_NOTE));
    assert.strictEqual(env.nodes.get('link-local-network-toggle').hidden, true);
    assert.strictEqual(parent.hidden, true);

    // 5. Not listening
    env.render({ open: false, can_change: false, windows_asks: false, listening_on: 'not_listening' });
    assert.strictEqual(env.nodes.get('link-local-network').hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_NOT_REACHABLE);
    assert.strictEqual(env.nodes.get('link-local-network-note').hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-note').textContent, copy.LOCAL_NETWORK_PAIRED_CHANGE_NOTE);
    assert.strictEqual(env.nodes.get('link-local-network-toggle').hidden, true);
    assert.strictEqual(parent.hidden, true);

    // Localhost without same-computer pairing keeps LOCAL_NETWORK_OTHER_DEVICES_NOTE and re-shows toggle + wrapper.
    env.render({ open: false, can_change: true, windows_asks: false, listening_on: 'this_pc', host_capabilities: { same_computer_pairing: false } });
    assert.strictEqual(env.nodes.get('link-local-network-note').textContent, copy.LOCAL_NETWORK_OTHER_DEVICES_NOTE);
    assert.strictEqual(env.nodes.get('link-local-network-toggle').hidden, false);
    assert.strictEqual(parent.hidden, false);

    // 6. BindFailed on non-Windows with open=true stays visible and retryable on localhost, read-only on paired view.
    env.nodes.get('link-local-network-error').hidden = false;
    env.render({ open: true, can_change: true, windows_asks: false, listening_on: 'not_listening', bind_failed: true, agents_on_network: true });
    assert.strictEqual(env.nodes.get('link-local-network').hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_NOT_REACHABLE);
    assert.strictEqual(env.nodes.get('link-local-network-toggle').textContent, copy.LOCAL_NETWORK_OPEN_CTA);
    assert.strictEqual(env.nodes.get('link-local-network-toggle').hidden, false);
    assert.strictEqual(parent.hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-error').hidden, false);

    // Paired view under bind_failed + agents_on_network shows paired change note and keeps toggle hidden.
    env.render({ open: true, can_change: false, windows_asks: false, listening_on: 'not_listening', bind_failed: true, agents_on_network: true });
    assert.strictEqual(env.nodes.get('link-local-network').hidden, false);
    assert.strictEqual(env.nodes.get('link-local-network-state').textContent, copy.LOCAL_NETWORK_NOT_REACHABLE);
    assert.strictEqual(env.nodes.get('link-local-network-note').textContent, copy.LOCAL_NETWORK_PAIRED_CHANGE_NOTE);
    assert.strictEqual(env.nodes.get('link-local-network-toggle').hidden, true);
    assert.strictEqual(parent.hidden, true);
    assert.strictEqual(env.nodes.get('link-local-network-error').hidden, true);

    // Out-of-band recovery clears a stale error banner even when non-Windows hides the block.
    env.render({ open: true, can_change: true, windows_asks: false, listening_on: 'not_listening', bind_failed: true });
    env.nodes.get('link-local-network-error').hidden = false;
    env.render({ open: true, can_change: true, windows_asks: false, listening_on: 'local_network', bind_failed: false });
    assert.strictEqual(env.nodes.get('link-local-network').hidden, true);
    assert.strictEqual(env.nodes.get('link-local-network-error').hidden, true);
  });
  const activeAsset = path.join(manifestDir, 'assets/network/network.js');
  const retiredAsset = path.join(manifestDir, '../solstone-core-sol-link/assets/init.html');

  async function openCompatibleLink() {
    const env = createEnvironment(manifestDir, { ceremony: { keyedPairing: true } });
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    assert.deepStrictEqual(JSON.parse(env.requests[0].request.body), {});
    assert.strictEqual(env.nodes.get('link-pairing-updated').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-older-note').hidden, true);
    assert.strictEqual(env.nodes.get('link-pairing-older').hidden, true);
    return env;
  }

  await testCase('an invitation waits for approval, retires its code and reports the authorized device', async () => {
    for (const relay of [false, true]) {
      const env = await openCompatibleLink();
      const id = 'a'.repeat(32);
      env.fetchQueue.push(response(material({ nonce: undefined, mark: {}, window: id, relay })));
      env.click(env.nodes.get('link-pairing-updated'));
      await settle();
      assert.deepStrictEqual(JSON.parse(env.requests[1].request.body), { invitation: 'open' });
      assert.strictEqual(env.nodes.get('link-pairing-older').hidden, false);
      const tick = [...env.intervals.values()][0].callback;
      env.fetchQueue.push(response({ present: true, pending: true, used: false }));
      tick();
      tick();
      await settle();
      assert.strictEqual(env.requests.length, 3);
      assert.deepStrictEqual(JSON.parse(env.requests[2].request.body), { invitation: 'check', window: id });
      assert.strictEqual(env.nodes.get('link-pairing-code').hidden, true);
      assert.strictEqual(env.nodes.get('link-pairing-link-value').textContent, '');
      assert.strictEqual(env.nodes.get('link-pairing-compare').hidden, false);
      assert.strictEqual(env.nodes.get('link-pairing-complete').hidden, true);
      env.fetchQueue.push(response({ present: true, used: true, device: { cid: 'sha256:ab', display_label: 'phone' } }));
      tick();
      await settle();
      assert.strictEqual(env.nodes.get('link-pairing-complete').hidden, false);
      assert.strictEqual(env.nodes.get('link-pairing-success-verify').hidden, true);
      env.fetchQueue.push(response({}, 503));
      env.click(env.nodes.get('link-pairing-remove'));
      await settle();
      assert.strictEqual(env.nodes.get('link-pairing-success-verify').hidden, true);
      env.controller.close();
      assert.strictEqual(env.dialog.hidden, true);
      assert.strictEqual(env.requests.length, 5);
    }
  });

  await testCase('a retired invitation can be dismissed offline', async () => {
    const env = await openCompatibleLink();
    env.fetchQueue.push(response(material({ nonce: undefined, window: 'e'.repeat(32), mark: {} })));
    env.click(env.nodes.get('link-pairing-updated'));
    await settle();
    env.fetchQueue.push(response({ present: false, used: false }));
    [...env.intervals.values()][0].callback();
    await settle();
    env.controller.close();
    assert.strictEqual(env.dialog.hidden, true);
    assert.strictEqual(env.requests.length, 3);
  });

  await testCase('returning to older pairing first closes the explicit new invitation', async () => {
    const env = await openCompatibleLink();
    const id = 'b'.repeat(32);
    env.fetchQueue.push(response(material({ nonce: undefined, mark: {}, window: id })), response({ present: false }), response(material()));
    env.click(env.nodes.get('link-pairing-updated'));
    await settle();
    env.click(env.nodes.get('link-pairing-older'));
    await settle();
    assert.deepStrictEqual(JSON.parse(env.requests[2].request.body), { invitation: 'close', window: id });
    assert.deepStrictEqual(JSON.parse(env.requests[3].request.body), {});
    assert.strictEqual(env.nodes.get('link-pairing-updated').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-confirm').hidden, true);
    env.fetchQueue.push(response(material()));
    env.click(env.nodes.get('link-pairing-updated'));
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-unavailable').hidden, false);
  });

  await testCase('an unacknowledged close cannot mint an older link and retry uses the same window', async () => {
    const env = await openCompatibleLink();
    const id = 'c'.repeat(32);
    env.fetchQueue.push(response(material({ nonce: undefined, window: id, mark: {} })), response({}, 503));
    env.click(env.nodes.get('link-pairing-updated'));
    await settle();
    env.click(env.nodes.get('link-pairing-older'));
    await settle();
    assert.strictEqual(env.requests.length, 3);
    assert.strictEqual(env.nodes.get('link-pairing-close-failed').hidden, false);
    env.fetchQueue.push(response({ present: false }));
    env.controller.close();
    await settle();
    assert.deepStrictEqual(JSON.parse(env.requests[3].request.body), { invitation: 'close', window: id });
    assert.strictEqual(env.dialog.hidden, true);
  });

  await testCase('retrying a failed close dismisses the dialog without opening another link', async () => {
    const env = await openCompatibleLink();
    env.fetchQueue.push(response(material({ nonce: undefined, window: 'f'.repeat(32), mark: {} })), response({}, 503));
    env.click(env.nodes.get('link-pairing-updated'));
    await settle();
    env.controller.close();
    await settle();
    env.fetchQueue.push(response({ present: false }));
    env.click(env.nodes.get('link-pairing-retry'));
    await settle();
    assert.strictEqual(env.requests.length, 4);
    assert.strictEqual(env.dialog.hidden, true);
  });

  await testCase('an invitation without a displayable bound mark is not shown', async () => {
    const env = await openCompatibleLink();
    env.fetchQueue.push(response(material({ nonce: undefined, window: 'd'.repeat(32) })));
    env.click(env.nodes.get('link-pairing-updated'));
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-unavailable').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-link-value').textContent, '');
  });

  await testCase('successful start renders QR, link, read-only label, and fingerprint', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.opener.focus();
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.dialog.hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-material').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-network-line').textContent, 'this device needs to be on your network (or your VPN) to pair. expires in 2:05.');
    assert.strictEqual(env.nodes.get('link-device-label').textContent, 'sample device');
    assert.strictEqual(env.nodes.get('link-pairing-fingerprint').textContent, 'abcdef0123456789');
    assert.strictEqual(env.nodes.get('link-pairing-link-value').textContent, 'https://go.example/p#ALPHANUMERIC');
    assert.strictEqual(env.nodes.get('link-pairing-qr').querySelector('svg').getAttribute('data-module-count'), '23');
    assert.strictEqual(env.nodes.get('link-device-label').tagName, 'SPAN');
    assert.ok(workspace.includes('<span id="link-device-label"'));
    assert.strictEqual(env.requests[0].url, '/app/network/pair-start');
  });

  await testCase('dispose ends the code, its clock and its subscription, and hides the dialog', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    assert.ok(env.intervals.size === 1, 'the tick runs while the code is shown');
    assert.ok(env.timers.size >= 1, 'the expiry is armed');
    assert.ok(env.linkListenerCount() === 1, 'the stream is heard');
    env.controller.dispose();
    assert.ok(env.intervals.size === 0, 'no tick after dispose');
    assert.ok(env.timers.size === 0, 'no expiry after dispose');
    assert.ok(env.linkListenerCount() === 0, 'no stream subscription after dispose');
    assert.ok(env.dialog.hidden === true, 'the dialog is hidden');
    const requestsBefore = env.requests.length;
    env.emitLink();
    await settle();
    assert.ok(env.requests.length === requestsBefore, 'a late stream event asks for nothing');
  });

  await testCase('dispose while the code is asked for: its answer draws nothing and arms nothing', async () => {
    const env = createEnvironment(manifestDir);
    let answer;
    env.fetchQueue.push({ promise: new Promise((resolve) => { answer = resolve; }) });
    env.click(env.opener);
    await settle();
    env.controller.dispose();
    answer(response(material()));
    await settle();
    assert.ok(env.nodes.get('link-pairing-material').hidden === true, 'no code is shown');
    assert.ok(env.intervals.size === 0 && env.timers.size === 0, 'no clock is armed');
    assert.ok(env.linkListenerCount() === 0, 'nothing listens');
    assert.ok(env.nodes.get('link-pairing-link-value').textContent === '', 'no link is in the page');
  });

  await testCase('the ceremony adds its listener, timers, subscription and reads through the hooks it is given', async () => {
    const added = [];
    const timers = [];
    const listens = [];
    const fetches = [];
    let env;
    env = createEnvironment(manifestDir, {
      ceremony: {
        on: (target, type, fn) => { added.push([target === env?.document || target?.nodeType === 9 ? 'document' : 'other', type]); target.addEventListener(type, fn); },
        setTimeout: (fn, ms) => { timers.push(['timeout', ms]); return env.window.setTimeout(fn, ms); },
        clearTimeout: (id) => env.window.clearTimeout(id),
        setInterval: (fn, ms) => { timers.push(['interval', ms]); return env.window.setInterval(fn, ms); },
        clearInterval: (id) => env.window.clearInterval(id),
        listen: (tract, fn) => { listens.push(tract); return env.window.appEvents.listen(tract, fn); },
        fetch: (url, init) => { fetches.push(url); return env.window.fetch(url, init); },
        copy: () => env.window.LinkCopy,
      },
    });
    assert.ok(added.length === 1 && added[0][1] === 'keydown', 'the keydown listener comes through on');
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    assert.ok(fetches.length === 1 && fetches[0] === '/app/network/pair-start', 'pair-start comes through fetch');
    assert.ok(timers.some(([kind, ms]) => kind === 'interval' && ms === 1000), 'the tick comes through setInterval');
    assert.ok(timers.some(([kind]) => kind === 'timeout'), 'the expiry comes through setTimeout');
    assert.ok(listens.length === 1 && listens[0] === 'link', 'the stream comes through listen');
    env.fetchQueue.push(response({ present: true, used: false }));
    env.emitLink();
    await settle();
    assert.ok(fetches.length === 2 && fetches[1].startsWith('/app/network/api/pair/nonce-status'), 'the nonce read comes through fetch');
  });

  await testCase('a direct link lists the addresses it encodes under the dialog line', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material({ link_addresses: ['192.168.1.7:7657', '10.8.0.2:7657'] })));
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-addresses').hidden, false);
    assert.deepStrictEqual(
      env.nodes.get('link-pairing-addresses-list').children.map((item) => [item.tagName, item.textContent]),
      [['LI', '192.168.1.7:7657'], ['LI', '10.8.0.2:7657']],
    );
    assert.ok(workspace.includes('data-copy="PAIR_LINK_ADDRESSES_LINE"'));
  });

  await testCase('a relay link, or a response without addresses, hides the dialog line', async () => {
    for (const overrides of [{ link_addresses: [] }, {}]) {
      const env = createEnvironment(manifestDir);
      env.fetchQueue.push(response(material({ link_addresses: ['10.8.0.2:7657'] })));
      env.click(env.opener);
      await settle();
      assert.strictEqual(env.nodes.get('link-pairing-addresses').hidden, false);
      env.fetchQueue.push(response(material({ nonce: 'nonce-b', ...overrides })));
      env.click(env.nodes.get('link-pairing-expired-action'));
      await settle();
      assert.strictEqual(env.nodes.get('link-pairing-addresses').hidden, true);
      assert.strictEqual(env.nodes.get('link-pairing-addresses-list').children.length, 0);
    }
  });

  await testCase('pair start sends no label, so the device names itself', async () => {
    const env = createEnvironment(manifestDir);
    const started = deferred();
    env.fetchQueue.push(started);
    env.click(env.opener);
    assert.deepStrictEqual(JSON.parse(env.requests[0].request.body), {});
    started.resolve(response(material({ device_label: '' })));
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-label-row').hidden, true);
  });

  await testCase('public home addresses render public-address guidance without network guidance', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material({ home_address_is_public: true })));
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-network-line').textContent, 'this pairing link uses your public address. expires in 2:05.');
  });

  await testCase('completion names the paired device by its own label', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material({ device_label: '' })));
    env.click(env.opener);
    await settle();
    env.fetchQueue.push(response({ present: true, used: true, device: { cid: 'sha256:aa', display_label: 'studio-mac' } }));
    env.emitLink();
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-success-heading').textContent, '"studio-mac" can now reach your journal');
    assert.strictEqual(env.nodes.get('link-pairing-remove').hidden, false);

    const unnamed = createEnvironment(manifestDir);
    unnamed.fetchQueue.push(response(material({ device_label: '' })));
    unnamed.click(unnamed.opener);
    await settle();
    unnamed.fetchQueue.push(response({ present: true, used: true }));
    unnamed.emitLink();
    await settle();
    assert.strictEqual(unnamed.nodes.get('link-pairing-success-heading').textContent, 'copy-SUCCESS_HEADING_UNNAMED');
    assert.strictEqual(unnamed.nodes.get('link-pairing-remove').hidden, true);
  });

  await testCase('the device type shows its own method and keeps the same link', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-for-phone').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-for-computer').hidden, true);
    assert.strictEqual(env.nodes.get('link-pairing-type-phone').getAttribute('aria-pressed'), 'true');
    env.click(env.nodes.get('link-pairing-type-computer'));
    assert.strictEqual(env.nodes.get('link-pairing-for-phone').hidden, true);
    assert.strictEqual(env.nodes.get('link-pairing-for-computer').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-type-computer').getAttribute('aria-pressed'), 'true');
    assert.strictEqual(env.nodes.get('link-pairing-type-phone').getAttribute('aria-pressed'), 'false');
    assert.strictEqual(env.requests.length, 1);
    assert.strictEqual(env.nodes.get('link-pairing-link-value').textContent, 'https://go.example/p#ALPHANUMERIC');

    const linked = createEnvironment(manifestDir);
    linked.fetchQueue.push(response(material()));
    linked.controller.open('computer');
    await settle();
    assert.strictEqual(linked.dialog.hidden, false);
    assert.strictEqual(linked.nodes.get('link-pairing-for-computer').hidden, false);
    assert.strictEqual(linked.nodes.get('link-pairing-for-phone').hidden, true);
  });

  await testCase('the expiry line counts down while the code is live', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-network-line').textContent, 'this device needs to be on your network (or your VPN) to pair. expires in 2:05.');
    env.advance(6000);
    assert.strictEqual(env.nodes.get('link-pairing-network-line').textContent, 'this device needs to be on your network (or your VPN) to pair. expires in 1:59.');
    env.controller.close();
    assert.strictEqual(env.intervals.size, 0);
  });

  await testCase('a relay link says the device can be anywhere', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material({ relay: true })));
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-network-line').textContent, 'this link pairs through your private network, so the device can be anywhere. expires in 2:05.');
    env.fetchQueue.push(response({ present: true, used: true, device: { cid: 'sha256:aa', display_label: 'phone' } }));
    env.emitLink();
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-success-verify').textContent, 'copy-SUCCESS_VERIFY_NOTE_ANYWHERE');
  });

  await testCase('a same-computer pairing completes with its own note', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response({ reason_code: 'local_network_closed' }, 409));
    env.click(env.opener);
    await settle();
    env.fetchQueue.push(response(material({ link_addresses: ['127.0.0.1:7657'] })));
    env.click(env.nodes.get('link-pairing-this-computer'));
    await settle();
    env.fetchQueue.push(response({ present: true, used: true, device: { cid: 'sha256:aa', display_label: 'solstone' } }));
    env.emitLink();
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-complete').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-success-verify').textContent, 'copy-SUCCESS_VERIFY_NOTE_THIS_COMPUTER');
  });

  await testCase('the journal id disclosure shows only with a value to show', async () => {
    const start = workspace.indexOf('async function loadIdentity() {');
    const end = workspace.indexOf('function clearRefreshError', start);
    assert.notStrictEqual(start, -1);
    assert.notStrictEqual(end, -1);
    for (const [body, hidden] of [
      [{ committed: true, availability: 'unavailable', instance_id: null, mark: null }, true],
      [{ committed: true, availability: 'unavailable', instance_id: 'jid-a', mark: null }, false],
    ]) {
      const disclosure = { hidden: !hidden };
      const idValue = { textContent: '' };
      const section = { hidden: true, querySelector: () => disclosure };
      const context = journalContext({
        document: { getElementById: (id) => ({ 'link-identity-header': section, 'link-identity-id-value': idValue })[id] || null },
        ctx: { read: async () => body },
        window: {},
        validMarkSpec: () => false,
        applyIdentityToAll() {},
      });
      vm.runInContext(quietHelpers(workspace) + workspace.slice(start, end), context, { filename: 'workspace-load-identity.js' });
      await context.loadIdentity();
      assert.strictEqual(disclosure.hidden, hidden);
      assert.strictEqual(idValue.textContent, body.instance_id || '');
    }
  });

  await testCase('the completed card has a mark slot, and the identity renderer fills it', async () => {
    const complete = workspace.match(/<div id="link-pairing-complete"[\s\S]*?<div class="modal-actions">/);
    assert.ok(complete && complete[0].includes('id="link-pairing-success-mark"'));
    const start = workspace.indexOf('function applyIdentityToAll(type, spec) {');
    const end = workspace.indexOf('async function loadIdentity()', start);
    assert.notStrictEqual(start, -1);
    assert.notStrictEqual(end, -1);
    const nodes = new Map(['link-identity-mark', 'link-pairing-identity-mark', 'link-pairing-success-mark'].map((id) => [id, {}]));
    const drawn = [];
    const context = journalContext({
      document: { getElementById: (id) => nodes.get(id) || null },
      renderIdentityMark: (container) => drawn.push(['ready', container]),
      renderUnavailableIdentityMark: (container) => drawn.push(['unavailable', container]),
      renderGenericIdentityMark: (container) => drawn.push(['none', container]),
    });
    vm.runInContext(quietHelpers(workspace) + workspace.slice(start, end), context, { filename: 'workspace-identity.js' });
    for (const type of ['ready', 'unavailable', 'none']) {
      drawn.length = 0;
      context.applyIdentityToAll(type, {});
      assert.ok(drawn.some(([kind, container]) => kind === type && container === nodes.get('link-pairing-success-mark')), type);
    }
  });

  await testCase('didn\'t do this? removes the device it just paired', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    env.fetchQueue.push(response({ present: true, used: true, device: { cid: 'sha256:aa/b', display_label: 'phone' } }));
    env.emitLink();
    await settle();
    env.fetchQueue.push(response({}));
    env.click(env.nodes.get('link-pairing-remove'));
    await settle();
    assert.strictEqual(env.requests[2].url, '/app/network/api/clients/sha256%3Aaa%2Fb');
    assert.strictEqual(env.requests[2].request.method, 'DELETE');
    assert.strictEqual(env.nodes.get('link-pairing-remove').hidden, true);
    assert.strictEqual(env.nodes.get('link-pairing-remove-result').textContent, 'copy-SUCCESS_REMOVED');
    assert.strictEqual(env.removedDevices.length, 1);

    const failed = createEnvironment(manifestDir);
    failed.fetchQueue.push(response(material()));
    failed.click(failed.opener);
    await settle();
    failed.fetchQueue.push(response({ present: true, used: true, device: { cid: 'sha256:aa', display_label: 'phone' } }));
    failed.emitLink();
    await settle();
    failed.fetchQueue.push(response({}, 500));
    failed.click(failed.nodes.get('link-pairing-remove'));
    await settle();
    assert.strictEqual(failed.nodes.get('link-pairing-remove').hidden, false);
    assert.strictEqual(failed.nodes.get('link-pairing-remove-result').textContent, 'copy-SUCCESS_REMOVE_FAIL');
    assert.strictEqual(failed.removedDevices.length, 0);
  });

  await testCase('expires_in 125 formats as 2:05 and arms a 125-second timer', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-network-line').textContent, 'this device needs to be on your network (or your VPN) to pair. expires in 2:05.');
    assert.deepStrictEqual([...env.timers.values()].map(({ delay }) => delay), [125 * 1000]);
  });

  await testCase('relay refusal has no material or expiry', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response({ reason_code: 'relay_pairing_unavailable' }, 503));
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-unavailable').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-check').hidden, true);
    assert.strictEqual(env.timers.size, 0);
  });

  await testCase('notification verifies the nonce status before completing', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    env.fetchQueue.push(response({ present: true, used: true }));
    env.emitLink();
    await settle();
    assert.strictEqual(env.requests[1].url, '/app/network/api/pair/nonce-status?nonce=nonce-a');
    assert.strictEqual(env.nodes.get('link-pairing-complete').hidden, false);
    assert.ok(!env.nodes.get('link-pairing-complete').textContent.includes('abcdef0123456789'));
  });

  await testCase('an unrelated link event leaves an open current nonce incomplete', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    env.fetchQueue.push(response({ present: true, used: false }));
    env.emitLink();
    await settle();
    assert.strictEqual(env.requests[1].url, '/app/network/api/pair/nonce-status?nonce=nonce-a');
    assert.strictEqual(env.nodes.get('link-pairing-material').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-complete').hidden, true);
  });

  await testCase('manual check reports busy and distinguishes used open missing and failed status', async () => {
    const pending = createEnvironment(manifestDir);
    pending.fetchQueue.push(response(material()));
    pending.click(pending.opener);
    await settle();
    const nonceStatus = deferred();
    pending.fetchQueue.push(nonceStatus);
    pending.click(pending.nodes.get('link-pairing-check'));
    // Busy, never disabled, so it keeps focus while the read is out.
    assert.strictEqual(pending.nodes.get('link-pairing-check').disabled, false);
    assert.strictEqual(pending.nodes.get('link-pairing-check').getAttribute('aria-disabled'), 'true');
    assert.strictEqual(pending.nodes.get('link-pairing-check').getAttribute('aria-busy'), 'true');
    nonceStatus.resolve(response({ present: true, used: false }));
    await settle();
    assert.strictEqual(pending.nodes.get('link-pairing-check').getAttribute('aria-disabled'), null);
    assert.strictEqual(pending.nodes.get('link-pairing-check').getAttribute('aria-busy'), null);

    const check = async (status, expectedId) => {
      const env = createEnvironment(manifestDir);
      env.fetchQueue.push(response(material()));
      env.click(env.opener);
      await settle();
      const failedRequest = status instanceof Error ? deferred() : null;
      env.fetchQueue.push(failedRequest || status);
      env.click(env.nodes.get('link-pairing-check'));
      if (failedRequest) failedRequest.reject(status);
      await settle();
      assert.strictEqual(env.nodes.get(expectedId).hidden, false);
    };
    await check(response({ present: true, used: true }), 'link-pairing-complete');
    await check(response({ present: true, used: false }), 'link-pairing-material');
    await check(response({ present: false, used: false }), 'link-pairing-window-closed');
    await check(new Error('offline'), 'link-pairing-unavailable');
  });

  await testCase('malformed material is recoverable without a status request', async () => {
    for (const bad of [
      null,
      [],
      material({ nonce: undefined }),
      material({ nonce: '   ' }),
      material({ nonce: 1 }),
      material({ pair_link: undefined }),
      material({ pair_link: '' }),
      material({ pair_link: 1 }),
      material({ ca_fingerprint: undefined }),
      material({ ca_fingerprint: '' }),
      material({ ca_fingerprint: 1 }),
      material({ expires_in: undefined }),
      material({ expires_in: 0 }),
      material({ expires_in: '125' }),
      material({ device_label: 1 }),
    ]) {
      const env = createEnvironment(manifestDir);
      env.fetchQueue.push(response(bad));
      env.click(env.opener);
      await settle();
      assert.strictEqual(env.nodes.get('link-pairing-unavailable').hidden, false);
      assert.strictEqual(env.requests.length, 1);
      assert.strictEqual(env.nodes.get('link-pairing-check').hidden, true);
    }
    const withoutQr = createEnvironment(manifestDir, { qrcode: false });
    withoutQr.fetchQueue.push(response(material()));
    withoutQr.click(withoutQr.opener);
    await settle();
    assert.strictEqual(withoutQr.nodes.get('link-pairing-unavailable').hidden, false);
  });

  await testCase('stale responses cannot update after close or regeneration', async () => {
    const closed = createEnvironment(manifestDir);
    const first = deferred();
    closed.fetchQueue.push(first);
    closed.click(closed.opener);
    closed.controller.close();
    first.resolve(response(material()));
    await settle();
    assert.strictEqual(closed.dialog.hidden, true);
    assert.strictEqual(closed.nodes.get('link-pairing-material').hidden, true);

    const renewed = createEnvironment(manifestDir);
    const stale = deferred();
    renewed.fetchQueue.push(stale);
    renewed.click(renewed.opener);
    const current = deferred();
    renewed.fetchQueue.push(current);
    renewed.click(renewed.nodes.get('link-pairing-retry'));
    stale.resolve(response(material({ pair_link: 'https://old.example/p#OLD' })));
    current.resolve(response(material({ pair_link: 'https://new.example/p#NEW' })));
    await settle();
    await settle();
    assert.strictEqual(renewed.nodes.get('link-pairing-link-value').textContent, 'https://new.example/p#NEW');
    const nonceClosed = createEnvironment(manifestDir);
    nonceClosed.fetchQueue.push(response(material()));
    nonceClosed.click(nonceClosed.opener);
    await settle();
    const staleAfterClose = deferred();
    nonceClosed.fetchQueue.push(staleAfterClose);
    nonceClosed.click(nonceClosed.nodes.get('link-pairing-check'));
    nonceClosed.controller.close();
    staleAfterClose.resolve(response({ present: true, used: true }));
    await settle();
    assert.strictEqual(nonceClosed.dialog.hidden, true);
    assert.strictEqual(nonceClosed.nodes.get('link-pairing-complete').hidden, true);

    const nonceRenewed = createEnvironment(manifestDir);
    nonceRenewed.fetchQueue.push(response(material()));
    nonceRenewed.click(nonceRenewed.opener);
    await settle();
    const staleAfterRenewal = deferred();
    nonceRenewed.fetchQueue.push(staleAfterRenewal);
    nonceRenewed.click(nonceRenewed.nodes.get('link-pairing-check'));
    const expiry = [...nonceRenewed.timers.values()][0];
    expiry.callback();
    nonceRenewed.fetchQueue.push(response(material({ nonce: 'nonce-next', pair_link: 'https://new.example/p#NEW' })));
    nonceRenewed.click(nonceRenewed.nodes.get('link-pairing-expired-action'));
    await settle();
    staleAfterRenewal.resolve(response({ present: true, used: true }));
    await settle();
    assert.strictEqual(nonceRenewed.nodes.get('link-pairing-material').hidden, false);
    assert.strictEqual(nonceRenewed.nodes.get('link-pairing-link-value').textContent, 'https://new.example/p#NEW');
  });

  await testCase('keyboard operation traps Tab, Escape and cancel restore focus after a re-render', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.opener.focus();
    env.click(env.opener);
    await settle();
    const buttons = env.dialog.querySelectorAll('button');
    const lastVisible = env.nodes.get('link-pairing-material-close');
    assert.strictEqual(env.document.activeElement, buttons[0]);
    lastVisible.focus();
    let prevented = false;
    env.document.emit('keydown', { key: 'Tab', preventDefault() { prevented = true; }, stopPropagation() {} });
    assert.strictEqual(prevented, true);
    assert.strictEqual(env.document.activeElement, buttons[0]);
    env.document.emit('keydown', { key: 'Tab', shiftKey: true, preventDefault() {}, stopPropagation() {} });
    assert.strictEqual(env.document.activeElement, lastVisible);
    env.document.emit('keydown', { key: 'Escape', preventDefault() {}, stopPropagation() {} });
    assert.strictEqual(env.dialog.hidden, true);
    assert.strictEqual(env.document.activeElement, env.opener);
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    env.click(env.nodes.get('link-pairing-material-close'));
    assert.strictEqual(env.dialog.hidden, true);
    assert.strictEqual(env.document.activeElement, env.opener);
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    env.root.removeChild(env.opener);
    env.controller.close();
    assert.strictEqual(env.document.activeElement, env.root);
  });

  await testCase('copy link uses the shared clipboard helper and reports both outcomes', async () => {
    const success = createEnvironment(manifestDir);
    success.fetchQueue.push(response(material()));
    success.click(success.opener);
    await settle();
    success.click(success.nodes.get('link-pairing-copy'));
    await settle();
    assert.deepStrictEqual(success.clipboardWrites, ['https://go.example/p#ALPHANUMERIC']);
    assert.deepStrictEqual(success.toasts, [success.window.LinkCopy.PAIR_LINK_COPY_SUCCESS_TOAST]);

    const failure = createEnvironment(manifestDir, { clipboardResult: false });
    failure.fetchQueue.push(response(material()));
    failure.click(failure.opener);
    await settle();
    failure.click(failure.nodes.get('link-pairing-copy'));
    await settle();
    assert.deepStrictEqual(failure.clipboardWrites, ['https://go.example/p#ALPHANUMERIC']);
    assert.deepStrictEqual(failure.toasts, [failure.window.LinkCopy.PAIR_LINK_COPY_FAIL_TOAST]);
  });

  await testCase('copy bindings are keys with non-empty values, not owner prose', async () => {
    const env = createEnvironment(manifestDir);
    for (const key of REQUIRED_COPY_KEYS) {
      assert.ok(typeof env.window.LinkCopy[key] === 'string' && env.window.LinkCopy[key]);
    }
    for (const key of MARKUP_COPY_KEYS) assert.ok(workspace.includes(`data-copy="${key}"`));
    const emptyState = renderEmptyStateHTML(workspace, env.window.LinkCopy);
    assert.ok(emptyState.includes(env.window.LinkCopy.DEVICE_EMPTY_TITLE));
    assert.ok(emptyState.includes(env.window.LinkCopy.DEVICE_EMPTY_BODY));
    assert.ok(emptyState.includes('data-pairing-action="open"'));
    assert.ok(emptyState.includes(env.window.LinkCopy.DEVICE_PAIR_CTA) || emptyState.includes('DEVICE_PAIR_CTA'));
  });

  await testCase('unpair asks with the unpair copy and removes nothing when declined', async () => {
    const copy = networkCopy;
    const start = workspace.indexOf('function clientNameFor(button) {');
    const end = workspace.indexOf('function landOnDevices', start);
    assert.notStrictEqual(start, -1);
    assert.notStrictEqual(end, -1);
    const asked = [];
    const fetched = [];
    const context = journalContext({
      linkCopy: copy,
      ctx: { disposed: false },
      window: { SolQuestion: { ask: async ({message}) => { asked.push(message); return null; } } },
      confirm: () => { throw new Error('browser confirm is forbidden'); },
      fetch: async (url) => { fetched.push(url); return response({}); },
    });
    vm.runInContext(quietHelpers(workspace) + workspace.slice(start, end), context);
    const button = {
      closest: () => ({ querySelector: () => ({ textContent: 'suze' }) }),
    };
    await vm.runInContext('unpairClient', context)('sha256:delivered', button);
    assert.strictEqual(asked.length, 1);
    assert.ok(asked[0].includes('suze'), 'the question names the device');
    assert.ok(asked[0].includes('memories already in your journal stay safe'), 'the question reassures journal memories stay safe');
    assert.deepStrictEqual(fetched, [], 'declining unpairs nothing');
  });

  await testCase('G3-208: only a never-delivered row offers forget, and it asks in place', async () => {
    const start = workspace.indexOf('const CHECK_IN_NOTE =');
    const end = workspace.indexOf('function renderClients', start);
    assert.notStrictEqual(start, -1);
    assert.notStrictEqual(end, -1);
    globalThis.relativeTime = () => '2 months';
    const context = journalContext({
      window: { NetworkRender: require(activeAsset), JournalFormat: { timestamp: () => 'Sep 1, 11:52 PM', day: () => 'Jul 2' } },
      clientsList: { addEventListener() {} },
      escapeHtml: (value) => String(value).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;').replace(/'/g, '&#39;'),
    });
    vm.runInContext(quietHelpers(workspace) + workspace.slice(start, end), context);

    const never = {
      cid: 'sha256:never', display_label: 'SOL-WINBUILD (2)', state: 'disconnected',
      capture_state: 'no_capture', last_seen_at: null, last_accepted_ingest_at: null,
      paired_at: '2026-07-02T18:23:01Z', failing: false,
    };
    const delivered = { ...never, cid: 'sha256:delivered', display_label: 'suze', capture_state: 'offline', last_accepted_ingest_at: '2026-09-05T13:32:25Z' };

    const neverHtml = vm.runInContext(`clientCardHTML(${JSON.stringify(never)})`, context);
    assert.ok(neverHtml.includes('forget this device'), 'the never-delivered row offers forget');
    assert.ok(
      neverHtml.includes('forget SOL-WINBUILD (2)? it will need to pair again to add anything.'),
      'the confirm names the device and states the consequence',
    );
    assert.ok(neverHtml.includes('class="client-forget-confirm" hidden'), 'the confirm is in-page and starts closed');
    assert.ok(!/confirm\(/.test(neverHtml), 'the confirm is not a browser dialog');
    // G3-305: one destructive action per row. The never-delivered row's only way
    // to remove the device is forget; unpair is not also offered underneath it.
    assert.ok(!neverHtml.includes('unpairClient('), 'a never-delivered row is not also offered unpair');

    const deliveredHtml = vm.runInContext(`clientCardHTML(${JSON.stringify(delivered)})`, context);
    assert.ok(!deliveredHtml.includes('forget this device'), 'a device that has delivered is not offered forget');
    assert.ok(deliveredHtml.includes('unpair'), 'a delivering device keeps its unpair action');

    // G3-306: both times are labelled values in the disclosure, and the sentence
    // that separates them is visible text rather than a title= tooltip.
    assert.ok(deliveredHtml.includes('<dt>last added</dt>'), 'the disclosure labels last added');
    assert.ok(deliveredHtml.includes('<dt>last check-in</dt>'), 'the disclosure labels last check-in');
    assert.ok(deliveredHtml.includes('class="client-stat-note"'), 'the distinction is visible text');
    assert.ok(!/<dt title=/.test(deliveredHtml), 'no hover-only term hint remains');

    assert.ok(
      workspace.includes('/app/network/api/devices/${encodeURIComponent(cid)}/forget'),
      'forget posts to the guarded route, not the general unpair route',
    );
  });

  await testCase('device labels preserve drafts and serialize writes while polls advance metadata', async () => {
    const { createClientLabels } = require(activeAsset);
    const requests = [];
    const pending = deferred();
    const labels = createClientLabels({ request: (cid, label) => { requests.push({ cid, label }); return pending.promise; }, changed() {} });
    const row = { cid: 'device-a', owner_label: null, display_label: 'reported', description_revision: 1 };
    labels.receive([row]);
    assert.strictEqual(labels.editor(row.cid).draft, '');
    labels.input(row.cid, 'chosen');
    labels.receive([{ ...row, description_revision: 2, reported: { name: 'new report' } }]);
    assert.strictEqual(labels.editor(row.cid).draft, 'chosen');
    const saving = labels.save(row.cid);
    await labels.save(row.cid, true);
    assert.deepStrictEqual(requests, [{ cid: 'device-a', label: 'chosen' }]);
    pending.resolve({ protocol_version: 1, revision: 3, owner_label: 'chosen', display_label: 'chosen', reported: { name: 'new report' } });
    await saving;
    const result = labels.receive([row]);
    assert.strictEqual(result[0].display_label, 'chosen');
    assert.strictEqual(result[0].reported.name, 'new report');
    assert.strictEqual(labels.editor(row.cid).pending, false);
  });

  await testCase('late saves cannot recreate removed devices or replace newer owner edits', async () => {
    const { createClientLabels } = require(activeAsset);
    for (const removed of [false, true]) {
      const pending = deferred();
      const labels = createClientLabels({ request: () => pending.promise, changed() {} });
      const row = { cid: 'a', owner_label: null, display_label: 'reported', description_revision: 1 };
      labels.receive([row]); labels.input('a', 'old save');
      const saving = labels.save('a');
      labels.receive(removed ? [] : [{ ...row, owner_label: 'newer edit', display_label: 'newer edit', description_revision: 5 }]);
      pending.resolve({ protocol_version: 1, revision: 2, owner_label: 'old save', display_label: 'old save' });
      await saving;
      if (removed) assert.strictEqual(labels.editor('a'), undefined);
      else assert.strictEqual(labels.editor('a').row.display_label, 'newer edit');
    }
  });

  await testCase('clear writes null; errors preserve drafts; authority and validation prevent writes', async () => {
    const { createClientLabels } = require(activeAsset);
    let status = 503;
    const requests = [];
    const labels = createClientLabels({ request: async (cid, label) => {
      requests.push(label);
      if (status) throw { status };
      return { protocol_version: 1, revision: 2, owner_label: label, display_label: label || 'reported' };
    }, changed() {} });
    const row = { cid: 'a', owner_label: 'custom', display_label: 'custom', description_revision: 1 };
    labels.receive([row]);
    labels.input('a', '🪨'.repeat(21));
    await labels.save('a');
    assert.deepStrictEqual(requests, []);

    labels.input('a', 'draft');
    await labels.save('a');
    assert.strictEqual(labels.editor('a').draft, 'draft');
    assert.strictEqual(labels.editor('a').row.display_label, 'custom');
    assert.ok(labels.editor('a').message.includes("couldn't confirm"));
    labels.receive([row]);
    assert.strictEqual(labels.editor('a').draft, 'draft');

    status = 0;
    await labels.save('a', true);
    assert.deepStrictEqual(requests, ['draft', null]);
    assert.strictEqual(labels.editor('a').row.display_label, 'reported');

    labels.input('a', 'forbidden');
    status = 403;
    await labels.save('a');
    assert.strictEqual(labels.editor('a').draft, 'forbidden');
    assert.strictEqual(labels.editor('a').message, "couldn't confirm the save. check the current name before trying again.");

    status = 0;
    labels.input('a', 'allowed');
    await labels.save('a');
    assert.deepStrictEqual(requests, ['draft', null, 'forbidden', 'allowed']);
    assert.strictEqual(labels.editor('a').row.display_label, 'allowed');
    assert.strictEqual(labels.editor('a').message, 'saved.');
  });

  await testCase('table-driven refusal matrix verifies all refusal outcomes', async () => {
    const table = [
      {
        name: '403 paired device',
        response: response({ error: 'forbidden' }, 403),
        expectedBodyKey: 'PAIR_START_PAIRED_DEVICE_BODY',
        regenVisible: false,
        repairVisible: false,
        disableVisible: false,
      },
      {
        name: '400 no usable local address',
        response: response({ detail: 'no usable local address is available for pairing' }, 400),
        expectedBodyKey: 'PAIR_ERROR_BODY',
        regenVisible: true,
        regenKey: 'CHECK_AGAIN_LABEL',
        repairVisible: false,
        disableVisible: false,
      },
      {
        name: '400 no usable local address via refusal_code with localized detail',
        response: response({
          reason_code: 'pairing_request_invalid',
          refusal_code: 'no_local_address',
          detail: '[localized no-address refusal]',
        }, 400),
        expectedBodyKey: 'PAIR_ERROR_BODY',
        regenVisible: true,
        regenKey: 'CHECK_AGAIN_LABEL',
        repairVisible: false,
        disableVisible: false,
      },
      {
        name: '400 pairing_key_invalid',
        response: response({ reason_code: 'pairing_key_invalid' }, 400),
        expectedBodyKey: 'PAIR_START_FAIL_BODY',
        regenVisible: true,
        regenKey: 'PRIVATE_LINK_RETRY_CTA',
        repairVisible: false,
        disableVisible: false,
      },
      {
        name: '400 pairing_request_invalid (role is invalid)',
        response: response({ reason_code: 'pairing_request_invalid', detail: 'role is invalid' }, 400),
        expectedBodyKey: 'PAIR_START_FAIL_BODY',
        regenVisible: true,
        regenKey: 'PRIVATE_LINK_RETRY_CTA',
        repairVisible: false,
        disableVisible: false,
      },
      {
        name: '503 relay_pairing_unavailable',
        response: response({ reason_code: 'relay_pairing_unavailable' }, 503),
        expectedBodyKey: 'PRIVATE_LINK_NEEDS_REPAIR',
        regenVisible: false,
        repairVisible: true,
        repairKey: 'SPL_NOT_ENROLLED_REPAIR_CTA',
        disableVisible: true,
        disableKey: 'PRIVATE_LINK_DISABLE_CTA',
      },
      {
        name: '503 relay_pairing_registration_refused',
        response: response({ reason_code: 'relay_pairing_registration_refused' }, 503),
        expectedBodyKey: 'PRIVATE_LINK_NEEDS_REPAIR',
        regenVisible: false,
        repairVisible: true,
        repairKey: 'SPL_NOT_ENROLLED_REPAIR_CTA',
        disableVisible: true,
        disableKey: 'PRIVATE_LINK_DISABLE_CTA',
      },
      {
        name: '504 timeout',
        response: response({ error: 'timeout' }, 504),
        expectedBodyKey: 'PRIVATE_LINK_TIMEOUT_BODY',
        regenVisible: true,
        regenKey: 'PRIVATE_LINK_RETRY_CTA',
        repairVisible: false,
        disableVisible: false,
      },
      {
        name: '500 internal error',
        response: response({ error: 'internal' }, 500),
        expectedBodyKey: 'PAIR_START_FAIL_BODY',
        regenVisible: true,
        regenKey: 'PRIVATE_LINK_RETRY_CTA',
        repairVisible: false,
        disableVisible: false,
      },
      {
        name: '502 relay_pairing_tunnel_instance_mismatch',
        response: response({ reason_code: 'relay_pairing_tunnel_instance_mismatch' }, 502),
        expectedBodyKey: 'PAIR_START_FAIL_BODY',
        regenVisible: true,
        regenKey: 'PRIVATE_LINK_RETRY_CTA',
        repairVisible: false,
        disableVisible: false,
      },
      {
        name: '410 window closed',
        response: response({ error: 'gone' }, 410),
        panel: 'link-pairing-window-closed',
      },
      {
        name: 'network error catch-all',
        error: new Error('network failure'),
        expectedBodyKey: 'PAIR_START_FAIL_BODY',
        regenVisible: true,
        regenKey: 'PRIVATE_LINK_RETRY_CTA',
        repairVisible: false,
        disableVisible: false,
      },
    ];

    const row503a = table.find((r) => r.name === '503 relay_pairing_unavailable');
    const row503b = table.find((r) => r.name === '503 relay_pairing_registration_refused');
    assert.ok(row503a && row503b);
    assert.strictEqual(row503a.expectedBodyKey, row503b.expectedBodyKey);
    assert.strictEqual(row503a.expectedBodyKey, 'PRIVATE_LINK_NEEDS_REPAIR');

    for (const row of table) {
      const env = createEnvironment(manifestDir);
      if (row.error) {
        const fetchDef = deferred();
        env.fetchQueue.push(fetchDef);
        env.click(env.opener);
        fetchDef.reject(row.error);
      } else {
        env.fetchQueue.push(row.response);
        env.click(env.opener);
      }
      await settle();

      if (row.name.startsWith('403')) {
        assert.strictEqual(env.headerOpener.hidden, false, 'headerOpener remains visible on 403');
        assert.ok(env.headerOpener.parentElement !== null, 'headerOpener remains connected on 403');
      }

      if (row.panel) {
        assert.strictEqual(env.nodes.get(row.panel).hidden, false, `${row.name} panel`);
        assert.strictEqual(env.nodes.get('link-pairing-unavailable').hidden, true, `${row.name} unavailable hidden`);
      } else {
        const unavailable = env.nodes.get('link-pairing-unavailable');
        assert.strictEqual(unavailable.hidden, false, `${row.name} unavailable visible`);
        const p = unavailable.querySelector('p');
        assert.strictEqual(p.getAttribute('data-copy'), row.expectedBodyKey, `${row.name} body key`);
        assert.strictEqual(p.textContent, env.window.LinkCopy[row.expectedBodyKey], `${row.name} body text`);

        const regen = unavailable.querySelector('[data-pairing-action="regenerate"]');
        assert.strictEqual(regen.hidden, !row.regenVisible, `${row.name} regen visibility`);
        if (row.regenVisible) {
          assert.strictEqual(regen.getAttribute('data-copy'), row.regenKey, `${row.name} regen copy key`);
          assert.strictEqual(regen.textContent, env.window.LinkCopy[row.regenKey], `${row.name} regen copy text`);
        }

        const repair = unavailable.querySelector('[data-pairing-action="private-link-repair"]');
        assert.strictEqual(repair.hidden, !row.repairVisible, `${row.name} repair visibility`);
        if (row.repairVisible) {
          assert.strictEqual(repair.getAttribute('data-copy'), row.repairKey, `${row.name} repair copy key`);
          assert.strictEqual(repair.textContent, env.window.LinkCopy[row.repairKey], `${row.name} repair copy text`);
        }

        const disable = unavailable.querySelector('[data-pairing-action="private-link-disable"]');
        assert.strictEqual(disable.hidden, !row.disableVisible, `${row.name} disable visibility`);
        if (row.disableVisible) {
          assert.strictEqual(disable.getAttribute('data-copy'), row.disableKey, `${row.name} disable copy key`);
          assert.strictEqual(disable.textContent, env.window.LinkCopy[row.disableKey], `${row.name} disable copy text`);
        }
      }
    }
  });

  await testCase('AC1: workspace.html header pairing action is in devices section outside clientsList', async () => {
    const sectionStart = workspace.indexOf('<section aria-label="devices">');
    assert.ok(sectionStart !== -1, 'devices section exists');
    const listStart = workspace.indexOf('id="clientsList"', sectionStart);
    assert.ok(listStart !== -1, 'clientsList exists after devices section start');
    const slice = workspace.slice(sectionStart, listStart);
    assert.ok(slice.includes('data-pairing-action="open"'), 'pairing action open in header slice');
    assert.ok(slice.includes('data-copy="DEVICE_PAIR_CTA"'), 'DEVICE_PAIR_CTA copy in header slice');
  });

  await testCase('AC2: headerOpener initiates pairing when clientsList shows error surface with no pairing action', async () => {
    const env = createEnvironment(manifestDir);
    const clientsList = env.nodes.get('clientsList');
    assert.ok(clientsList);
    assert.strictEqual(clientsList.querySelectorAll('[data-pairing-action]').length, 0);
    env.fetchQueue.push(response(material()));
    env.headerOpener.focus();
    env.click(env.headerOpener);
    await settle();
    assert.strictEqual(env.dialog.hidden, false);
    assert.strictEqual(env.requests.length, 1);
    assert.strictEqual(env.requests[0].url, '/app/network/pair-start');
  });

  await testCase('AC4: required element ids from initPairingCeremony exist in workspace.html source', async () => {
    const networkJsSource = fs.readFileSync(activeAsset, 'utf8');
    const initStart = networkJsSource.indexOf('function initPairingCeremony(');
    assert.ok(initStart !== -1);
    const elementsEnd = networkJsSource.indexOf('const ceremony = {', initStart);
    assert.ok(elementsEnd !== -1);
    const slice = networkJsSource.slice(initStart, elementsEnd);
    const idMatches = [...slice.matchAll(/findById\(documentRef,\s*'([^']+)'\)/g)].map((m) => m[1]);
    assert.ok(idMatches.length > 0, 'initPairingCeremony looks up its elements by id');
    for (const type of ['phone', 'computer']) {
      idMatches.push(`link-pairing-type-${type}`, `link-pairing-for-${type}`);
    }
    for (const id of idMatches) {
      assert.ok(workspace.includes(`id="${id}"`), `workspace.html contains id="${id}"`);
    }
    // The block the this-computer view hides on windows holds the linux note and its commands.
    const linuxBlock = workspace.match(/<div class="link-pairing-linux">([\s\S]*?)<div id="link-pairing-addresses"/);
    assert.ok(linuxBlock, 'workspace.html wraps the linux commands in .link-pairing-linux');
    assert.ok(linuxBlock[1].includes('data-copy="COMPUTER_LINUX_NOTE"'));
    assert.ok(linuxBlock[1].includes('systemctl --user'));
  });

  await testCase('header opener opens ceremony and restores opener focus on close', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response(material()));
    env.headerOpener.focus();
    env.click(env.headerOpener);
    await settle();
    assert.strictEqual(env.dialog.hidden, false);
    assert.strictEqual(env.requests[0].url, '/app/network/pair-start');
    env.controller.close();
    await settle();
    assert.strictEqual(env.dialog.hidden, true);
    assert.strictEqual(env.document.activeElement, env.headerOpener);
  });

  await testCase('409 local_network_closed offers the network or the relay, never a retry', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response({ reason_code: 'local_network_closed' }, 409));
    env.click(env.opener);
    await settle();
    const unavailable = env.nodes.get('link-pairing-unavailable');
    assert.strictEqual(unavailable.hidden, false);
    const p = unavailable.querySelector('p');
    assert.strictEqual(p.getAttribute('data-copy'), 'PAIR_LOCAL_NETWORK_CLOSED_BODY');
    assert.strictEqual(p.textContent, env.window.LinkCopy.PAIR_LOCAL_NETWORK_CLOSED_BODY);
    assert.strictEqual(unavailable.querySelector('[data-pairing-action="regenerate"]').hidden, true);
    const open = env.nodes.get('link-pairing-local-network');
    assert.strictEqual(open.hidden, false);
    assert.strictEqual(open.textContent, env.window.LinkCopy.LOCAL_NETWORK_OPEN_CTA);
    const relay = env.nodes.get('link-pairing-repair');
    assert.strictEqual(relay.hidden, false);
    assert.strictEqual(relay.getAttribute('data-copy'), 'MODE_HOSTED_SETUP_CTA');
    assert.strictEqual(env.nodes.get('link-pairing-disable').hidden, true);
    const here = env.nodes.get('link-pairing-this-computer');
    assert.strictEqual(here.hidden, false);
    assert.strictEqual(here.textContent, env.window.LinkCopy.PAIR_THIS_COMPUTER_CTA);
  });

  await testCase('on windows the closed-network ask says the system may ask too', async () => {
    const env = createEnvironment(manifestDir, { windowsAsks: true });
    env.fetchQueue.push(response({ reason_code: 'local_network_closed' }, 409));
    env.click(env.opener);
    await settle();
    const p = env.nodes.get('link-pairing-unavailable').querySelector('p');
    assert.strictEqual(p.textContent, 'copy-PAIR_LOCAL_NETWORK_CLOSED_BODY copy-LOCAL_NETWORK_WINDOWS_ASKS_NOTE');
  });

  await testCase('unsupported host keeps other-device recovery and refuses same-computer action', async () => {
    const env = createEnvironment(manifestDir, {canPairThisComputer: false});
    env.fetchQueue.push(response({reason_code: 'local_network_closed'}, 409));
    env.click(env.opener);
    await settle();
    const here = env.nodes.get('link-pairing-this-computer');
    assert.strictEqual(here.hidden, true);
    assert.strictEqual(env.nodes.get('link-pairing-unavailable').querySelector('p').getAttribute('data-copy'), 'PAIR_LOCAL_NETWORK_CLOSED_WITHOUT_LOCAL_BODY');
    assert.strictEqual(env.nodes.get('link-pairing-local-network').hidden, false);
    const before = env.requests.length;
    env.click(here);
    await settle();
    assert.strictEqual(env.requests.length, before);
  });

  await testCase('paired 409 local_network_closed uses paired copy, omits windows prompt, and blocks hidden actions', async () => {
    for (const canPairThisComputer of [true, false]) {
      const env = createEnvironment(manifestDir, {
        canChangeLocalNetwork: false,
        canPairThisComputer,
        windowsAsks: true,
      });
      env.fetchQueue.push(response({ reason_code: 'local_network_closed' }, 409));
      env.click(env.opener);
      await settle();
      const unavailable = env.nodes.get('link-pairing-unavailable');
      const p = unavailable.querySelector('p');
      assert.strictEqual(p.getAttribute('data-copy'), 'PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY');
      assert.strictEqual(p.textContent, env.window.LinkCopy.PAIR_LOCAL_NETWORK_CLOSED_PAIRED_BODY);
      assert.ok(!p.textContent.includes(env.window.LinkCopy.LOCAL_NETWORK_WINDOWS_ASKS_NOTE));
      assert.strictEqual(env.nodes.get('link-pairing-local-network').hidden, true);
      assert.strictEqual(env.nodes.get('link-pairing-this-computer').hidden, true);
      assert.strictEqual(env.nodes.get('link-pairing-repair').hidden, false);
      assert.strictEqual(env.nodes.get('link-pairing-repair').getAttribute('data-copy'), 'MODE_HOSTED_SETUP_CTA');
      const before = env.requests.length;
      env.click(env.nodes.get('link-pairing-local-network'));
      env.click(env.nodes.get('link-pairing-this-computer'));
      await settle();
      assert.strictEqual(env.localNetworkOpens.length, 0);
      assert.strictEqual(env.requests.length, before);
    }
  });

  await testCase('pairing the app on this computer asks for a same-computer link', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response({ reason_code: 'local_network_closed' }, 409));
    env.click(env.opener);
    await settle();
    env.fetchQueue.push(response(material({ link_addresses: ['127.0.0.1:7657'] })));
    env.click(env.nodes.get('link-pairing-this-computer'));
    await settle();
    const last = env.requests[env.requests.length - 1];
    assert.ok(last.url.endsWith('/pair-start'));
    assert.strictEqual(JSON.parse(last.request.body).same_machine, true);
    assert.strictEqual(env.nodes.get('link-pairing-material').hidden, false);
    assert.ok(env.nodes.get('link-pairing-network-line').textContent.startsWith('this link works only for the solstone app on this computer.'));

    // Assert after same-machine material is showing:
    assert.strictEqual(env.nodes.get('link-pairing-for-computer').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-for-phone').hidden, true);
    assert.strictEqual(env.nodes.get('link-pairing-type-computer').getAttribute('aria-pressed'), 'true');
    const typeChooser = env.dialog.querySelector('.link-pairing-type');
    assert.ok(typeChooser && typeChooser.hidden === true);
    const visibleSteps = env.nodes.get('link-pairing-for-computer').querySelectorAll('li').filter((li) => !li.hidden);
    assert.strictEqual(visibleSteps[0]?.getAttribute('data-copy'), 'THIS_COMPUTER_STEP_1');
    assert.strictEqual(env.nodes.get('link-pairing-this-computer-app-finds').hidden, false);
    assert.ok(env.nodes.get('link-pairing-for-computer').querySelectorAll('li').some((li) => li.getAttribute('data-copy') === 'COMPUTER_STEP_2'));
    assert.ok(env.nodes.get('link-pairing-for-computer').querySelector('[data-copy="COMPUTER_LINUX_NOTE"]') !== null);
    assert.strictEqual(env.nodes.get('link-pairing-computer-linux').hidden, false);

    // While same-machine material is showing, activate data-pairing-action="regenerate"
    env.fetchQueue.push(response(material({ link_addresses: ['127.0.0.1:7657'] })));
    env.click(env.nodes.get('link-pairing-expired-action'));
    await settle();
    const regenReq = env.requests[env.requests.length - 1];
    assert.ok(regenReq.url.endsWith('/pair-start'));
    assert.strictEqual(JSON.parse(regenReq.request.body).same_machine, true);
    assert.strictEqual(env.dialog.querySelector('.link-pairing-type').hidden, true);
    const regenVisibleSteps = env.nodes.get('link-pairing-for-computer').querySelectorAll('li').filter((li) => !li.hidden);
    assert.strictEqual(regenVisibleSteps[0]?.getAttribute('data-copy'), 'THIS_COMPUTER_STEP_1');

    // A fresh open asks for an ordinary link again.
    env.click(env.nodes.get('link-pairing-close'));
    await settle();
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    const reopened = env.requests[env.requests.length - 1];
    assert.strictEqual(JSON.parse(reopened.request.body).same_machine, undefined);
    assert.strictEqual(env.dialog.querySelector('.link-pairing-type').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-type-phone').getAttribute('aria-pressed'), 'true');

    // Select phone, enter same-machine, close(), open() again: chooser visible and phone aria-pressed true
    env.click(env.nodes.get('link-pairing-type-phone'));
    assert.strictEqual(env.nodes.get('link-pairing-type-phone').getAttribute('aria-pressed'), 'true');
    env.fetchQueue.push(response(material({ link_addresses: ['127.0.0.1:7657'] })));
    env.click(env.nodes.get('link-pairing-this-computer'));
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-type-computer').getAttribute('aria-pressed'), 'true');
    assert.strictEqual(env.dialog.querySelector('.link-pairing-type').hidden, true);

    env.click(env.nodes.get('link-pairing-close'));
    await settle();
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.dialog.querySelector('.link-pairing-type').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-type-phone').getAttribute('aria-pressed'), 'true');
  });

  await testCase('on windows the this-computer view leaves out the linux commands', async () => {
    const env = createEnvironment(manifestDir, { windowsAsks: true });
    env.fetchQueue.push(response({ reason_code: 'local_network_closed' }, 409));
    env.click(env.opener);
    await settle();
    env.fetchQueue.push(response(material({ link_addresses: ['127.0.0.1:7657'] })));
    env.click(env.nodes.get('link-pairing-this-computer'));
    await settle();
    assert.strictEqual(env.nodes.get('link-pairing-for-computer').hidden, false);
    const visibleSteps = env.nodes.get('link-pairing-for-computer').querySelectorAll('li').filter((li) => !li.hidden);
    assert.strictEqual(visibleSteps[0]?.getAttribute('data-copy'), 'THIS_COMPUTER_STEP_1');
    assert.strictEqual(env.nodes.get('link-pairing-computer-linux').hidden, true);

    // Another computer may run linux, so its view keeps them.
    env.click(env.nodes.get('link-pairing-close'));
    await settle();
    env.fetchQueue.push(response(material()));
    env.click(env.opener);
    await settle();
    env.click(env.nodes.get('link-pairing-type-computer'));
    assert.strictEqual(env.nodes.get('link-pairing-for-computer').hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-computer-linux').hidden, false);
  });

  await testCase('opening the local network from the dialog asks for a new code', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response({ reason_code: 'local_network_closed' }, 409));
    env.click(env.opener);
    await settle();
    env.fetchQueue.push(response(material()));
    env.click(env.nodes.get('link-pairing-local-network'));
    await settle();
    assert.strictEqual(env.localNetworkOpens.length, 1);
    assert.strictEqual(env.dialog.hidden, false);
    assert.strictEqual(env.nodes.get('link-pairing-material').hidden, false);
  });

  await testCase('a failed local network change says so and stays put', async () => {
    const env = createEnvironment(manifestDir, { localNetworkOpenResult: false });
    env.fetchQueue.push(response({ reason_code: 'local_network_closed' }, 409));
    env.click(env.opener);
    await settle();
    env.click(env.nodes.get('link-pairing-local-network'));
    await settle();
    const p = env.nodes.get('link-pairing-unavailable').querySelector('p');
    assert.strictEqual(p.getAttribute('data-copy'), 'LOCAL_NETWORK_FAILED');
    assert.strictEqual(env.nodes.get('link-pairing-unavailable').hidden, false);
  });

  await testCase('503 repair button closes dialog and invokes onPrivateLinkRepair callback', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response({ reason_code: 'relay_pairing_unavailable' }, 503));
    env.click(env.opener);
    await settle();
    const repair = env.nodes.get('link-pairing-repair');
    assert.strictEqual(repair.hidden, false);
    env.click(repair);
    await settle();
    assert.strictEqual(env.dialog.hidden, true);
    assert.strictEqual(env.repairs.length, 1);
  });

  await testCase('503 disable button closes dialog and invokes onPrivateLinkDisable callback', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response({ reason_code: 'relay_pairing_unavailable' }, 503));
    env.click(env.opener);
    await settle();
    const disable = env.nodes.get('link-pairing-disable');
    assert.strictEqual(disable.hidden, false);
    env.click(disable);
    await settle();
    assert.strictEqual(env.dialog.hidden, true);
    assert.strictEqual(env.disables.length, 1);
  });

  await testCase('403 response keeps dialog open with paired device copy and no retry', async () => {
    const env = createEnvironment(manifestDir);
    env.fetchQueue.push(response({ error: 'forbidden' }, 403));
    env.click(env.opener);
    await settle();
    assert.strictEqual(env.dialog.hidden, false);
    const unavailable = env.nodes.get('link-pairing-unavailable');
    assert.strictEqual(unavailable.hidden, false);
    assert.strictEqual(unavailable.querySelector('p').textContent, env.window.LinkCopy.PAIR_START_PAIRED_DEVICE_BODY);
    assert.strictEqual(unavailable.querySelector('[data-pairing-action="regenerate"]').hidden, true);
    assert.strictEqual(unavailable.querySelector('[data-pairing-action="private-link-repair"]').hidden, true);
    assert.strictEqual(unavailable.querySelector('[data-pairing-action="private-link-disable"]').hidden, true);
  });

  await testCase('AC10: workspace html and scripts satisfy private-link disable contract', async () => {
    assert.ok(workspace.includes('id="link-private-link-not-enrolled-disable"'));
    const disableIdMatches = workspace.match(/id="link-private-link-disable"/g);
    assert.strictEqual(disableIdMatches ? disableIdMatches.length : 0, 1);
    assert.ok(workspace.includes("querySelectorAll('.link-private-link-disable')"));
    assert.ok(workspace.includes('data-pairing-action="private-link-repair"'));
    assert.ok(workspace.includes('data-pairing-action="private-link-disable"'));
    assert.ok(workspace.includes('data-pairing-action="open"'));
  });

  await testCase('active asset pin distinguishes the network ceremony from retired link init', async () => {
    assert.ok(activeAsset.endsWith('/assets/network/network.js'));
    assert.ok(workspace.includes('/app/network/static/network.js'));
    assert.ok(fs.readFileSync(activeAsset, 'utf8').includes('initPairingCeremony'));
    assert.ok(!fs.readFileSync(retiredAsset, 'utf8').includes('initPairingCeremony'));
    assert.ok(workspace.includes('role="dialog" aria-modal="true"'));
    assert.ok(workspace.includes('id="link-device-label"'));
  });

  await testCase('AC6: workspace html markup and network_copy satisfy unusable home address contract', async () => {
    assert.ok(workspace.includes('id="link-home-address-unusable"'), 'link-home-address-unusable id present');
    assert.ok(workspace.includes('data-copy="REACH_HOME_ADDRESS_UNUSABLE"'), 'REACH_HOME_ADDRESS_UNUSABLE data-copy present');
    assert.ok(
      typeof networkCopy.REACH_HOME_ADDRESS_UNUSABLE === 'string' && networkCopy.REACH_HOME_ADDRESS_UNUSABLE,
      'REACH_HOME_ADDRESS_UNUSABLE has a value'
    );
    assert.ok(!networkCopy.REACH_HOME_ADDRESS_UNUSABLE.includes('{port}'), 'no {port} template in copy');
  });

  await testCase('address rows bind their labels to the device-address copy keys', async () => {
    assert.ok(workspace.includes('data-copy="REACH_DEVICE_ADDRESSES_LABEL"'));
    assert.ok(workspace.includes('data-local-label:REACH_DEVICE_ADDRESS_LOCAL; data-vpn-label:REACH_DEVICE_ADDRESS_VPN'));
  });

  await testCase('renderDeviceAddresses labels lan and ula as local network and vpn as VPN', async () => {
    const makeNode = (tagName) => ({
      tagName,
      className: '',
      textContent: '',
      children: [],
      appendChild(child) { this.children.push(child); return child; },
    });
    const deviceAddressesEl = {
      ...makeNode('DD'),
      dataset: { localLabel: 'local network', vpnLabel: 'VPN' },
    };
    Object.defineProperty(deviceAddressesEl, 'textContent', {
      get() { return ''; },
      set() { deviceAddressesEl.children = []; },
    });
    const deviceAddressesRow = { hidden: true };
    const start = workspace.indexOf('function renderDeviceAddresses(');
    const end = workspace.indexOf('let homeCandidatePending', start);
    assert.notStrictEqual(start, -1);
    assert.notStrictEqual(end, -1);
    const context = journalContext({
      document: {
        createElement: makeNode,
        createTextNode: (text) => ({ tagName: '#text', textContent: text }),
      },
      deviceAddressesEl,
      deviceAddressesRow,
    });
    vm.runInContext(quietHelpers(workspace) + workspace.slice(start, end), context, { filename: 'workspace-device-addresses.js' });
    const lines = () => deviceAddressesEl.children.map(
      (item) => item.children.map((child) => child.textContent).join(''),
    );

    context.renderDeviceAddresses([
      { address: '192.168.1.20:7657', scope: 'lan' },
      { address: '[fd00::1]:7657', scope: 'ula' },
      { address: '10.8.0.2:7657', scope: 'vpn' },
    ]);
    assert.strictEqual(deviceAddressesRow.hidden, false);
    assert.deepStrictEqual(lines(), [
      '192.168.1.20:7657 · local network',
      '[fd00::1]:7657 · local network',
      '10.8.0.2:7657 · VPN',
    ]);

    context.renderDeviceAddresses([]);
    assert.strictEqual(deviceAddressesRow.hidden, true);
    assert.deepStrictEqual(lines(), []);
  });

  await testCase('AC7: renderHomeAddress displays unusable note when present and hides when clean', async () => {
    const copy = {
      REACH_HOME_ADDRESS_UNUSABLE: "this saved address can't be used for pairing.",
    };
    const makeMockElement = (id, dataset = {}) => ({
      id,
      textContent: '',
      hidden: true,
      value: '',
      dataset,
    });
    const elements = {
      homeAddressEl: makeMockElement('link-home-address'),
      homeAddressRow: makeMockElement('link-home-address-row'),
      hostAddressInput: makeMockElement('link-host-address-input'),
      hostAddressError: makeMockElement('link-host-address-error'),
      homeAddressUnusable: makeMockElement('link-home-address-unusable', { copy: 'REACH_HOME_ADDRESS_UNUSABLE' }),
    };

    const start = workspace.indexOf('function renderHomeAddress(');
    const end = workspace.indexOf('function renderReach', start);
    assert.notStrictEqual(start, -1);
    assert.notStrictEqual(end, -1);
    const context = journalContext({
      linkCopy: copy,
      window: {},
      document: { activeElement: null },
      hostAddressTyped: false,
      ...elements,
    });
    vm.runInContext(quietHelpers(workspace) + workspace.slice(start, end), context, { filename: 'workspace-home-address.js' });

    // With unusable address
    context.renderHomeAddress({
      home_address: '169.254.1.1:7657',
      home_address_unusable: 'REACH_HOME_ADDRESS_UNUSABLE',
    });
    assert.strictEqual(elements.homeAddressRow.hidden, false);
    assert.strictEqual(elements.homeAddressEl.textContent, '169.254.1.1:7657');
    assert.strictEqual(elements.hostAddressInput.value, '169.254.1.1:7657');
    assert.strictEqual(elements.homeAddressUnusable.hidden, false);
    assert.strictEqual(elements.homeAddressUnusable.textContent, "this saved address can't be used for pairing.");
    assert.ok(!elements.homeAddressUnusable.textContent.includes('{port}'));
    assert.strictEqual(elements.hostAddressError.textContent, '');

    // With clean/valid address
    context.renderHomeAddress({
      home_address: '192.168.1.50:7657',
      home_address_unusable: null,
    });
    assert.strictEqual(elements.homeAddressRow.hidden, false);
    assert.strictEqual(elements.homeAddressEl.textContent, '192.168.1.50:7657');
    assert.strictEqual(elements.hostAddressInput.value, '192.168.1.50:7657');
    assert.strictEqual(elements.homeAddressUnusable.hidden, true);
    assert.strictEqual(elements.homeAddressUnusable.textContent, '');
    assert.strictEqual(elements.hostAddressError.textContent, '');
  });

  await testCase('private link external navigation: markup anchor and capable startPrivateLinkSetup', async () => {
    assert.ok(workspace.includes('id="link-private-link-operation-link"'));
    assert.ok(workspace.includes('data-solstone-outside'));

    const start = workspace.indexOf('async function startPrivateLinkSetup() {');
    const end = workspace.indexOf('async function disablePrivateLink() {', start);
    assert.notStrictEqual(start, -1);
    assert.notStrictEqual(end, -1);

    const hostJs = fs.readFileSync(path.join(manifestDir, 'assets/static/journal-web-host.js'), 'utf8');
    const navJs = fs.readFileSync(path.join(manifestDir, 'assets/static/external-navigation.js'), 'utf8');

    // Test capable host
    const opened = [];
    const location = {
      origin: 'http://127.0.0.1:8080',
      assigned: null,
      set href(val) { this.assigned = val; },
      assign(val) { this.assigned = val; },
    };
    const window = { createViewReady: () => () => {},
      location,
      top: null,
      LinkCopy: {},
      apiJson: async (url) => {
        if (url === '/app/network/private-link/enable') {
          return { operation: { phase: 'waiting', portal_url: 'https://services.example/consent' } };
        }
        if (url === '/app/network/api/private-link') {
          return { operation: { phase: 'enabled' } };
        }
        return {};
      },
      open(url) { opened.push(url); },
    };
    window.window = window;
    window.top = window;
    const navigator = { userAgent: 'Mozilla/5.0 (X11; Linux x86_64)' };
    const context = journalContext({
      window,
      linkCopy: {},
      ctx: { disposed: false },
      document: {
        getElementById: () => ({ setAttribute() {}, disabled: false }),
        querySelectorAll: () => [],
      },
      navigator,
      location,
      URL,
      setTimeout: (fn) => fn(),
      setPrivateLinkButtonsBusy: () => {},
      keepPrivateLinkFocus: () => () => {},
      pressed: () => null,
      setPrivateLinkOperation: () => {},
      renderPrivateLinkStatus: () => {},
      pollPrivateLinkUntilTerminal: async () => {},
      refreshStatus: async () => {},
      PRIVATE_LINK_POLL_TIMEOUT_MS: 1000,
      PRIVATE_LINK_TERMINAL_PHASES: new Set(['enabled']),
      freePrivateNetwork: false,
    });

    vm.runInContext(hostJs, context, { filename: 'journal-web-host.js' });
    navigator.userAgent = `${navigator.userAgent} ${window.solstoneJournalWebHost.userAgentProduct}`;
    vm.runInContext(navJs, context, { filename: 'external-navigation.js' });
    vm.runInContext(quietHelpers(workspace) + workspace.slice(start, end), context, { filename: 'workspace-privatelink.js' });

    await context.startPrivateLinkSetup();
    assert.strictEqual(opened.length, 0, 'capable host does not call window.open');
    assert.strictEqual(location.assigned, 'https://services.example/consent', 'assigned consent portal URL');
  });

  cases += await require(path.join(__dirname, 'network_contract_dom.js'))(manifestDir, networkCopy);

  console.log(`DOM CASES: ${cases} passed`);
}

main().catch((error) => {
  console.error(error.stack || error);
  process.exitCode = 1;
});
