// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog, journalContext } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');

const crateDir = process.argv[2];
assert.ok(crateDir, 'crate directory argument is required');

class ClassList {
  constructor(element) {
    this.element = element;
    this.values = new Set();
  }

  setFromString(value) {
    this.values = new Set(String(value || '').split(/\s+/).filter(Boolean));
  }

  sync() {
    if (this.values.size) this.element.attributes.class = Array.from(this.values).join(' ');
    else delete this.element.attributes.class;
  }

  add(...names) {
    names.forEach((name) => this.values.add(name));
    this.sync();
  }

  remove(...names) {
    names.forEach((name) => this.values.delete(name));
    this.sync();
  }

  toggle(name, force) {
    const present = force === undefined ? !this.values.has(name) : force;
    if (present) this.values.add(name);
    else this.values.delete(name);
    this.sync();
    return present;
  }

  contains(name) {
    return this.values.has(name);
  }
}

function dataKey(attribute) {
  return attribute.slice(5).replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());
}

function selectorMatches(element, selector) {
  const attributes = [...selector.matchAll(/\[([^\]=]+)(?:=["']?([^\]"']+)["']?)?\]/g)];
  const simple = selector.replace(/\[[^\]]+\]/g, '');
  const tag = simple.match(/^[a-zA-Z][\w-]*/);
  const id = simple.match(/#([\w-]+)/);
  const classes = [...simple.matchAll(/\.([\w-]+)/g)];
  if (tag && element.tagName !== tag[0].toUpperCase()) return false;
  if (id && element.id !== id[1]) return false;
  if (classes.some((match) => !element.classList.contains(match[1]))) return false;
  return attributes.every((match) => {
    if (!element.hasAttribute(match[1])) return false;
    return match[2] === undefined || element.getAttribute(match[1]) === match[2];
  });
}

function matchesSelector(element, selector) {
  return selector.split(',').some((part) => selectorMatches(element, part.trim()));
}

function queryAll(root, selector) {
  const pieces = selector.trim().split(/\s+/);
  let candidates = [root];
  for (const piece of pieces) {
    const next = [];
    for (const candidate of candidates) {
      // A loop, not a closure: a closure over `next` keeps the matches, and
      // through `parentNode` their tree, while the engine compiles it.
      const pending = [candidate];
      while (pending.length) {
        const node = pending.pop();
        if (node !== candidate && matchesSelector(node, piece)) next.push(node);
        const kids = node.children;
        for (let i = kids.length - 1; i >= 0; i -= 1) pending.push(kids[i]);
      }
    }
    candidates = next;
  }
  return candidates;
}

class Element {
  constructor(tagName, ownerDocument) {
    this.tagName = tagName.toUpperCase();
    this.ownerDocument = ownerDocument;
    this.attributes = {};
    this.children = [];
    this.parentElement = null;
    this.listeners = {};
    this.dataset = {};
    this.classList = new ClassList(this);
    this.style = {};
    this.value = '';
    this.disabled = false;
    this._textContent = '';
  }

  get id() { return this.getAttribute('id') || ''; }
  set id(value) { this.setAttribute('id', value); }
  get href() { return this.getAttribute('href') || ''; }
  set href(value) { if (value) this.setAttribute('href', value); else this.removeAttribute('href'); }
  get title() { return this.getAttribute('title') || ''; }
  set title(value) { this.setAttribute('title', value); }
  get className() { return this.getAttribute('class') || ''; }
  set className(value) { this.setAttribute('class', value); }
  get hidden() { return this.hasAttribute('hidden'); }
  set hidden(value) { if (value) this.setAttribute('hidden', ''); else this.removeAttribute('hidden'); }
  get textContent() { return this._textContent; }
  set textContent(value) { this._textContent = String(value); }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name === 'class') this.classList.setFromString(value);
    if (name.startsWith('data-')) this.dataset[dataKey(name)] = String(value);
  }

  getAttribute(name) {
    return Object.prototype.hasOwnProperty.call(this.attributes, name) ? this.attributes[name] : null;
  }

  hasAttribute(name) { return Object.prototype.hasOwnProperty.call(this.attributes, name); }

  removeAttribute(name) {
    delete this.attributes[name];
    if (name === 'class') this.classList.setFromString('');
    if (name.startsWith('data-')) delete this.dataset[dataKey(name)];
  }

  appendChild(child) {
    child.parentElement = this;
    this.children.push(child);
    return child;
  }

  append(...children) { children.forEach((child) => this.appendChild(child)); }

  insertAdjacentElement(position, element) {
    const parent = this.parentElement;
    if (!parent) throw new Error('insertAdjacentElement needs a parent');
    const index = parent.children.indexOf(this);
    if (index < 0) throw new Error('insertAdjacentElement needs an attached node');
    if (position === 'afterend') parent.children.splice(index + 1, 0, element);
    else if (position === 'beforebegin') parent.children.splice(index, 0, element);
    else throw new Error('unsupported insertAdjacentElement position ' + position);
    element.parentElement = parent;
    return element;
  }

  replaceChildren(...children) {
    this.children.forEach((child) => { child.parentElement = null; });
    this.children = [];
    this.append(...children);
  }

  cloneNode(deep = false) {
    const clone = new Element(this.tagName, this.ownerDocument);
    for (const [name, value] of Object.entries(this.attributes)) clone.setAttribute(name, value);
    clone.textContent = this.textContent;
    if (deep) for (const child of this.children) clone.appendChild(child.cloneNode(true));
    return clone;
  }

  querySelector(selector) { return queryAll(this, selector)[0] || null; }
  querySelectorAll(selector) { return queryAll(this, selector); }
  matches(selector) { return matchesSelector(this, selector); }

  closest(selector) {
    let current = this;
    while (current && typeof current.matches === 'function') {
      if (current.matches(selector)) return current;
      current = current.parentElement;
    }
    return null;
  }

  addEventListener(type, listener) { (this.listeners[type] ||= []).push(listener); }
  removeEventListener(type, listener) {
    this.listeners[type] = (this.listeners[type] || []).filter((candidate) => candidate !== listener);
  }

  dispatchEvent(event) {
    event.target ||= this;
    event.currentTarget = this;
    for (const listener of this.listeners[event.type] || []) listener.call(this, event);
    if (event.bubbles && !event.cancelBubble && this.parentElement) this.parentElement.dispatchEvent(event);
    return !event.defaultPrevented;
  }

  focus() { this.ownerDocument.activeElement = this; }

  click() {
    if (this.tagName === 'A' && this.download) this.ownerDocument.downloads.push({ url: this.href, name: this.download });
    this.dispatchEvent(event('click', { bubbles: true }));
  }

  remove() {
    if (this.parentElement) {
      this.parentElement.children = this.parentElement.children.filter((child) => child !== this);
      this.parentElement = null;
    }
  }

  get isConnected() {
    let node = this;
    while (node && node !== this.ownerDocument) node = node.parentElement;
    return node === this.ownerDocument;
  }

  // A box while it and every ancestor are shown and it is in the page.
  getClientRects() {
    for (let node = this; node && node !== this.ownerDocument; node = node.parentElement) if (node.hidden) return [];
    return this.isConnected ? [{}] : [];
  }
}

class Document {
  constructor() {
    this.hidden = false;
    this.downloads = [];
    this.readyState = 'complete';
    this.documentElement = new Element('html', this);
    this.body = new Element('body', this);
    this.documentElement.appendChild(this.body);
    this.documentElement.parentElement = this;
    this.activeElement = this.body;
    this.listeners = {};
  }

  createElement(tagName) { return new Element(tagName, this); }
  querySelector(selector) {
    if (selector === 'body') return this.body;
    return this.documentElement.querySelector(selector);
  }
  querySelectorAll(selector) { return this.documentElement.querySelectorAll(selector); }
  addEventListener(type, listener) { (this.listeners[type] ||= []).push(listener); }
  removeEventListener(type, listener) {
    this.listeners[type] = (this.listeners[type] || []).filter((candidate) => candidate !== listener);
  }
  dispatchEvent(event) {
    event.currentTarget = this;
    for (const listener of this.listeners[event.type] || []) listener.call(this, event);
    return !event.defaultPrevented;
  }
}

function event(type, options = {}) {
  return {
    type,
    bubbles: Boolean(options.bubbles),
    key: options.key,
    target: options.target,
    defaultPrevented: false,
    cancelBubble: false,
    preventDefault() { this.defaultPrevented = true; },
    stopPropagation() { this.cancelBubble = true; },
  };
}

function add(parent, tagName, attributes = {}) {
  const element = parent.ownerDocument.createElement(tagName);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  parent.appendChild(element);
  return element;
}

function status(operation = null, hosted = { bound: false }) {
  return { success: true, enabled: false, mode: 'byo', hosted, operation, last_backup: null, last_verification: null };
}

function response(body, statusCode = 200) {
  return {
    ok: statusCode >= 200 && statusCode < 300,
    status: statusCode,
    statusText: '',
    headers: new Headers({ 'Content-Type': 'application/json' }),
    text() { return Promise.resolve(JSON.stringify(body)); },
    json() { return Promise.resolve(body); },
  };
}

function restoreOperation(phase, reasonCode, portalUrl = 'https://services.solstone.app/enable/backup?nonce=nonce&intent=restore') {
  return {
    kind: 'restore_hosted',
    phase,
    reason_code: reasonCode || null,
    portal_url: portalUrl,
    elapsed_ms: 0,
  };
}

function fixture(document) {
  const root = add(document.body, 'section', { class: 'backup-shell', 'data-backup-root': '', 'data-state': 'empty' });
  add(root, 'p', { 'data-backup-schedule-note': '', hidden: '' });
  const banner = add(root, 'div', { 'data-operation-banner': '', hidden: '' });
  add(banner, 'span', { class: 'backup-spinner' });
  add(banner, 'span', { 'data-operation-phase': '' });
  add(banner, 'span', { 'data-operation-error': '' });
  const restoreReport = add(root, 'div', { 'data-operation-restore-report': '', hidden: '' });
  add(restoreReport, 'p', { 'data-operation-restore-summary': '', role: 'status', 'aria-live': 'polite', 'aria-atomic': 'true' });
  const restoreDetails = add(restoreReport, 'details', { 'data-operation-restore-details': '', hidden: '' });
  add(restoreDetails, 'summary', { 'data-copy': 'offload.restore_report.files' });
  add(restoreDetails, 'ol', { 'data-operation-restore-files': '' });
  const cleanupBanner = add(root, 'div', { 'data-cleanup-banner': '', hidden: '' });
  add(cleanupBanner, 'span', { 'data-cleanup-heading': '' });
  add(cleanupBanner, 'span', { 'data-cleanup-reason': '' });
  const cleanup = add(cleanupBanner, 'button', { 'data-action': 'finish-cleanup', hidden: '' });

  add(root, 'p', { 'data-backup-loading': '', role: 'status' });
  const panels = add(root, 'div', { class: 'backup-panels' });
  const intro = add(panels, 'article', { 'data-backup-panel': 'intro', hidden: '' });
  add(intro, 'div', { 'data-teardown-done-banner': '', hidden: '' });
  const showRestore = add(intro, 'button', { 'data-action': 'show-restore' });
  const generateKey = add(intro, 'button', { 'data-action': 'understand' });
  const display = add(panels, 'article', { 'data-backup-panel': 'display', hidden: '' });
  add(display, 'button', { 'data-action': 'save-key' });
  add(display, 'button', { 'data-action': 'copy-key' });
  add(display, 'div', { 'data-recovery-grid': '' });
  add(display, 'p', { 'data-recovery-error': '', hidden: '' });
  const management = add(panels, 'article', { 'data-backup-panel': 'management', hidden: '' });
  add(management, 'button', { 'data-action': 'reconnect-hosted', 'data-hosted-reconnect': '', hidden: '' });
  const pausedSection = add(management, 'section', { 'data-paused-section': '', hidden: '' });
  const resume = add(pausedSection, 'button', { 'data-action': 'resume' });
  const byoLocation = add(management, 'section', { 'data-byo-location-section': '', hidden: '' });
  add(byoLocation, 'p', { 'data-byo-location-meta': '' });
  add(byoLocation, 'code', { 'data-byo-location-repository': '' });
  const destinationEdit = add(byoLocation, 'button', { 'data-action': 'destination-edit' });
  add(byoLocation, 'p', { 'data-byo-location-status': '', hidden: '' });
  const managementGrid = add(management, 'div', { class: 'backup-management-grid' });
  const attempt = add(managementGrid, 'section', { 'data-backup-attempt': '' });
  const lastBackup = add(attempt, 'p', { 'data-last-backup': '' });
  add(managementGrid, 'p', { 'data-last-successful-backup': '' });
  add(managementGrid, 'p', { 'data-last-successful-backup-reason': '', hidden: '' });
  add(managementGrid, 'p', { 'data-last-successful-backup-setup': '', hidden: '' });
  const history = add(managementGrid, 'details', { 'data-backup-history-details': '', hidden: '' });
  add(history, 'summary', { 'data-copy': 'management.status_labels.backup_history_details' });
  add(history, 'p', { 'data-backup-history-note': '', hidden: '', 'data-copy': 'management.status_labels.backup_history_note' });
  const backupNow = add(management, 'button', { 'data-action': 'backup-now' });
  const viewKey = add(management, 'button', { 'data-action': 'view-key' });
  const rotateKey = add(management, 'button', { 'data-action': 'rotate-key', disabled: '' });
  rotateKey.disabled = true;
  const rotateGate = add(management, 'div', { 'data-rotate-gate': '', hidden: '' });
  const rotateConfirm = add(rotateGate, 'button', { 'data-action': 'rotate-key-confirm' });
  const rotateCancel = add(rotateGate, 'button', { 'data-action': 'rotate-key-cancel' });
  const retention = add(management, 'form', { 'data-retention-form': '' });
  const saveRetention = add(retention, 'button', { type: 'submit' });
  const offload = add(management, 'section', { 'data-offload-section': '' });
  add(offload, 'p', { 'data-offload-loading': '', role: 'status', 'data-copy': 'phase_labels.loading' });
  const summary = add(offload, 'div', { 'data-offload-summary': '' });
  for (const name of ['raw', 'backup-only', 'proposed', 'eligible', 'projected']) {
    add(summary, 'p', { ['data-offload-' + name + '-bytes']: '' });
  }
  for (const name of ['raw', 'backup-only']) {
    const known = add(summary, 'p', { ['data-offload-' + name + '-known-row']: '', hidden: '' });
    add(known, 'span', { ['data-offload-' + name + '-known-bytes']: '' });
  }
  add(summary, 'p', { 'data-offload-device-free': '' });
  add(summary, 'p', { 'data-offload-device-total': '' });
  add(offload, 'p', { 'data-offload-coverage-note': '', hidden: '' });
  const tiering = add(offload, 'section', { class: 'backup-offload-tiering' });
  add(tiering, 'div', { 'data-offload-days': '' });
  const dayTemplate = add(tiering, 'template', { 'data-offload-day-template': '' });
  dayTemplate.content = new Element('#fragment', document);
  const day = add(dayTemplate.content, 'article', { class: 'backup-offload-day' });
  const detail = add(day, 'div', { 'data-offload-day-detail': '' });
  add(detail, 'strong', { 'data-offload-day-value': '' });
  add(detail, 'span', { 'data-offload-day-backup-only-bytes': '' });
  const rawRow = add(detail, 'span', { 'data-offload-day-raw-row': '' });
  add(rawRow, 'span', { 'data-offload-day-raw-bytes': '' });
  add(day, 'button', { 'data-action': 'offload-restore-day', 'data-offload-day-restore': '' });
  const offloadProof = add(offload, 'div', { 'data-offload-proof': '', hidden: '' });
  const lastOffload = add(offloadProof, 'p', { 'data-offload-last-run': '' });
  const lastVerify = add(offloadProof, 'p', { 'data-offload-last-verify': '' });
  const runHistory = add(offloadProof, 'p', { 'data-offload-run-history': '', hidden: '' });
  const runSuccessTime = add(runHistory, 'span', { 'data-offload-success-time': '' });
  const verifyHistory = add(offloadProof, 'p', { 'data-offload-verify-history': '', hidden: '' });
  const verifySuccessTime = add(verifyHistory, 'span', { 'data-offload-success-time': '' });
  const stallReason = add(offload, 'p', { 'data-offload-stall-reason': '', hidden: '' });
  add(offload, 'p', { 'data-offload-unsupported': '', hidden: '' });
  const offloadForm = add(offload, 'form', { 'data-offload-enable-form': '' });
  add(offloadForm, 'input', { 'data-offload-budget-input': '', type: 'number', min: '0', step: 'any' });
  add(offloadForm, 'input', { 'data-offload-floor-input': '', type: 'number', min: '0', step: 'any' });
  const saveOffload = add(offloadForm, 'button', { 'data-action': 'offload-save' });
  add(offloadForm, 'button', { 'data-action': 'offload-enable' });
  const preparation = add(offload, 'div', { 'data-offload-prepare': '', hidden: '' });
  add(preparation, 'button', { 'data-action': 'offload-prepare', disabled: '' });
  add(preparation, 'button', { 'data-action': 'offload-prepare-check' });
  add(preparation, 'p', { 'data-offload-prepare-status': '' });
  const pauseSection = add(management, 'section', { 'data-pause-section': '', hidden: '' });
  const pause = add(pauseSection, 'button', { 'data-action': 'pause' });
  const teardownSection = add(management, 'section', { class: 'backup-teardown' });
  const teardownOpen = add(teardownSection, 'button', { 'data-action': 'teardown-open' });
  const teardownGate = add(teardownSection, 'div', { class: 'backup-teardown-gate', 'data-teardown-gate': '', hidden: '' });
  const teardownStakes = add(teardownGate, 'p', { class: 'backup-warning', 'data-teardown-stakes': '' });
  const teardownConfirmField = add(teardownGate, 'label', { 'data-teardown-confirm-field': '' });
  const teardownPrompt = add(teardownConfirmField, 'span', { 'data-copy': 'management.teardown_confirm_prompt' });
  const teardownInput = add(teardownConfirmField, 'input', { 'data-teardown-input': '', name: 'teardown_confirm' });
  const teardownStatus = add(teardownGate, 'p', { class: 'backup-status-message', 'data-teardown-status': '' });
  const teardownRestoreFirst = add(teardownGate, 'button', { 'data-action': 'teardown-restore-first' });
  const teardownConfirm = add(teardownGate, 'button', { 'data-action': 'teardown-confirm', disabled: '' });
  teardownConfirm.disabled = true;
  const teardownCancel = add(teardownGate, 'button', { 'data-action': 'teardown-cancel' });

  const confirmPanel = add(panels, 'article', { 'data-backup-panel': 'confirm', hidden: '' });
  const confirmForm = add(confirmPanel, 'form', { 'data-confirm-form': '' });
  add(confirmForm, 'textarea', { 'data-confirm-input': '' });
  add(confirmForm, 'p', { 'data-confirm-error': '', hidden: '' });

  const destination = add(panels, 'article', { 'data-backup-panel': 'destination', hidden: '' });
  const destinationByo = add(destination, 'button', { class: 'backup-mode is-selected', 'data-mode': 'byo', role: 'radio', 'aria-checked': 'true' });
  destinationByo.textContent = 'your own';
  const destinationHosted = add(destination, 'button', { class: 'backup-mode', 'data-mode': 'hosted', role: 'radio', 'aria-checked': 'false' });
  destinationHosted.textContent = 'operated';
  const destinationByoPanel = add(destination, 'div', { 'data-mode-panel': 'byo' });
  const destinationForm = add(destinationByoPanel, 'form', { 'data-destination-form': '' });
  destinationForm.elements = {};
  for (const name of ['repository', 'backend', 'access_key_id', 'secret_access_key', 'account_id', 'account_key']) {
    destinationForm.elements[name] = add(destinationForm, 'input', { name, 'data-field': name });
  }
  destinationForm.elements.backend.value = 's3';
  const destinationStatus = add(destinationForm, 'p', { 'data-destination-status': '' });
  const enableBackup = add(destinationForm, 'button', { type: 'button', 'data-action': 'enable-backup' });
  const saveDestination = add(destinationForm, 'button', { type: 'submit', 'data-destination-save': '' });
  const destinationCancel = add(destinationForm, 'button', { type: 'button', 'data-action': 'destination-edit-cancel', hidden: '' });
  const switchGate = add(destinationForm, 'div', { 'data-switch-gate': '', hidden: '' });
  const switchDays = add(switchGate, 'p', { 'data-switch-days': '', hidden: '' });
  add(switchGate, 'button', { type: 'button', 'data-action': 'switch-restore-first', hidden: '' });
  const switchConfirm = add(switchGate, 'button', { type: 'button', 'data-action': 'switch-confirm' });
  const inUse = add(destinationForm, 'p', { 'data-destination-in-use': '', hidden: '' });
  add(inUse, 'span', { 'data-destination-in-use-text': '' });
  add(inUse, 'code', { 'data-destination-in-use-repository': '' });
  const existingGate = add(destinationForm, 'div', { 'data-existing-gate': '', hidden: '' });
  const existingRepository = add(existingGate, 'code', { 'data-existing-repository': '' });
  const existingConfirm = add(existingGate, 'button', { type: 'button', 'data-action': 'existing-confirm' });
  const existingCancel = add(existingGate, 'button', { type: 'button', 'data-action': 'existing-cancel' });
  add(destination, 'div', { 'data-mode-panel': 'hosted', hidden: '' });

  const restore = add(panels, 'article', { 'data-backup-panel': 'restore', hidden: '' });
  add(restore, 'h2', { 'data-copy': 'action_labels.restore' });
  add(restore, 'p', { 'data-copy': 'restore.hosted.choose_lane' });
  const lanes = add(restore, 'div', { class: 'backup-restore-lanes', role: 'radiogroup' });
  const byoLane = add(lanes, 'button', { class: 'backup-restore-lane', 'data-restore-lane': 'byo', role: 'radio', 'aria-checked': 'false', tabindex: '0' });
  byoLane.textContent = 'your own';
  const operatedLane = add(lanes, 'button', { class: 'backup-restore-lane', 'data-restore-lane': 'operated', role: 'radio', 'aria-checked': 'false', tabindex: '-1' });
  operatedLane.textContent = 'operated';
  const operated = add(restore, 'div', { 'data-restore-lane-panel': 'operated', hidden: '' });
  const heading = add(operated, 'h4', { id: 'backup-restore-hosted-heading', 'data-copy': 'restore.hosted.lane_title' });
  const hint = add(operated, 'p', { 'data-hosted-restore-hint': '', 'data-copy': 'restore.hosted.lane_intro' });
  hint.textContent = '';
  const keyControl = add(operated, 'label', { 'data-hosted-restore-key-control': '' });
  const key = add(keyControl, 'textarea', { 'data-restore-hosted-input': '', 'aria-describedby': heading.id });
  const keyReassurance = add(operated, 'p', { 'data-hosted-restore-key-reassurance': '' });
  const outcome = add(operated, 'p', { id: 'backup-restore-hosted-outcome', 'data-hosted-restore-outcome': '', role: 'status', 'aria-live': 'polite', 'aria-atomic': 'true', hidden: '' });
  outcome.textContent = '';
  const primary = add(operated, 'button', { class: 'primary', 'data-action': 'restore-hosted-unbound-start', disabled: '' });
  primary.disabled = true;
  const attemptCancel = add(operated, 'button', { 'data-action': 'cancel-hosted-restore-attempt', hidden: '' });
  const reopen = add(operated, 'a', { 'data-hosted-restore-reopen': '', 'data-solstone-outside': '', hidden: '' });
  const byo = add(restore, 'div', { 'data-restore-lane-panel': 'byo', hidden: '' });
  add(byo, 'form', { 'data-restore-form': '' });
  const panelCancel = add(restore, 'button', { 'data-action': 'cancel-restore' });
  panelCancel.textContent = 'cancel';
  return { confirmForm, inUse, existingGate, existingRepository, existingConfirm, existingCancel, pausedSection, resume, byoLocation, destinationEdit, pauseSection, pause, destinationCancel, switchGate, switchDays, switchConfirm, root, destination, destinationForm, destinationStatus, enableBackup, saveDestination, showRestore, generateKey, backupNow, viewKey, rotateKey, rotateGate, rotateConfirm, rotateCancel, retention, saveRetention, offloadProof, lastOffload, lastVerify, runHistory, runSuccessTime, verifyHistory, verifySuccessTime, stallReason, saveOffload, restore, destinationByo, destinationHosted, byoLane, operatedLane, operated, byo, heading, keyControl, key, keyReassurance, outcome, primary, attemptCancel, reopen, panelCancel, banner, cleanupBanner, cleanup, management, managementGrid, lastBackup, teardownOpen, teardownGate, teardownStakes, teardownConfirmField, teardownPrompt, teardownInput, teardownStatus, teardownRestoreFirst, teardownConfirm, teardownCancel };
}

function createHarness(options = {}) {
  const document = new Document();
  const elements = fixture(document);
  const summary = document.createElement('p');
  summary.setAttribute('data-backup-summary', '');
  elements.root.appendChild(summary);
  const calls = [];
  const timers = [];
  const popups = [];
  let nextTimer = 1;
  let now = 0;
  const statusQueue = (options.statusQueue || []).slice();
  const popupFactory = options.popupFactory || (() => ({
    closed: false,
    opener: {},
    location: { replaced: null, replace(value) { this.replaced = value; } },
    close() { this.closed = true; },
  }));
  const eraseReads = [];
  const fetch = (url, request = {}) => {
    const call = { url: String(url), request };
    if (call.url === '/app/settings/api/trash/backups') {
      eraseReads.push(call);
      return Promise.resolve(response({ state: 'idle', pending: 0 }));
    }
    calls.push(call);
    let result;
    if (options.respond) {
      result = options.respond(call, calls, statusQueue);
    }
    if (result === undefined) {
      if (call.url === '/app/backup/status') result = response(statusQueue.shift() || status());
      else if (call.url === '/app/backup/offload/status') result = response({ success: true, offload: {}, days: [] });
      else throw new Error('unexpected fetch ' + call.url);
    }
    return Promise.resolve(result);
  };
  const location = {
    origin: 'http://127.0.0.1:8080',
    pathname: '/app/backup/',
    assigned: null,
    get href() { return this.origin + this.pathname; },
    set href(val) { this.assigned = val; },
    assign(val) { this.assigned = val; },
  };
  const navigator = { userAgent: options.userAgent || 'Mozilla/5.0 (X11; Linux x86_64)', ...options.navigator };
  const window = { createViewReady: () => () => {},
    crypto: require('crypto').webcrypto,
    document,
    console,
    fetch,
    URL,
    location,
    navigator,
    top: null,
    open(...args) {
      const popup = popupFactory(...args);
      if (popup) popups.push(popup);
      return popup;
    },
    setTimeout(callback, delay) {
      const timer = { id: nextTimer++, callback, delay, due: now + Math.max(0, Number(delay) || 0), cleared: false };
      timers.push(timer);
      return timer.id;
    },
    clearTimeout(id) {
      const timer = timers.find((candidate) => candidate.id === id);
      if (timer) timer.cleared = true;
    },
    setInterval(callback, delay) {
      const timer = { id: nextTimer++, delay, due: now + delay, cleared: false, ended: false };
      timer.callback = () => {
        timer.cleared = timer.ended;
        timer.due = now + delay;
        return callback();
      };
      timers.push(timer);
      return timer.id;
    },
    clearInterval(id) {
      const timer = timers.find((candidate) => candidate.id === id);
      if (timer) timer.cleared = timer.ended = true;
    },
    addEventListener() {},
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    URLSearchParams, AbortController, DOMException, Headers, Response,
    SolQuestion: { asked: 0, yes: null, async ask() { this.asked += 1; return this.yes; } },
    logError() {},
  };
  const eventListeners = new Set();
  const connectionListeners = new Set();
  const link = { lost: false, listeners: new Set() };
  window.appEvents = {
    linkLost: () => link.lost,
    onLink(listener) { link.listeners.add(listener); return () => link.listeners.delete(listener); },
    verify: async () => !link.lost,
    listen: () => () => {},
  };
  if (options.realtime) {
    Object.assign(window.appEvents, {
      listen(tract, listener) {
        assert.strictEqual(tract, 'supervisor');
        eventListeners.add(listener);
        return () => eventListeners.delete(listener);
      },
      onConnectionState(listener) {
        connectionListeners.add(listener);
        listener({ connected: options.initialConnected !== false });
        return () => connectionListeners.delete(listener);
      },
    });
  }
  const harnessLink = (lost) => {
    if (link.lost === lost) return;
    link.lost = lost;
    for (const listener of [...link.listeners]) listener(lost);
  };
  window.window = window;
  window.top = window;
  const context = vm.createContext({ window, document, console, fetch, URL, File, navigator, location, AbortController, DOMException, Headers, Response, TextDecoder,
    setTimeout: window.setTimeout, clearTimeout: window.clearTimeout,
    // The shell's own short waits pass at once; its limits never come.
    soon: (callback, delay) => (delay <= 5000 ? setImmediate(callback) : null), unsoon: (id) => clearImmediate(id) });
  // `advance` moves the page's clock too.
  context.elapsed = () => now;
  vm.runInContext('((real) => { Date.now = () => real() + elapsed(); })(Date.now)', context);
  loadWindowCatalog(context);
  const shellAssets = path.resolve(crateDir, '..', 'solstone-core-convey-shell', 'assets', 'static');
  const hostJs = fs.readFileSync(path.join(shellAssets, 'journal-web-host.js'), 'utf8');
  const navJs = fs.readFileSync(path.join(shellAssets, 'external-navigation.js'), 'utf8');
  vm.runInContext(hostJs, context, { filename: 'journal-web-host.js' });
  if (options.capable) {
    navigator.userAgent = `${navigator.userAgent} ${window.solstoneJournalWebHost.userAgentProduct}`;
  }
  if (options.capability) {
    window[window.solstoneJournalWebHost.javascriptCapability] = 1;
  }
  vm.runInContext(navJs, context, { filename: 'external-navigation.js' });
  for (const name of ['api.js', 'store.js', 'continuity.js', 'views.js', 'writes.js']) {
    const source = fs.readFileSync(path.join(shellAssets, name), 'utf8');
    vm.runInContext(`((setTimeout, clearTimeout) => {${source}\n})(soon, unsoon);`, context, { filename: name });
  }
  // As in app.js.
  window.AppServices = {
    visibleInterval(fn, ms) {
      let timer = null;
      const pause = () => { window.clearInterval(timer); timer = null; };
      const start = () => { timer ??= window.setInterval(fn, ms); };
      const stop = window.solContinuity.onReturn(() => { start(); return fn(); }, { onRest: pause });
      if (!window.solContinuity.resting()) start();
      return () => { pause(); stop(); };
    },
  };
  vm.runInContext(fs.readFileSync(path.join(shellAssets, 'focus.js'), 'utf8'), context, { filename: 'focus.js' });
  const source = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets', 'backup-status.js'), 'utf8'), context, { filename: 'backup-status.js' });
  vm.runInContext(source, context, { filename: 'backup.js' });
  return {
    ...elements,
    document,
    calls,
    timers,
    popups,
    window,
    location,
    emit(message) { for (const listener of [...eventListeners]) listener(message); },
    connection(connected) {
      for (const listener of [...connectionListeners]) listener({ connected });
      harnessLink(!connected);
    },
    link: harnessLink,
    hide(hidden) {
      document.hidden = hidden;
      document.dispatchEvent(event('visibilitychange'));
    },
    eraseReads,
    subscriptions() { return eventListeners.size + connectionListeners.size; },
    detach() {
      elements.root.parentElement = null;
      document.dispatchEvent(event('workspace:mounted'));
    },
    clearCalls() { calls.splice(0); },
    async runTimer(delay) {
      const timer = timers.find((candidate) => !candidate.cleared && candidate.delay === delay);
      assert.ok(timer, 'timer ' + delay + ' is scheduled after ' + calls.map((call) => call.url).join(', '));
      timer.cleared = true;
      await timer.callback();
    },
    // Moves the clock: timers come due in order, one at a time.
    advance(ms) {
      const until = now + ms;
      for (;;) {
        const due = timers.filter((candidate) => !candidate.cleared && candidate.due <= until);
        if (!due.length) break;
        const next = due.reduce((first, candidate) => (candidate.due < first.due ? candidate : first));
        next.cleared = true;
        now = next.due;
        next.callback();
      }
      now = until;
    },
    pendingTimers() { return timers.filter((candidate) => !candidate.cleared).map((candidate) => candidate.delay); },
  };
}

async function settle(rounds = 16) {
  for (let index = 0; index < rounds; index += 1) await new Promise((resolve) => setImmediate(resolve));
}

async function ready(harness) {
  await settle(32);
  harness.clearCalls();
}

function click(element) {
  element.dispatchEvent(event('click', { bubbles: true }));
}

function setKey(harness, value) {
  harness.key.value = value;
  harness.key.dispatchEvent(event('input'));
}

function selectOperated(harness) {
  click(harness.operatedLane);
}

function hostedSequence(statusPayload) {
  let statusRequests = 0;
  return (call) => {
    if (call.url === '/app/backup/restore-hosted/prepare') return response({ capability: 'capability' });
    if (call.url === '/app/backup/restore-hosted/key') return response({ portal_url: 'https://services.solstone.app/enable/backup?nonce=nonce&intent=restore' });
    if (call.url === '/app/backup/restore-hosted/arm') return response(status(restoreOperation('restoring')));
    if (call.url === '/app/backup/restore-hosted/activate') return response(status(restoreOperation('restoring')));
    if (call.url === '/app/backup/status') {
      statusRequests += 1;
      return response(statusRequests === 1 ? status() : statusPayload || status(restoreOperation('restoring')));
    }
    if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
    throw new Error('unexpected fetch ' + call.url);
  };
}

async function startToPolling(harness) {
  assert.ok(!harness.primary.disabled, 'hosted primary is enabled before starting');
  click(harness.primary);
  await settle();
  await harness.runTimer(0);
  await settle();
}

let cases = 0;
function testCase(name, fn) {
  try {
    fn();
    cases += 1;
  } catch (error) {
    error.message = name + ': ' + error.message;
    throw error;
  }
}

const asyncCases = [];
function asyncCase(name, fn) {
  asyncCases.push(async () => {
    try {
      await fn();
      cases += 1;
    } catch (error) {
      error.message = name + ': ' + error.message;
      throw error;
    }
  });
}

testCase('the backup page offers no whole-journal restore', () => {
  const workspace = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
  assert.ok(!workspace.includes('data-backup-panel="restore"'));
  assert.ok(!workspace.includes('data-action="show-restore"'));
  assert.ok(!workspace.includes('data-restore-form'));
});

testCase('restore report markup has a live summary and closed native disclosure', () => {
  const workspace = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
  const start = workspace.indexOf('data-operation-restore-report');
  assert.ok(start >= 0);
  const report = workspace.slice(workspace.lastIndexOf('<div', start), workspace.indexOf('</div>', start));
  assert.match(report, /^<div[^>]*data-operation-restore-report[^>]*\bhidden\b/);
  const summary = report.match(/<p\b[^>]*data-operation-restore-summary[^>]*>/)[0];
  assert.match(summary, /role="status"/);
  assert.match(summary, /aria-live="polite"/);
  assert.match(summary, /aria-atomic="true"/);
  const details = report.match(/<details\b[^>]*data-operation-restore-details[^>]*>/)[0];
  assert.match(details, /\bhidden\b/);
  assert.doesNotMatch(details, /\bopen(?:\s|=|>)/);
  assert.match(report, /<summary\b[^>]*data-copy="offload\.restore_report\.files"[^>]*><\/summary>/);
  assert.match(report, /<ol\b[^>]*data-operation-restore-files[^>]*><\/ol>/);
});

testCase('backup DOM selectors stay outside the translation catalog', () => {
  const source = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
  const translatedSelector = source.match(/\b(?:showMessage|showError)\(\s*window\.JournalI18n\.render\w*\(/)?.[0];
  assert.strictEqual(translatedSelector, undefined);
});

testCase('offload byte units are decimal, matching every other view', () => {
  const source = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
  const units = source.match(/^  const BYTES_PER_(?:GB|MB) = .+$/gm).join('\n');
  const formatter = source.slice(source.indexOf('  function formatBytes('), source.indexOf('  function gbToBytes('));
  const rendered = vm.runInContext(
    units + formatter + '[formatBytes(0), formatBytes(1000**3 * 1.5), formatBytes(1000**2 * 2), formatBytes(512)]',
    journalContext({}),
  );
  assert.deepStrictEqual(Array.from(rendered), ['0 GB', '1.5 GB', '2 MB', 'under 1 MB']);
});

asyncCase('offload history stays distinct from current operation effects through refresh', async () => {
  const earlier = 1760000000;
  const current = 1770000000;
  let payload = {
    success: true, offload: { enabled: true }, days: [],
    last_offload: { status: 'stalled', time: current, reason: 'confirm_failed', last_ok_time: earlier },
    last_verification: { status: 'error', time: current, reason: 'timeout', last_ok_time: earlier },
  };
  const currentOperation = offloadRestoreOperation({
    status: 'partial', files_restored: 1, bytes_restored: 2 * 1000 * 1000,
    files: [{ day: '20261010', stream: 'stream', segment: 'segment', name: 'audio.flac',
      disposition: 'published', files_restored: 1, bytes_restored: 2 * 1000 * 1000,
      evidence: { completed: false, hold: { detail_available: false } } }],
  });
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return response({ ...status(currentOperation), enabled: true, recovery_key_confirmed: true });
    if (['/app/backup/offload/status', '/app/backup/offload/config'].includes(call.url)) return response(payload);
  } });
  await ready(harness);
  const title = (time) => new Date(time * 1000).toLocaleString();
  assert.ok(!harness.offloadProof.hidden);
  assert.strictEqual(harness.lastOffload.getAttribute('data-result-status'), 'stalled');
  assert.strictEqual(harness.lastVerify.getAttribute('data-result-status'), 'error');
  assert.strictEqual(harness.lastOffload.getAttribute('title'), title(current));
  assert.strictEqual(harness.lastVerify.getAttribute('title'), title(current));
  assert.strictEqual(harness.runSuccessTime.getAttribute('title'), title(earlier));
  assert.strictEqual(harness.verifySuccessTime.getAttribute('title'), title(earlier));
  assert.ok(!harness.runHistory.hidden && !harness.verifyHistory.hidden);
  assert.ok(harness.stallReason.hidden);
  assert.strictEqual(harness.stallReason.textContent, '');
  const currentReport = restoreReportNodes(harness);
  const effects = currentReport.summary.textContent;
  const fileRows = currentReport.rows.children.map((row) => row.textContent);
  function currentEffectsRemain() {
    assert.ok(!currentReport.container.hidden);
    assert.strictEqual(currentReport.summary.textContent, effects);
    assert.deepStrictEqual(currentReport.rows.children.map((row) => row.textContent), fileRows);
    assert.strictEqual(currentReport.rows.children[0].getAttribute('data-restore-disposition'), 'published');
  }
  assert.ok(effects.includes('2 MB'));
  assert.strictEqual(fileRows.length, 1);
  currentEffectsRemain();
  const failedOffload = harness.lastOffload.textContent;
  const failedVerify = harness.lastVerify.textContent;

  payload = { ...payload,
    last_offload: { ...payload.last_offload, reason: 'locked' },
    last_verification: { ...payload.last_verification, reason: 'locked' },
  };
  click(harness.saveOffload);
  await settle();
  assert.notStrictEqual(harness.lastOffload.textContent, failedOffload);
  assert.notStrictEqual(harness.lastVerify.textContent, failedVerify);

  currentEffectsRemain();
  harness.stallReason.hidden = false;
  harness.stallReason.textContent = 'stale warning';
  const lockedOffload = harness.lastOffload.textContent;
  const lockedVerify = harness.lastVerify.textContent;
  payload = { ...payload,
    last_offload: { ...payload.last_offload, reason: 'unfamiliar_reason' },
    last_verification: { ...payload.last_verification, reason: 'integrity_failed' },
  };
  click(harness.saveOffload);
  await settle();
  assert.notStrictEqual(harness.lastOffload.textContent, lockedOffload);
  assert.ok(harness.stallReason.hidden);
  assert.strictEqual(harness.stallReason.textContent, '');
  assert.strictEqual(harness.lastOffload.getAttribute('title'), title(current));
  currentEffectsRemain();
  assert.notStrictEqual(harness.lastVerify.textContent, lockedVerify);
  const unknownReason = harness.lastOffload.textContent;
  payload = { ...payload, last_offload: { ...payload.last_offload, reason: null } };
  click(harness.saveOffload);
  await settle();
  assert.notStrictEqual(harness.lastOffload.textContent, unknownReason);

  payload = { ...payload,
    last_offload: { status: 'ok', time: current + 10, last_ok_time: current + 10 },
    last_verification: { status: 'ok', time: current + 10, last_ok_time: current + 10 },
  };
  click(harness.saveOffload);
  await settle();
  currentEffectsRemain();
  assert.strictEqual(harness.lastOffload.getAttribute('data-result-status'), 'ok');
  assert.strictEqual(harness.lastVerify.getAttribute('data-result-status'), 'ok');
  assert.strictEqual(harness.lastOffload.getAttribute('title'), title(current + 10));
  assert.notStrictEqual(harness.lastOffload.textContent, failedOffload);
  assert.notStrictEqual(harness.lastVerify.textContent, failedVerify);
  assert.strictEqual(harness.runSuccessTime.getAttribute('title'), title(current + 10));
  assert.ok(harness.stallReason.hidden);
  assert.strictEqual(harness.stallReason.textContent, '');

  payload = { ...payload, last_offload: null, last_verification: null };
  click(harness.saveOffload);
  await settle();
  currentEffectsRemain();
  for (const element of [harness.lastOffload, harness.lastVerify]) {
    assert.strictEqual(element.getAttribute('data-result-status'), 'missing');
    assert.ok(!element.hasAttribute('title'));
  }
  for (const element of [harness.runHistory, harness.verifyHistory]) assert.ok(element.hidden);
  for (const element of [harness.runSuccessTime, harness.verifySuccessTime]) {
    assert.strictEqual(element.textContent, '');
    assert.ok(!element.hasAttribute('title'));
  }

  payload = { ...payload,
    last_offload: { status: 'unfamiliar', time: current, last_ok_time: earlier },
    last_verification: { last_ok_time: earlier },
  };
  click(harness.saveOffload);
  await settle();
  currentEffectsRemain();
  assert.strictEqual(harness.lastOffload.getAttribute('data-result-status'), 'unknown');
  assert.strictEqual(harness.lastVerify.getAttribute('data-result-status'), 'missing');
  assert.strictEqual(harness.lastOffload.getAttribute('title'), title(current));
  assert.strictEqual(harness.runSuccessTime.getAttribute('title'), title(earlier));
  assert.strictEqual(harness.verifySuccessTime.getAttribute('title'), title(earlier));
});

asyncCase('checked accounting forwards distinct totals and clears incomplete observations', async () => {
  const MiB = 1000000;
  let payload = {
    success: true, offload: { enabled: true },
    days: [{ day: '20260101', raw_media_bytes: 23 * MiB, raw_media_complete: true, backup_only_bytes: 3 * MiB, backup_only_segments: 1, backup_only_complete: true }],
    raw_media: { total_bytes: 23 * MiB, known_bytes: 23 * MiB, complete: true },
    backup_only: { total_bytes: 3 * MiB, complete: true, degraded: false },
    proposed_release: { structural_bytes: 11 * MiB, eligible_bytes: 7 * MiB, projected_local_bytes: 16 * MiB, available: true },
    device: { free_bytes: 31 * MiB, total_bytes: 100 * MiB },
  };
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return response({ ...status(), enabled: true, recovery_key_confirmed: true });
    if (['/app/backup/offload/status', '/app/backup/offload/config', '/app/backup/offload/enable'].includes(call.url)) return response(payload);
  } });
  await ready(harness);
  const get = (name) => harness.root.querySelector('[data-offload-' + name + ']');
  const refresh = async () => {
    click(harness.saveOffload.disabled ? harness.root.querySelector('[data-action="offload-enable"]') : harness.saveOffload);
    await settle();
  };
  for (const [name, amount] of [['raw-bytes', 23], ['backup-only-bytes', 3], ['proposed-bytes', 11], ['eligible-bytes', 7], ['projected-bytes', 16], ['device-free', 31], ['device-total', 100]]) {
    assert.strictEqual(get(name).textContent, amount + ' MB');
  }
  const boundDay = get('days').querySelector('.backup-offload-day');
  assert.strictEqual(boundDay.querySelector('[data-offload-day-backup-only-bytes]').textContent, '3 MB');
  assert.strictEqual(boundDay.querySelector('[data-offload-day-raw-bytes]').textContent, '23 MB');
  assert.ok(!boundDay.querySelector('[data-offload-day-restore]').disabled);
  assert.ok(!boundDay.querySelector('.backup-warning'));
  assert.ok(get('coverage-note').hidden && get('raw-known-row').hidden);
  payload.proposed_release.available = false;
  payload.days = [];
  click(harness.saveOffload); await settle();
  const completeEmpty = get('days').children[0].textContent;
  const unavailable = get('eligible-bytes').textContent;
  assert.ok(unavailable && unavailable !== '7 MB');
  assert.strictEqual(get('projected-bytes').textContent, unavailable);
  assert.strictEqual(get('proposed-bytes').textContent, '11 MB');

  payload.backup_only = { total_bytes: null, known_bytes: 2 * MiB, complete: false, degraded: true };
  click(harness.saveOffload); await settle();
  assert.strictEqual(get('raw-bytes').textContent, '23 MB');
  assert.strictEqual(get('backup-only-bytes').textContent, unavailable);
  assert.ok(!get('coverage-note').hidden);

  payload.raw_media = { total_bytes: null, known_bytes: 5 * MiB, complete: false };
  payload.backup_only = { total_bytes: null, known_bytes: 2 * MiB, complete: false, unbound_files: 1, degraded: false };
  payload.proposed_release.available = true;
  payload.offload.enabled = false;
  payload.days = [{ day: '20260101', raw_media_bytes: null, raw_media_complete: false, backup_only_bytes: null, backup_only_segments: null, backup_only_complete: false, unbound_files: 1 }];
  click(harness.saveOffload); await settle();
  assert.strictEqual(get('raw-bytes').textContent, unavailable);
  assert.strictEqual(get('backup-only-bytes').textContent, unavailable);
  assert.strictEqual(get('projected-bytes').textContent, unavailable);
  assert.ok(!get('raw-known-row').hidden && !get('backup-only-known-row').hidden);
  assert.strictEqual(get('raw-known-bytes').textContent, '5 MB');
  assert.strictEqual(get('backup-only-known-bytes').textContent, '2 MB');
  assert.ok(!harness.root.querySelector('.backup-offload-tiering').hidden);
  const day = get('days').querySelector('.backup-offload-day');
  assert.ok(day && day.querySelector('.backup-warning'));
  assert.strictEqual(day.querySelector('[data-offload-day-raw-bytes]').textContent, unavailable);
  assert.ok(!day.querySelector('[data-offload-day-raw-row]').hidden);
  assert.strictEqual(day.querySelector('[data-offload-day-backup-only-bytes]').textContent, unavailable);
  assert.ok(day.querySelector('[data-offload-day-restore]').disabled);

  payload.days = [];
  await refresh();
  assert.ok(!get('coverage-note').hidden);
  assert.ok(get('days').querySelector('.backup-warning'));
  assert.notStrictEqual(get('days').children[0].textContent, completeEmpty);

  payload.raw_media = { total_bytes: 0, complete: true };
  payload.backup_only = { total_bytes: 0, complete: true, degraded: false };
  payload.proposed_release = { structural_bytes: 0, eligible_bytes: 0, projected_local_bytes: 0, available: true };
  payload.offload.enabled = true;
  await refresh();
  for (const name of ['raw-bytes', 'backup-only-bytes', 'proposed-bytes', 'eligible-bytes', 'projected-bytes']) assert.strictEqual(get(name).textContent, '0 GB');
  for (const name of ['raw', 'backup-only']) {
    assert.ok(get(name + '-known-row').hidden);
    assert.strictEqual(get(name + '-known-bytes').textContent, '');
  }
  assert.ok(get('coverage-note').hidden);
  assert.strictEqual(get('coverage-note').textContent, '');
  assert.strictEqual(get('days').children[0].textContent, completeEmpty);
});

asyncCase('initial settings stay hidden until status is known', async () => {
  let release;
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return new Promise((resolve) => { release = resolve; });
  } });
  await settle();
  const panels = harness.root.querySelectorAll('[data-backup-panel]');
  assert.ok(panels.every((panel) => panel.hidden));
  assert.ok(!harness.root.querySelector('[data-backup-loading]').hidden);
  release(response(status()));
  await settle();
  assert.ok(harness.root.querySelector('[data-backup-loading]').hidden);
  assert.ok(!harness.root.querySelector('[data-backup-panel="intro"]').hidden);
});

asyncCase('backup settings become usable while storage measurement is pending', async () => {
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/offload/status') return new Promise(() => {});
  } });
  await settle();
  assert.ok(harness.root.querySelector('[data-backup-loading]').hidden);
  assert.ok(!harness.root.querySelector('[data-backup-panel="intro"]').hidden);
  const offloadLoading = harness.root.querySelector('[data-offload-loading]');
  assert.ok(offloadLoading && !offloadLoading.hidden, 'offload section shows loading status while pending');
});

asyncCase('an initial status failure never reveals assumed settings', async () => {
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return Promise.reject(new Error('status unavailable'));
  } });
  await settle();
  assert.ok(harness.root.querySelectorAll('[data-backup-panel]').every((panel) => panel.hidden));
  const loading = harness.root.querySelector('[data-backup-loading]');
  assert.ok(!loading.hidden);
  assert.ok(loading.textContent.includes("couldn't load backup settings"));
});

asyncCase('pending cleanup survives a status failure and exposes recovery after reload', async () => {
  let statusReads = 0;
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') {
      statusReads += 1;
      if (statusReads === 2) return Promise.reject(new Error('temporary status failure'));
      return response(status(restoreOperation('cleanup_pending', 'cleanup_pending')));
    }
  } });
  await ready(harness);
  assert.strictEqual(harness.root.getAttribute('data-state'), 'cleanup_pending');
  assert.ok(!harness.cleanup.hidden && !harness.cleanup.disabled);
  await harness.runTimer(800);
  assert.strictEqual(harness.root.getAttribute('data-state'), 'cleanup_pending');
  assert.ok(!harness.cleanup.hidden && !harness.cleanup.disabled);
  await harness.runTimer(800);
  assert.strictEqual(statusReads, 3);
  assert.ok(harness.calls.every((call) => !call.request.method || call.request.method === 'GET'));
});

asyncCase('global cleanup survives reload and fetch failure without changing an earlier success', async () => {
  let reads = 0;
  const completed = restoreOperation('done');
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') {
      reads += 1;
      if (reads === 2) return Promise.reject(new Error('temporary fetch failure'));
      return response(Object.assign(status(completed), { cleanup_admission: 'pending' }));
    }
    if (call.url === '/app/backup/api/cleanup/retry') {
      return response({ operation: completed, cleanup_admission: 'ready' });
    }
  } });
  await ready(harness);
  const phase = harness.root.querySelector('[data-operation-phase]').textContent;
  assert.strictEqual(harness.root.querySelector('[data-operation-error]').textContent, '');
  assert.ok(harness.banner.querySelector('.backup-spinner').hidden);
  assert.ok(!harness.cleanupBanner.hidden && !harness.cleanup.disabled);
  assert.strictEqual(harness.cleanup.textContent, 'finish stopping task');
  await harness.runTimer(800);
  assert.strictEqual(harness.root.querySelector('[data-operation-phase]').textContent, phase);
  assert.ok(!harness.cleanupBanner.hidden);
  await harness.runTimer(800);
  assert.strictEqual(reads, 3);
  click(harness.cleanup);
  await settle();
  assert.ok(harness.cleanupBanner.hidden);
  assert.strictEqual(harness.root.querySelector('[data-operation-phase]').textContent, phase);
  assert.deepStrictEqual(harness.calls.filter((call) => call.request.method === 'POST')
    .map((call) => call.url), ['/app/backup/api/cleanup/retry']);
});

asyncCase('a successful operation has no failure fallback or active spinner', async () => {
  const harness = createHarness({ statusQueue: [status(restoreOperation('done'))] });
  await ready(harness);
  assert.strictEqual(harness.root.querySelector('[data-operation-error]').textContent, '');
  assert.ok(harness.banner.querySelector('.backup-spinner').hidden);
  assert.ok(harness.cleanupBanner.hidden);
});

function offloadRestoreOperation(report, phase = 'error', reason = null) {
  return { kind: 'offload_restore', phase, reason_code: reason, report, elapsed_ms: 0 };
}

function restoreReportNodes(harness) {
  const query = (selector) => harness.root.querySelector(selector);
  return {
    container: query('[data-operation-restore-report]'),
    summary: query('[data-operation-restore-summary]'),
    details: query('[data-operation-restore-details]'),
    rows: query('[data-operation-restore-files]'),
  };
}

asyncCase('restore reports preserve ordered dispositions, effects and literal locations', async () => {
  const dispositions = ['published', 'already_present', 'conflict', 'unverified', 'unattempted'];
  const files = dispositions.map((disposition, index) => ({
    day: '20261010', stream: 'stream-' + index, segment: 'segment', name: 'same.wav',
    disposition, files_restored: index === 0 || index === 3 ? 1 : 0,
    bytes_restored: index === 0 || index === 3 ? 2 * 1000 * 1000 : 0,
    evidence: index === 3 ? { completed: false, register: { status: 'refused' }, hold: { detail_available: false } } : {},
  }));
  files[4].name = '<img src=x onerror=alert(1)>.wav';
  files[4].stream = '<script>private</script>';
  const harness = createHarness({ statusQueue: [status(offloadRestoreOperation({
    status: 'partial', files_restored: 7, bytes_restored: 9 * 1000 * 1000, files,
    reason_detail: 'PRIVATE DIAGNOSTIC',
  }))] });
  await ready(harness);
  const { container, summary, details, rows } = restoreReportNodes(harness);
  assert.ok(!container.hidden && !details.hidden);
  assert.strictEqual(details.getAttribute('open'), null);
  assert.ok(summary.textContent.includes('7') && summary.textContent.includes('9 MB'));
  assert.strictEqual(rows.children.length, 5);
  assert.deepStrictEqual(rows.children.map((row) => row.getAttribute('data-restore-disposition')), dispositions);
  for (let index = 0; index < rows.children.length; index += 1) {
    const row = rows.children[index];
    assert.ok(row.textContent.includes([files[index].day, files[index].stream, files[index].segment, files[index].name].join('/')));
    assert.strictEqual(row.children.length, 0);
    assert.ok(!row.textContent.includes('PRIVATE DIAGNOSTIC'));
  }
  assert.ok(rows.children[0].textContent.includes('2 MB'));
  assert.ok(rows.children[1].textContent.includes('0 GB'));
  assert.ok(rows.children[3].textContent.includes('2 MB'));
  assert.strictEqual(rows.querySelectorAll('img').length, 0);
  assert.ok(harness.banner.querySelector('.backup-spinner').hidden);
  assert.deepStrictEqual(harness.calls, []);
});

asyncCase('restore attention comes only from an explicit hold, independently of effects', async () => {
  const files = [undefined, null, { detail_available: false }].map((hold, index) => ({
    name: 'same.wav', disposition: 'unverified', files_restored: 1, bytes_restored: 2 * 1000 * 1000,
    evidence: { completed: false, register: { status: 'refused' }, ...(index === 0 ? {} : { hold }) },
  }));
  const harness = createHarness({ statusQueue: [status(offloadRestoreOperation({ files_restored: 3, bytes_restored: 6 * 1000 * 1000, files }))] });
  await ready(harness);
  const { rows } = restoreReportNodes(harness);
  assert.strictEqual(rows.children[0].textContent, rows.children[1].textContent);
  assert.ok(rows.children[2].textContent.startsWith(rows.children[0].textContent + ' · '));
  for (const row of rows.children) assert.ok(row.textContent.includes('2 MB'));
});

asyncCase('unavailable restore counts and malformed rows never become zero or success', async () => {
  const invalid = [undefined, null, -1, 1.5, '4', Number.MAX_SAFE_INTEGER + 1];
  const files = invalid.map((value) => ({ disposition: 'future', files_restored: value, bytes_restored: value }));
  files.push(null, 'invalid', [], { disposition: ['published'], files_restored: 0, bytes_restored: 0 });
  const harness = createHarness({ statusQueue: [status(offloadRestoreOperation({ files_restored: null, bytes_restored: Number.MAX_SAFE_INTEGER + 1, files }))] });
  await ready(harness);
  const { summary, rows } = restoreReportNodes(harness);
  const unavailable = harness.root.querySelector('[data-offload-proposed-bytes]').textContent;
  assert.ok(unavailable.length > 0);
  assert.strictEqual(summary.textContent.split(unavailable).length - 1, 2);
  for (let index = 0; index < invalid.length; index += 1) {
    assert.strictEqual(rows.children[index].textContent.split(unavailable).length - 1, 2);
  }
  assert.ok(rows.children.every((row) => row.getAttribute('data-restore-disposition') === 'unknown'));
  for (const row of rows.children.slice(invalid.length, -1)) {
    assert.ok(row.textContent.length > 0);
    assert.ok(!row.textContent.includes('0 GB'));
  }
  assert.ok(rows.children.at(-1).textContent.includes('0 GB'));
});

asyncCase('current restore snapshots replace populated rows and clear missing reports', async () => {
  const report = (name, count) => ({ files_restored: count, bytes_restored: count * 1000 * 1000,
    files: [{ day: '20261010', name, disposition: 'published', files_restored: count, bytes_restored: count * 1000 * 1000 }] });
  const first = offloadRestoreOperation(report('first.wav', 1), 'restoring');
  const updated = { ...first, report: report('updated.wav', 2) };
  const next = offloadRestoreOperation(report('next.wav', 3), 'restoring');
  const harness = createHarness({ statusQueue: [first, updated, next,
    offloadRestoreOperation({ files_restored: 0, bytes_restored: 0, files: [] }, 'restoring'),
    offloadRestoreOperation(undefined, 'restoring'),
    offloadRestoreOperation({}, 'restoring'),
    restoreOperation('done'),
  ].map((operation) => status(operation)) });
  await ready(harness);
  const { container, summary, details, rows } = restoreReportNodes(harness);
  for (const [name, count] of [['first.wav', 1], ['updated.wav', 2], ['next.wav', 3]]) {
    assert.strictEqual(rows.children.length, 1);
    assert.ok(rows.children[0].textContent.includes(name));
    assert.ok(summary.textContent.includes(count + ' MB'));
    assert.ok(!harness.banner.querySelector('.backup-spinner').hidden);
    details.setAttribute('open', '');
    await harness.runTimer(800);
    assert.strictEqual(details.getAttribute('open'), null);
  }
  assert.ok(!container.hidden && details.hidden && rows.children.length === 0);
  assert.ok(summary.textContent.includes('0 GB'));
  await harness.runTimer(800);
  assert.ok(container.hidden && details.hidden);
  assert.strictEqual(summary.textContent, '');
  assert.strictEqual(rows.children.length, 0);
  await harness.runTimer(800);
  assert.ok(!container.hidden && details.hidden);
  assert.ok(!summary.textContent.includes('0 GB'));
  await harness.runTimer(800);
  assert.ok(container.hidden);
  assert.strictEqual(summary.textContent, '');
  assert.strictEqual(rows.children.length, 0);
  assert.ok(harness.banner.querySelector('.backup-spinner').hidden);
  assert.ok(harness.calls.every((call) => call.url === '/app/backup/status' && !call.request.method));
});

asyncCase('held summary-only restore reports keep zero and explain actual refusal tokens', async () => {
  const explanations = [];
  for (const reason of ['archive_unbound', 'restore_held', 'future_reason', '__proto__']) {
    const harness = createHarness({ statusQueue: [status(offloadRestoreOperation({ files_restored: 0, bytes_restored: 0 }, 'refused', reason))] });
    const missingCopy = [];
    harness.window.logError = (error) => missingCopy.push(error);
    await ready(harness);
    const { container, summary, details, rows } = restoreReportNodes(harness);
    assert.ok(!container.hidden && details.hidden);
    assert.ok(summary.textContent.includes('0 GB'));
    assert.strictEqual(rows.children.length, 0);
    const explanation = harness.root.querySelector('[data-operation-error]').textContent;
    assert.ok(explanation.length > 0 && !explanation.includes(reason));
    explanations.push(explanation);
    assert.strictEqual(missingCopy.length, reason === 'archive_unbound' || reason === 'restore_held' ? 0 : 1);
    assert.ok(harness.banner.querySelector('.backup-spinner').hidden);
    assert.deepStrictEqual(harness.calls, []);
  }
  assert.notStrictEqual(explanations[0], explanations[1]);
  assert.notStrictEqual(explanations[0], explanations[2]);
  assert.strictEqual(explanations[2], explanations[3]);
});

asyncCase('contended admission is visible and recoverable with no invented operation', async () => {
  const harness = createHarness({
    statusQueue: [Object.assign(status(), { cleanup_admission: 'contended' })],
    respond(call) {
      if (call.url === '/app/backup/api/cleanup/retry') {
        return response({ operation: null, cleanup_admission: 'ready' });
      }
    },
  });
  await ready(harness);
  assert.ok(harness.banner.hidden);
  assert.ok(!harness.cleanupBanner.hidden);
  assert.strictEqual(harness.cleanup.textContent, 'check again');
  click(harness.cleanup);
  await settle();
  assert.ok(harness.banner.hidden && harness.cleanupBanner.hidden);
  assert.deepStrictEqual(harness.calls.map((call) => call.url), ['/app/backup/api/cleanup/retry']);
});

for (const cancelFailure of ['busy', 'fetch']) {
asyncCase(cancelFailure + ' cancellation keeps the hosted attempt and discovers pending cleanup', async () => {
  const sequence = hostedSequence(Object.assign(
    status(restoreOperation('cleanup_pending', 'cleanup_pending')), { cleanup_admission: 'pending' }));
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/restore-hosted/cancel') {
      return cancelFailure === 'busy' ? response({ reason_code: 'backup_busy' }, 400)
        : Promise.reject(new Error('temporary cancellation fetch failure'));
    }
    if (call.url === '/app/backup/restore-hosted/arm') {
      return response(Object.assign(status(restoreOperation('restoring')), { cleanup_admission: 'ready' }));
    }
    return sequence(call);
  } });
  await ready(harness);
  click(harness.showRestore);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  await startToPolling(harness);
  click(harness.panelCancel);
  await settle();
  assert.ok(!harness.restore.hidden);
  assert.ok(harness.primary.disabled || harness.primary.hidden);
  await harness.runTimer(800);
  assert.strictEqual(harness.root.getAttribute('data-state'), 'cleanup_pending');
  assert.ok(!harness.cleanupBanner.hidden && !harness.cleanup.disabled);
  assert.ok(!harness.outcome.textContent.includes('cancelled'));
  assert.strictEqual(harness.calls.filter((call) => call.url.endsWith('/activate')).length, 1);
});
}

asyncCase('Windows active state survives a fetch failure before cleanup publication', async () => {
  let reads = 0;
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') {
      reads += 1;
      if (reads === 2) return Promise.reject(new Error('temporary fetch failure'));
      return response(Object.assign(status(restoreOperation(reads === 1 ? 'restoring' : 'cleanup_pending')),
        { cleanup_admission: reads === 1 ? 'ready' : 'pending' }));
    }
  } });
  await ready(harness);
  await harness.runTimer(800);
  assert.strictEqual(harness.root.getAttribute('data-state'), 'restoring');
  await harness.runTimer(800);
  assert.strictEqual(harness.root.getAttribute('data-state'), 'cleanup_pending');
  assert.ok(!harness.cleanup.hidden);
});

for (const scope of ['own', 'global', 'contended']) {
  asyncCase(scope + ' waiting disables conflicting controls and restores their prior eligibility', async () => {
    const original = scope === 'own' ? restoreOperation('error', 'failed') : restoreOperation('done');
    const waiting = scope === 'own' ? restoreOperation('cleanup_pending', 'cleanup_pending') : original;
    const cleared = Object.assign(status(original), { enabled: true, cleanup_admission: 'ready' });
    const harness = createHarness({
      statusQueue: [Object.assign(status(waiting), { enabled: true, cleanup_admission: scope === 'contended' ? 'contended' : 'pending' })],
      respond(call) {
        if (call.url === '/app/backup/api/cleanup/retry' || call.url === '/app/backup/backup-now') {
          return response(cleared);
        }
      },
    });
    await ready(harness);
    assert.ok(harness.backupNow.disabled && harness.generateKey.disabled && harness.saveRetention.disabled);
    assert.ok(harness.enableBackup.disabled && harness.saveDestination.disabled);
    assert.ok(harness.rotateKey.disabled, 'previously ineligible remains disabled');
    assert.ok(!harness.viewKey.disabled && !harness.cleanup.disabled, 'read and recovery actions stay available');
    click(harness.backupNow);
    click(harness.generateKey);
    harness.retention.dispatchEvent(event('submit'));
    harness.destinationForm.dispatchEvent(event('submit'));
    harness.enableBackup.disabled = false;
    click(harness.enableBackup);
    setKey(harness, 'synthetic recovery key');
    assert.ok(harness.primary.disabled, 'ordinary input render cannot reopen a blocked action');
    click(harness.primary);
    // Programmatic activation cannot bypass the delegated pending guard.
    harness.backupNow.disabled = false;
    click(harness.backupNow);
    await settle();
    assert.ok(harness.backupNow.disabled);
    assert.strictEqual(harness.calls.length, 0, 'no conflicting POST while waiting');
    click(harness.cleanup);
    await settle();
    assert.deepStrictEqual(harness.calls.map((call) => call.url), ['/app/backup/api/cleanup/retry']);
    assert.ok(!harness.backupNow.disabled && !harness.generateKey.disabled && !harness.saveRetention.disabled);
    assert.ok(!harness.enableBackup.disabled && !harness.saveDestination.disabled);
    assert.ok(harness.rotateKey.disabled, 'clearing pending does not enable an otherwise ineligible action');
    click(harness.backupNow);
    await settle();
    assert.deepStrictEqual(harness.calls.map((call) => call.url), ['/app/backup/api/cleanup/retry', '/app/backup/backup-now', '/app/backup/status']);
  });
}

asyncCase('cleanup recovery sends only its explicit request and preserves the original failed result', async () => {
  let release;
  const harness = createHarness({
    statusQueue: [status(restoreOperation('cleanup_pending', 'cleanup_pending'))],
    respond(call) {
      if (call.url === '/app/backup/api/cleanup/retry') {
        return new Promise((resolve) => { release = resolve; });
      }
    },
  });
  await ready(harness);
  click(harness.cleanup);
  await settle();
  assert.ok(harness.cleanup.disabled);
  click(harness.cleanup);
  assert.deepStrictEqual(harness.calls.map((call) => call.url), ['/app/backup/api/cleanup/retry']);
  assert.strictEqual(harness.calls[0].request.method, 'POST');
  release(response(status(restoreOperation('error', 'failed'))));
  await settle();
  assert.ok(harness.cleanup.hidden);
  assert.strictEqual(harness.root.querySelector('[data-operation-phase]').textContent, "couldn't finish");
  assert.strictEqual(harness.calls.length, 1);
});

asyncCase('failed cleanup request keeps recovery available without rerunning an operation', async () => {
  const harness = createHarness({
    statusQueue: [status(restoreOperation('cleanup_pending', 'cleanup_pending'))],
    respond(call) {
      if (call.url === '/app/backup/api/cleanup/retry') {
        return Promise.reject(new Error('temporary recovery failure'));
      }
    },
  });
  await ready(harness);
  click(harness.cleanup);
  await settle();
  assert.strictEqual(harness.root.getAttribute('data-state'), 'cleanup_pending');
  assert.ok(!harness.cleanup.hidden && !harness.cleanup.disabled);
  assert.deepStrictEqual(harness.calls.map((call) => call.url), ['/app/backup/api/cleanup/retry']);
});

asyncCase('restore lanes start unselected, stay isolated, and use roving tabindex', async () => {
  const harness = createHarness();
  await ready(harness);
  assert.strictEqual(harness.byoLane.getAttribute('aria-checked'), 'false');
  assert.strictEqual(harness.operatedLane.getAttribute('aria-checked'), 'false');
  assert.strictEqual(harness.byoLane.getAttribute('tabindex'), '0');
  assert.strictEqual(harness.operatedLane.getAttribute('tabindex'), '-1');
  assert.ok(harness.byo.hidden && harness.operated.hidden);
  assert.ok(harness.panelCancel);
  selectOperated(harness);
  assert.strictEqual(harness.operatedLane.getAttribute('aria-checked'), 'true');
  assert.ok(!harness.operated.hidden && harness.byo.hidden);
  assert.strictEqual(harness.destinationByo.getAttribute('aria-checked'), 'true');
  click(harness.destinationHosted);
  assert.strictEqual(harness.destinationHosted.getAttribute('aria-checked'), 'true');
  assert.strictEqual(harness.operatedLane.getAttribute('aria-checked'), 'true');
  harness.operatedLane.dispatchEvent(event('keydown', { key: 'ArrowLeft' }));
  assert.strictEqual(harness.byoLane.getAttribute('aria-checked'), 'true');
  assert.strictEqual(harness.window.document.activeElement, harness.byoLane);
});

asyncCase('popup preflight failures make no server calls', async () => {
  for (const popupFactory of [() => null, () => ({ closed: true }), () => { throw new Error('blocked'); }]) {
    const harness = createHarness({ popupFactory });
    await ready(harness);
    selectOperated(harness);
    setKey(harness, 'recovery key');
    click(harness.primary);
    await settle();
    assert.strictEqual(harness.calls.length, 0);
    assert.ok(!harness.heading.hidden && !harness.keyControl.hidden && !harness.primary.hidden);
    assert.ok(!harness.outcome.hidden);
    assert.strictEqual(harness.key.getAttribute('aria-invalid'), null);
    assert.strictEqual(harness.key.getAttribute('aria-errormessage'), null);
  }
});

asyncCase('rapid hosted restore clicks issue one prepare request', async () => {
  let resolvePrepare;
  const harness = createHarness({
    respond(call) {
      if (call.url === '/app/backup/restore-hosted/prepare') {
        return new Promise((resolve) => { resolvePrepare = resolve; });
      }
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
      if (call.url === '/app/backup/status') return response(status());
      throw new Error('unexpected fetch ' + call.url);
    },
  });
  await ready(harness);
  selectOperated(harness);
  assert.ok(!harness.keyReassurance.hidden);
  setKey(harness, 'recovery key');
  click(harness.primary);
  click(harness.primary);
  await settle();
  assert.strictEqual(harness.calls.filter((call) => call.url.endsWith('/prepare')).length, 1);
  resolvePrepare(response({ capability: 'capability' }));
});

asyncCase('switching restore lanes cancels a prepare lease received after cancellation', async () => {
  let resolvePrepare;
  const harness = createHarness({
    respond(call) {
      if (call.url === '/app/backup/restore-hosted/prepare') {
        return new Promise((resolve) => { resolvePrepare = resolve; });
      }
      if (call.url === '/app/backup/restore-hosted/cancel') return response(status());
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
      if (call.url === '/app/backup/status') return response(status());
      throw new Error('unexpected fetch ' + call.url);
    },
  });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  click(harness.primary);
  await settle();
  click(harness.byoLane);
  await settle();
  resolvePrepare(response({ capability: 'late-capability' }));
  await settle();
  const cancel = harness.calls.find((call) => call.url === '/app/backup/restore-hosted/cancel');
  assert.ok(cancel);
  assert.deepStrictEqual(JSON.parse(cancel.request.body), { capability: 'late-capability' });
  assert.ok(!harness.byo.hidden && harness.operated.hidden);
});

asyncCase('cancelling after key submission stops before arm', async () => {
  const harness = createHarness({
    respond(call) {
      if (call.url === '/app/backup/restore-hosted/prepare') return response({ capability: 'capability' });
      if (call.url === '/app/backup/restore-hosted/key') return response({ portal_url: 'https://services.solstone.app/enable/backup?nonce=nonce&intent=restore' });
      if (call.url === '/app/backup/restore-hosted/cancel') return response(status(restoreOperation('error', 'cancelled')));
      if (call.url === '/app/backup/status') return response(status());
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
      throw new Error('unexpected fetch ' + call.url);
    },
  });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  click(harness.primary);
  await settle();
  assert.ok(!harness.attemptCancel.hidden);
  click(harness.attemptCancel);
  await settle();
  assert.deepStrictEqual(harness.calls.map((call) => call.url), [
    '/app/backup/restore-hosted/prepare',
    '/app/backup/restore-hosted/key',
    '/app/backup/restore-hosted/cancel',
  ]);
  assert.strictEqual(harness.calls.filter((call) => call.url.endsWith('/arm')).length, 0);
  assert.strictEqual(harness.calls.filter((call) => call.url.endsWith('/activate')).length, 0);
});

asyncCase('invalid hosted portal URL is cancelled before arm', async () => {
  const invalidPortalUrl = 'http://services.solstone.app/enable/backup?nonce=nonce&intent=restore';
  const harness = createHarness({
    respond(call) {
      if (call.url === '/app/backup/restore-hosted/prepare') return response({ capability: 'capability' });
      if (call.url === '/app/backup/restore-hosted/key') return response({ portal_url: invalidPortalUrl });
      if (call.url === '/app/backup/restore-hosted/cancel') return response(status(restoreOperation('error', 'cancelled')));
      if (call.url === '/app/backup/status') return response(status());
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
      throw new Error('unexpected fetch ' + call.url);
    },
  });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  click(harness.primary);
  await settle();
  assert.deepStrictEqual(harness.calls.map((call) => call.url), [
    '/app/backup/restore-hosted/prepare',
    '/app/backup/restore-hosted/key',
    '/app/backup/restore-hosted/cancel',
  ]);
  assert.strictEqual(harness.popups[0].location.replaced, null);
  assert.strictEqual(harness.calls.filter((call) => call.url.endsWith('/arm')).length, 0);
  assert.strictEqual(harness.calls.filter((call) => call.url.endsWith('/activate')).length, 0);
  await settle(32);
  assert.strictEqual(harness.outcome.textContent, 'something went wrong. you can try again.');
});

asyncCase('switching restore lanes cancels an in-flight hosted attempt', async () => {
  const harness = createHarness({
    respond(call) {
      if (call.url === '/app/backup/restore-hosted/prepare') return response({ capability: 'capability' });
      if (call.url === '/app/backup/restore-hosted/key') return new Promise(() => {});
      if (call.url === '/app/backup/restore-hosted/cancel') return response(status(restoreOperation('error', 'cancelled')));
      if (call.url === '/app/backup/status') return response(status());
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
      throw new Error('unexpected fetch ' + call.url);
    },
  });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  click(harness.primary);
  await settle();
  assert.ok(!harness.attemptCancel.hidden);
  click(harness.byoLane);
  await settle();
  const cancel = harness.calls.find((call) => call.url === '/app/backup/restore-hosted/cancel');
  assert.ok(cancel);
  assert.deepStrictEqual(JSON.parse(cancel.request.body), { capability: 'capability' });
  assert.ok(harness.attemptCancel.hidden);
  assert.ok(!harness.byo.hidden && harness.operated.hidden);
});

asyncCase('hosted restore follows prepare key arm activate and resumes status polling', async () => {
  const harness = createHarness({ respond: hostedSequence() });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  await startToPolling(harness);
  assert.deepStrictEqual(harness.calls.slice(0, 4).map((call) => call.url), [
    '/app/backup/restore-hosted/prepare',
    '/app/backup/restore-hosted/key',
    '/app/backup/restore-hosted/arm',
    '/app/backup/restore-hosted/activate',
  ]);
  assert.deepStrictEqual(JSON.parse(harness.calls[1].request.body), { capability: 'capability', recovery_key: 'recovery key' });
  assert.deepStrictEqual(JSON.parse(harness.calls[2].request.body), { capability: 'capability' });
  assert.deepStrictEqual(JSON.parse(harness.calls[3].request.body), { capability: 'capability' });
  assert.strictEqual(harness.popups[0].location.replaced, 'https://services.solstone.app/enable/backup?nonce=nonce&intent=restore');
  assert.strictEqual(harness.popups[0].opener, null);
  await harness.runTimer(800);
  assert.strictEqual(harness.calls[4].url, '/app/backup/status');
});

asyncCase('no hosted backup refusal is contained in the operated lane', async () => {
  const harness = createHarness({ respond: hostedSequence(status(restoreOperation('refused', 'no_hosted_backup'))) });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  await startToPolling(harness);
  await harness.runTimer(800);
  assert.strictEqual(harness.outcome.textContent, "sol pbc isn't holding an encrypted copy for the sign-in you used.");
  assert.ok(harness.keyControl.hidden && harness.keyReassurance.hidden && harness.primary.hidden);
  assert.strictEqual(harness.operatedLane.getAttribute('aria-checked'), 'true');
  assert.ok(harness.panelCancel && harness.banner.hidden);
});

asyncCase('expired hosted backup refusal is contained in the operated lane', async () => {
  const harness = createHarness({ respond: hostedSequence(status(restoreOperation('refused', 'hosted_backup_expired'))) });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  await startToPolling(harness);
  await harness.runTimer(800);
  assert.strictEqual(harness.outcome.textContent, 'sol pbc deleted that copy once 30 days had passed since encrypted backup stopped.');
  assert.ok(harness.keyControl.hidden && harness.keyReassurance.hidden && harness.primary.hidden && harness.banner.hidden);
});

asyncCase('needs subscription leaves the operated lane quiet', async () => {
  const harness = createHarness({ respond: hostedSequence(status(restoreOperation('needs_subscription'))) });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  await startToPolling(harness);
  await harness.runTimer(800);
  assert.ok(harness.outcome.hidden);
  assert.ok(!harness.keyControl.hidden && !harness.primary.hidden);
});

asyncCase('operated auth failure uses copy distinct from the shared reason', async () => {
  const harness = createHarness({ respond: hostedSequence(status(restoreOperation('error', 'auth_failed'))) });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  await startToPolling(harness);
  await harness.runTimer(800);
  assert.strictEqual(harness.outcome.textContent, "that recovery key didn't unlock the backup. check the key, then try signing in again.");
  assert.notStrictEqual(harness.outcome.textContent, "that recovery key didn't unlock the backup. check the key first, then the destination details.");
});

asyncCase('restore prepare consent-window expiry has its own copy', async () => {
  const harness = createHarness({ respond: hostedSequence(status(restoreOperation('error', 'restore_prepare_expired'))) });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  await startToPolling(harness);
  await harness.runTimer(800);
  assert.strictEqual(harness.outcome.textContent, 'the approval took too long. try again.');
  assert.notStrictEqual(harness.outcome.textContent, 'start with the recovery key. if it still fails, check the destination details.');
});

asyncCase('hosted recovery-key ARIA separates local validation from C3 failures', async () => {
  const harness = createHarness({ popupFactory: () => null });
  await ready(harness);
  click(harness.showRestore);
  selectOperated(harness);
  assert.ok(harness.primary.disabled);
  click(harness.primary);
  await settle();
  assert.strictEqual(harness.key.getAttribute('aria-describedby'), harness.heading.id);
  assert.strictEqual(harness.key.getAttribute('aria-invalid'), 'true');
  assert.strictEqual(harness.key.getAttribute('aria-errormessage'), harness.outcome.id);
  setKey(harness, 'recovery key');
  assert.ok(!harness.primary.disabled);
  assert.strictEqual(harness.key.getAttribute('aria-describedby'), harness.heading.id);
  click(harness.primary);
  await settle();
  assert.strictEqual(harness.key.getAttribute('aria-invalid'), null);
  assert.strictEqual(harness.key.getAttribute('aria-errormessage'), null);
  assert.strictEqual(harness.key.getAttribute('aria-describedby'), harness.heading.id);
  assert.strictEqual(harness.root.querySelectorAll('[role="status"]').filter((element) => {
    for (let current = element; current; current = current.parentElement) {
      if (current.hidden) return false;
    }
    return true;
  }).length, 1);
});

asyncCase('server invalid_key marks the hosted recovery key invalid', async () => {
  const harness = createHarness({
    respond(call) {
      if (call.url === '/app/backup/restore-hosted/prepare') return response({ capability: 'capability' });
      if (call.url === '/app/backup/restore-hosted/key') return response({ reason_code: 'invalid_key' }, 400);
      if (call.url === '/app/backup/restore-hosted/cancel') return response(status());
      if (call.url === '/app/backup/status') return response(status());
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
      throw new Error('unexpected fetch ' + call.url);
    },
  });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  click(harness.primary);
  await settle(32);
  assert.strictEqual(harness.key.getAttribute('aria-invalid'), 'true');
  assert.strictEqual(harness.key.getAttribute('aria-errormessage'), harness.outcome.id);
  assert.strictEqual(
    harness.outcome.textContent,
    'that recovery key didn\'t unlock the backup. re-enter the key from your saved copy.',
  );
});

asyncCase('primary remains disabled through an in-flight attempt', async () => {
  let resolvePrepare;
  const harness = createHarness({
    respond(call) {
      if (call.url === '/app/backup/restore-hosted/prepare') return new Promise((resolve) => { resolvePrepare = resolve; });
      if (call.url === '/app/backup/status') return response(status());
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
      throw new Error('unexpected fetch ' + call.url);
    },
  });
  await ready(harness);
  selectOperated(harness);
  setKey(harness, 'recovery key');
  click(harness.primary);
  await settle();
  assert.ok(harness.primary.disabled);
  harness.primary.disabled = false;
  harness.key.dispatchEvent(event('input'));
  assert.ok(harness.primary.disabled);
  resolvePrepare(response({ capability: 'capability' }));
});

// F-1: 'checked_subset' is restic's --read-data-subset selector. The last ISO
// week of the year selects the 52nd slice, and the sentence must still say one
// slice out of 52 rather than reading as a whole-backup verification.
asyncCase('the verification scope reports one slice of the data, never a snapshot count', async () => {
  const verified = Object.assign(status(), {
    enabled: true,
    last_verification: { time: 1769990000, status: 'ok', reason: null, checked_subset: '52/52', last_ok_time: 1769990000 },
  });
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return response(verified);
  } });
  await settle();
  const subset = harness.root.querySelector('[data-last-verification-subset]');
  assert.ok(subset, 'the verification scope line is mounted');
  assert.ok(!subset.hidden, 'the verification scope line is shown');
  assert.strictEqual(subset.textContent, 'checked 1 of 52 parts of your backup.');
  assert.ok(!/snapshot/.test(subset.textContent), 'the scope line never counts snapshots');
});

asyncCase('a failed or skipped check replaces prior coverage even without a backup attempt', async () => {
  for (const next of ['skipped', 'error', null]) {
    const state = { ...status(restoreOperation('restoring')), enabled: true, last_backup: null };
    const check = { status: 'ok', time: 1769990000, checked_subset: '52/52' };
    const harness = createHarness({ statusQueue: [
      { ...state, last_verification: check },
      { ...state, last_verification: { ...check, status: next } },
    ] });
    await settle();
    const scope = harness.root.querySelector('[data-last-verification-subset]');
    const outcome = harness.root.querySelector('[data-last-verification]');
    const first = outcome.textContent;
    assert.ok(first && !scope.hidden);
    await harness.runTimer(800);
    await settle();
    assert.notStrictEqual(outcome.textContent, first);
    assert.ok(scope.hidden && !scope.textContent);
  }
});

async function lastBackupReason(lastBackup) {
  const payload = Object.assign(status(), { enabled: true, last_backup: lastBackup });
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return response(payload);
  } });
  await settle();
  const reason = harness.root.querySelector('[data-backup-attempt]').hidden
    ? harness.root.querySelector('[data-last-successful-backup-reason]')
    : harness.root.querySelector('[data-last-backup-reason]');
  return reason && !reason.hidden ? reason.textContent : '';
}

asyncCase('a hosted backup failure says why it failed', async () => {
  const text = await lastBackupReason({ time: 1769990000, status: 'error', error_reason: 'broker_unreachable' });
  assert.ok(text, 'a hosted failure reason is shown');
});

asyncCase('a backup that stored an incomplete copy says so', async () => {
  const text = await lastBackupReason({ time: 1769990000, status: 'ok', error_reason: 'incomplete' });
  assert.ok(/incomplete/.test(text), 'an incomplete copy is named');
  const clean = await lastBackupReason({ time: 1769990000, status: 'ok', error_reason: null });
  assert.strictEqual(clean, '', 'a clean backup shows no reason');
});

asyncCase('a failed attempt shows its own time and preserves an incomplete successful copy', async () => {
  const earlier = 1769990000;
  const later = 1770000000;
  const payload = { ...status(), enabled: true,
    last_backup: { status: 'error', time: later, error_reason: 'timeout', last_success: {
      status: 'ok', time: earlier, snapshot_id: 'stored-copy', error_reason: 'incomplete',
    } },
  };
  const harness = createHarness({ statusQueue: [payload] });
  await settle();
  const success = harness.root.querySelector('[data-last-successful-backup]');
  const caveat = harness.root.querySelector('[data-last-successful-backup-reason]');
  const latestReason = harness.root.querySelector('[data-last-backup-reason]');
  assert.strictEqual(harness.lastBackup.title, new Date(later * 1000).toLocaleString());
  assert.strictEqual(success.title, new Date(earlier * 1000).toLocaleString());
  assert.ok(!latestReason.hidden && latestReason.textContent);
  assert.ok(!caveat.hidden && caveat.textContent);
  const details = harness.root.querySelector('[data-backup-history-details]');
  assert.ok(!details.hidden && details.querySelector('summary').textContent);
  const note = details.querySelector('[data-backup-history-note]');
  assert.ok(!note.hidden && note.textContent, 'history has a visible coverage/destination qualification');
});

asyncCase('success history distinguishes intact legacy evidence from unknown and malformed values', async () => {
  for (const [lastBackup, hasDate] of [
    [{ status: 'ok', time: 1769990000 }, true],
    [{ status: 'error', time: 1770000000 }, false],
    [{ status: null, time: null }, false],
    [{ status: 'ok', time: 1769990000, last_success: null }, false],
    [{ status: 'error', last_success: { status: 'ok', time: 'yesterday' } }, false],
    [{ status: 'error', last_success: { status: 'ok', time: 1e30 } }, false],
  ]) {
    const harness = createHarness({ statusQueue: [{ ...status(), enabled: true, last_backup: lastBackup }] });
    await settle();
    const success = harness.root.querySelector('[data-last-successful-backup]');
    assert.strictEqual(Boolean(success.title), hasDate);
    assert.ok(success.textContent, 'absence/malformed history has a visible unknown state');
  }
});

asyncCase('refresh advances attempt history without presenting retained evidence as current protection', async () => {
  const earlier = 1769990000;
  const success = { status: 'ok', time: earlier, error_reason: null };
  const initial = { ...status(restoreOperation('restoring')), enabled: true,
    last_backup: { ...success, last_success: success },
    last_success_current_setup: true,
    schedule: { enabled: true, every: 'hourly' },
  };
  const changed = { ...status(restoreOperation('restoring')), enabled: true,
    destination: { repository: 's3:other-bucket/other-backup', backend: 's3' },
    last_backup: { status: 'error', time: 1770000000, error_reason: 'timeout', last_success: success },
    last_success_current_setup: false,
    schedule: { enabled: false, every: null },
  };
  const harness = createHarness({ statusQueue: [initial, changed], respond(call, calls, queue) {
    if (call.url === '/app/backup/status' && !queue.length) return response({}, 500);
  } });
  await settle();
  const history = harness.root.querySelector('[data-last-successful-backup]');
  const setup = harness.root.querySelector('[data-last-successful-backup-setup]');
  const schedule = harness.root.querySelector('[data-backup-schedule-note]');
  assert.ok(setup.hidden && !setup.textContent, 'a copy that used the current setup needs no note');
  assert.ok(!schedule.hidden && schedule.textContent);
  const attempt = harness.root.querySelector('[data-backup-attempt]');
  assert.ok(attempt.hidden, 'the latest attempt is the same successful copy');
  const initialSetup = setup.textContent;
  const initialSchedule = schedule.textContent;
  const initialTitle = history.title;
  await harness.runTimer(800);
  await settle();
  assert.strictEqual(history.title, initialTitle);
  assert.notStrictEqual(setup.textContent, initialSetup);
  assert.notStrictEqual(schedule.textContent, initialSchedule);
  assert.notStrictEqual(harness.lastBackup.title, initialTitle);
  assert.ok(!attempt.hidden, 'a newer failed attempt has its own time');
  assert.ok(!harness.root.querySelector('[data-backup-history-note]').hidden);
  await harness.runTimer(800);
  await settle();
  assert.strictEqual(history.title, initialTitle, 'failed refresh does not manufacture or erase historical success');
  assert.ok(setup.hidden && schedule.hidden, 'a failed read cannot qualify history or schedule as current');
  assert.ok(!harness.root.querySelector('[data-backup-history-note]').hidden);
  const reloaded = createHarness({ statusQueue: [changed] });
  await settle();
  assert.strictEqual(reloaded.root.querySelector('[data-last-successful-backup]').title, initialTitle);
});

asyncCase('a single-part verification says it covered everything', async () => {
  const verified = Object.assign(status(), {
    enabled: true,
    last_verification: { time: 1769990000, status: 'ok', reason: null, checked_subset: '1/1', last_ok_time: 1769990000 },
  });
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return response(verified);
  } });
  await settle();
  const subset = harness.root.querySelector('[data-last-verification-subset]');
  assert.strictEqual(subset.textContent, 'checked all of your backup this week.');
});

asyncCase('capable host unbound restore start assigns location, avoids window.open, and exposes reopen anchor', async () => {
  const sequence = hostedSequence(status(restoreOperation('restoring')));
  const harness = createHarness({
    capable: true,
    respond: sequence,
  });
  await ready(harness);
  click(harness.showRestore);
  selectOperated(harness);
  setKey(harness, 'valid recovery key');
  click(harness.primary);
  await settle();
  await harness.runTimer(0);
  await settle();
  assert.strictEqual(harness.popups.length, 0, 'capable host does not open popups');
  assert.strictEqual(harness.location.assigned, 'https://services.solstone.app/enable/backup?nonce=nonce&intent=restore');
  assert.ok(!harness.reopen.hidden, 'reopen anchor is visible while waiting for activation');
  assert.strictEqual(harness.reopen.getAttribute('href'), 'https://services.solstone.app/enable/backup?nonce=nonce&intent=restore');

  // Clicking reopen anchor navigates top-level location
  harness.location.assigned = null;
  click(harness.reopen);
  assert.strictEqual(harness.location.assigned, 'https://services.solstone.app/enable/backup?nonce=nonce&intent=restore');
});

asyncCase('hosted restore key exchange rejecting unsafe portal URL cleans up attempt and shows error', async () => {
  const harness = createHarness({
    respond(call) {
      if (call.url === '/app/backup/restore-hosted/prepare') return response({ capability: 'cap123' });
      if (call.url === '/app/backup/restore-hosted/key') return response({ portal_url: 'javascript:alert(1)' });
      if (call.url === '/app/backup/restore-hosted/cancel') return response({ success: true });
      if (call.url === '/app/backup/status') return response(status());
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
      throw new Error('unexpected fetch ' + call.url);
    },
  });
  await ready(harness);
  click(harness.showRestore);
  selectOperated(harness);
  setKey(harness, 'key for bad portal');
  click(harness.primary);
  await settle();
  assert.strictEqual(harness.location.assigned, null, 'no location assigned on bad portal');
  assert.strictEqual(harness.popups.length, 1, 'browser popup was created');
  assert.strictEqual(harness.popups[0].closed, true, 'browser popup was closed');
  assert.ok(!harness.outcome.hidden, 'outcome error is displayed');
});

asyncCase('cancel during restore-hosted prepare releases gate and drops attempt', async () => {
  let prepareResolve;
  const harness = createHarness({
    respond(call) {
      if (call.url === '/app/backup/restore-hosted/prepare') {
        return new Promise((resolve) => { prepareResolve = resolve; });
      }
      if (call.url === '/app/backup/restore-hosted/cancel') return response(status());
      if (call.url === '/app/backup/status') return response(status());
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: {}, days: [] });
      throw new Error('unexpected fetch ' + call.url);
    },
  });
  await ready(harness);
  click(harness.showRestore);
  selectOperated(harness);
  setKey(harness, 'key for cancel test');
  click(harness.primary);
  await settle();
  // Cancel while prepare is inflight
  click(harness.attemptCancel);
  await settle();
  // Late resolution of prepare
  prepareResolve(response({ capability: 'late_cap' }));
  await settle();
  // Verify cancel POST body has capability: 'late_cap' and no key/arm/activate was called
  const cancelCalls = harness.calls.filter((c) => c.url === '/app/backup/restore-hosted/cancel');
  assert.strictEqual(cancelCalls.length, 1, 'cancel was called for late prepare');
  assert.deepStrictEqual(JSON.parse(cancelCalls[0].request.body), { capability: 'late_cap' });
  assert.strictEqual(harness.calls.filter((c) => c.url.includes('/key')).length, 0, 'no key call after cancel');
  assert.strictEqual(harness.calls.filter((c) => c.url.includes('/arm')).length, 0, 'no arm call after cancel');
  assert.strictEqual(harness.calls.filter((c) => c.url.includes('/activate')).length, 0, 'no activate call after cancel');
});

for (const boundary of ['key', 'arm', 'activate']) {
  for (const rejects of [false, true]) {
    asyncCase(`late ${boundary} ${rejects ? 'failure' : 'success'} cannot change replacement restore`, async () => {
      let completeOld;
      let rejectOld;
      let preparations = 0;
      const url = (id) => `https://services.solstone.app/enable/backup?nonce=${id}&intent=restore`;
      const harness = createHarness({ capable: true, respond(call) {
        const body = call.request.body && JSON.parse(call.request.body);
        if (call.url.endsWith('/prepare')) return response({ capability: ++preparations === 1 ? 'A' : 'B' });
        if (call.url.endsWith('/' + boundary) && body.capability === 'A') {
          return new Promise((resolve, reject) => { completeOld = resolve; rejectOld = reject; });
        }
        if (call.url.endsWith('/key')) return response({ portal_url: url(body.capability) });
        if (call.url.endsWith('/arm') || call.url.endsWith('/activate')) {
          return response(status(Object.assign(restoreOperation('restoring'), { portal_url: url(body.capability) })));
        }
        if (call.url.endsWith('/cancel')) return response(status());
      } });
      await ready(harness);
      click(harness.showRestore);
      selectOperated(harness);
      setKey(harness, 'local key A');
      click(harness.primary);
      await settle();
      if (boundary !== 'key') { await harness.runTimer(0); await settle(); }
      assert.ok(completeOld, 'old request reached the held boundary');
      click(harness.attemptCancel);
      await settle();
      setKey(harness, 'local key B');
      click(harness.primary);
      await settle();
      await harness.runTimer(0);
      await settle();
      const before = harness.calls.length;
      const outcome = harness.outcome.textContent;
      const destination = harness.location.assigned;
      if (rejects) rejectOld(new Error('old request failed'));
      else completeOld(response(boundary === 'key' ? { portal_url: url('A') }
        : status(Object.assign(restoreOperation('error', 'auth_failed'), { portal_url: url('A') }))));
      await settle(40);
      assert.strictEqual(harness.location.assigned, destination, 'old reply cannot launch');
      assert.strictEqual(harness.outcome.textContent, outcome, 'old reply cannot set error or reset UI');
      assert.strictEqual(harness.calls.length, before, 'old reply cannot poll, advance or cancel replacement');
      assert.strictEqual(harness.calls.filter(c => c.url.endsWith('/cancel')).length, 1);
      assert.deepStrictEqual(JSON.parse(harness.calls.find(c => c.url.endsWith('/cancel')).request.body), { capability: 'A' });
    });
  }
}

asyncCase('terminal arm reply stops activation and closes its browser reservation', async () => {
  const harness = createHarness({ respond(call) {
    if (call.url.endsWith('/prepare')) return response({ capability: 'terminal' });
    if (call.url.endsWith('/key')) return response({ portal_url: 'https://services.solstone.app/enable/backup?nonce=terminal' });
    if (call.url.endsWith('/arm')) return response(status(restoreOperation('error', 'restore_prepare_expired')));
  } });
  await ready(harness);
  click(harness.showRestore);
  selectOperated(harness);
  setKey(harness, 'local key');
  click(harness.primary);
  await settle();
  await harness.runTimer(0);
  await settle();
  assert.strictEqual(harness.calls.filter(c => c.url.endsWith('/activate')).length, 0);
  assert.strictEqual(harness.popups[0].closed, true);
  assert.strictEqual(harness.reopen.hidden, true);
});

for (const failure of ['reject', 'throw']) {
  asyncCase(`outside dispatch ${failure} releases only its own restore capability before arm`, async () => {
    const harness = createHarness({ capable: true, respond(call) {
      if (call.url.endsWith('/prepare')) return response({ capability: 'dispatch' });
      if (call.url.endsWith('/key')) return response({ portal_url: 'https://services.solstone.app/enable/backup?nonce=dispatch' });
      if (call.url.endsWith('/cancel')) return response(status());
    } });
    await ready(harness);
    harness.window.solstoneOutside.navigateReserved = () => {
      if (failure === 'throw') throw new Error('dispatch failed');
      return false;
    };
    click(harness.showRestore);
    selectOperated(harness);
    setKey(harness, 'local key');
    click(harness.primary);
    await settle();
    await harness.runTimer(0);
    await settle();
    assert.strictEqual(harness.calls.filter(c => c.url.endsWith('/arm') || c.url.endsWith('/activate')).length, 0);
    assert.deepStrictEqual(JSON.parse(harness.calls.find(c => c.url.endsWith('/cancel')).request.body), { capability: 'dispatch' });
    assert.ok(!harness.outcome.hidden && harness.outcome.classList.contains('is-error'));
  });
}

for (const phase of ['restoring', 'done', 'error', 'cleanup_pending', 'refused', 'needs_subscription']) {
  asyncCase(`reopen after reload follows server operation eligibility: ${phase}`, async () => {
    const operation = Object.assign(restoreOperation(phase), { portal_url: 'https://services.solstone.app/enable/backup?nonce=reloaded' });
    const harness = createHarness({ capable: true, statusQueue: [status(operation)] });
    await ready(harness);
    click(harness.showRestore);
    selectOperated(harness);
    assert.strictEqual(harness.reopen.hidden, phase !== 'restoring');
    if (phase === 'restoring') {
      const before = harness.calls.length;
      click(harness.reopen);
      assert.strictEqual(harness.location.assigned, operation.portal_url);
      assert.strictEqual(harness.calls.length, before, 'reopen repeats no preparation');
    } else assert.strictEqual(harness.reopen.href, '');
  });
}

asyncCase('a poll with no answer keeps the summary, and one the journal answers with a failure replaces it until a reload', async () => {
  let reads = 0;
  const success = { status: 'ok', time: 1770000000, snapshot_id: 'copy-a' };
  const harness = createHarness({ respond(call) {
    if (call.url !== '/app/backup/status') return undefined;
    reads += 1;
    if (reads === 2) throw new Error('temporary failed read');
    if (reads === 3) return response({ error: 'unavailable' }, 500);
    return response({ ...status(reads < 3 ? restoreOperation('restoring') : restoreOperation('done')),
      enabled: true, last_backup: success });
  } });
  await ready(harness);
  const summary = harness.root.querySelector('[data-backup-summary]');
  assert.strictEqual(summary.dataset.tone, 'neutral');
  await harness.runTimer(800);
  assert.strictEqual(summary.dataset.tone, 'neutral');
  assert.strictEqual(harness.root.getAttribute('data-state'), 'restoring', 'what runs in the journal still runs');
  await harness.runTimer(800);
  assert.strictEqual(summary.dataset.tone, 'unavailable');
  assert.strictEqual(harness.root.getAttribute('data-state'), 'restoring');
  const reloaded = createHarness({ statusQueue: [{ ...status(), enabled: true, last_backup: success }] });
  await ready(reloaded);
  assert.strictEqual(reloaded.root.querySelector('[data-backup-summary]').dataset.tone, 'neutral');
});

asyncCase('a copy whose encrypted backup was taken over says why backup is off', async () => {
  const plain = createHarness({ statusQueue: [{ ...status(), enabled: false, last_backup: null }] });
  await ready(plain);
  const off = plain.root.querySelector('[data-backup-summary]');
  assert.strictEqual(off.dataset.tone, 'neutral');
  const taken = createHarness({ statusQueue: [{ ...status(), enabled: false, last_backup: {
    status: 'cleared_superseded', time: 1770000000, error_reason: 'binding_superseded' } }] });
  await ready(taken);
  const summary = taken.root.querySelector('[data-backup-summary]');
  assert.strictEqual(summary.dataset.tone, 'attention', 'nobody chose this, so it needs the owner');
  assert.ok(summary.textContent.startsWith(off.textContent) && summary.textContent !== off.textContent,
    'it still says backup is off, and gives the reason');
});

asyncCase('a malformed fresh status cannot borrow successful facts from the previous status', async () => {
  const success = { status: 'ok', time: 1770000000, snapshot_id: 'copy-a' };
  for (const malformed of [{ success: true }, { success: true, enabled: true }]) {
    const harness = createHarness({ statusQueue: [
      { ...status(restoreOperation('restoring')), enabled: true, last_backup: success },
      malformed,
      { ...status(restoreOperation('done')), enabled: true, last_backup: success },
    ] });
    await ready(harness);
    const summary = harness.root.querySelector('[data-backup-summary]');
    assert.strictEqual(summary.dataset.tone, 'neutral');
    await harness.runTimer(800);
    assert.strictEqual(summary.dataset.tone, 'unavailable');
    await harness.runTimer(800);
    assert.strictEqual(summary.dataset.tone, 'neutral');
  }
});

asyncCase('teardown confirmation gate requires exact phrase and POSTs with no body', async () => {
  const backupJsSource = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
  const match = /"teardown_confirm_phrase":\s*"([^"]+)"/.exec(backupJsSource);
  assert.ok(match, 'backup.js must contain teardown_confirm_phrase');
  const phrase = match[1];

  let teardownCalled = false;
  let teardownRequestBody = 'uncalled';
  const harness = createHarness({
    statusQueue: [{ ...status(), enabled: true }],
    respond(call) {
      if (call.url === '/app/backup/teardown') {
        teardownCalled = true;
        teardownRequestBody = call.request.body;
        return response({ success: true, operation: { kind: 'teardown', phase: 'starting' } });
      }
    },
  });
  await ready(harness);

  click(harness.teardownOpen);
  await settle();

  assert.strictEqual(harness.teardownGate.hidden, false);
  assert.strictEqual(harness.teardownConfirm.disabled, true);
  assert.match(
    harness.teardownPrompt.textContent,
    new RegExp(`\\b${phrase.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\\b`),
    'rendered teardown prompt must match teardown_confirm_phrase',
  );

  for (const invalid of ['', 'wrong', phrase === 'erase' ? 'delete' : 'erase']) {
    harness.teardownInput.value = invalid;
    harness.teardownInput.dispatchEvent(event('input'));
    assert.strictEqual(harness.teardownConfirm.disabled, true);
    click(harness.teardownConfirm);
    assert.strictEqual(teardownCalled, false);
  }

  harness.teardownInput.value = phrase;
  harness.teardownInput.dispatchEvent(event('input'));
  assert.strictEqual(harness.teardownConfirm.disabled, false);

  click(harness.teardownConfirm);
  await settle();
  assert.strictEqual(teardownCalled, true);
  assert.strictEqual(teardownRequestBody, undefined);
});

for (const [phase, deleted] of [['wiped', true], ['binding_superseded', false]]) {
  asyncCase(`a hosted turn-off that ended ${phase} says the backup is deleted only if it was`, async () => {
    const backupJsSource = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
    const phrase = /"teardown_confirm_phrase":\s*"([^"]+)"/.exec(backupJsSource)[1];
    const guidance = deleted ? null : 'another copy has it';
    const done = { kind: 'teardown', phase: 'done', guidance, report: { remote: { phase } } };
    let current = { ...status(null, { bound: true }), enabled: true, mode: 'operated', recovery_key_confirmed: true };
    const harness = createHarness({
      respond(call) {
        if (call.url === '/app/backup/teardown') return response(current = status(done));
        if (call.url === '/app/backup/status') return response(current);
      },
    });
    await ready(harness);
    click(harness.teardownOpen);
    await settle();
    harness.teardownInput.value = phrase;
    harness.teardownInput.dispatchEvent(event('input'));
    click(harness.teardownConfirm);
    await settle();
    assert.strictEqual(harness.root.querySelector('[data-backup-panel="intro"]').hidden, false);
    assert.strictEqual(harness.root.querySelector('[data-teardown-done-banner]').hidden, !deleted);
    assert.strictEqual(harness.root.querySelector('[data-operation-error]').textContent, guidance || '');

    // Anything that runs next replaces that result, and the page comes back here.
    current = status({ kind: 'restore_hosted', phase: 'error', reason_code: 'cancelled' });
    harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
    await settle();
    click(harness.panelCancel);
    await settle();
    assert.strictEqual(harness.root.querySelector('[data-backup-panel="intro"]').hidden, false);
    assert.strictEqual(harness.root.querySelector('[data-teardown-done-banner]').hidden, !deleted);
  });
}

for (const [cleared, panel] of [[true, 'intro'], [false, 'management']]) {
  asyncCase('a turn-off that stopped partway leaves the page on ' + panel, async () => {
    const backupJsSource = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
    const phrase = /"teardown_confirm_phrase":\s*"([^"]+)"/.exec(backupJsSource)[1];
    const held = { kind: 'teardown', phase: 'error', reason_code: 'teardown_partial' };
    const on = { ...status(), enabled: true, mode: 'byo', recovery_key_confirmed: true };
    const harness = createHarness({
      statusQueue: [on],
      respond(call) {
        if (call.url === '/app/backup/teardown') return response(cleared ? status(held) : { ...on, operation: held });
      },
    });
    await ready(harness);
    click(harness.teardownOpen);
    await settle();
    harness.teardownInput.value = phrase;
    harness.teardownInput.dispatchEvent(event('input'));
    click(harness.teardownConfirm);
    await settle();
    assert.strictEqual(harness.root.querySelector(`[data-backup-panel="${panel}"]`).hidden, false);
    assert.strictEqual(harness.root.querySelector('[data-teardown-done-banner]').hidden, true);
  });
}

asyncCase('teardown gate blocks delete confirm while backup-only originals exist and manages focus', async () => {
  const MiB = 1000000;
  const backupJsSource = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
  const phrase = /"teardown_confirm_phrase":\s*"([^"]+)"/.exec(backupJsSource)[1];
  const stakesByMode = {};

  for (const mode of ['byo', 'operated']) {
    let teardownPosts = 0;
    let restorePayloads = [];
    const harness = createHarness({
      statusQueue: [{ ...status(), enabled: true, mode }],
      respond(call) {
        if (call.url === '/app/backup/offload/status') {
          return response({
            success: true,
            offload: { enabled: true },
            backup_only: { complete: true, degraded: false, total_days: 2, total_bytes: 5 * MiB },
            days: [{ day: '20260101', raw_media_bytes: 0, raw_media_complete: true, backup_only_bytes: 5 * MiB, backup_only_segments: 1, backup_only_complete: true }],
          });
        }
        if (call.url === '/app/backup/teardown') {
          teardownPosts += 1;
          return response({ success: true, operation: { kind: 'teardown', phase: 'starting' } });
        }
        if (call.url === '/app/backup/offload/restore') {
          restorePayloads.push(JSON.parse(call.request.body));
          return response({ success: true, operation: { kind: 'offload_restore', phase: 'restoring' } });
        }
      },
    });
    await ready(harness);

    click(harness.teardownOpen);
    await settle();

    assert.strictEqual(harness.teardownGate.hidden, false);
    assert.strictEqual(harness.teardownGate.getAttribute('data-teardown-mode'), 'blocked');
    assert.strictEqual(harness.document.activeElement, harness.teardownCancel);
    assert.strictEqual(harness.teardownConfirmField.hidden, true);
    assert.strictEqual(harness.teardownConfirm.hidden, true);
    assert.strictEqual(harness.teardownConfirm.disabled, true);
    assert.strictEqual(harness.teardownRestoreFirst.hidden, false);
    assert.strictEqual(harness.teardownRestoreFirst.disabled, false);
    assert.strictEqual(harness.teardownRestoreFirst.classList.contains('primary'), true);
    assert.ok(harness.teardownStakes.textContent.trim().length > 0);
    stakesByMode[mode] = harness.teardownStakes.textContent;

    harness.teardownInput.value = phrase;
    harness.teardownInput.dispatchEvent(event('input'));
    assert.strictEqual(harness.teardownConfirm.disabled, true);
    click(harness.teardownConfirm);
    await settle();
    assert.strictEqual(teardownPosts, 0);

    click(harness.teardownCancel);
    await settle();
    assert.strictEqual(harness.teardownGate.hidden, true);
    assert.strictEqual(harness.teardownGate.getAttribute('data-teardown-mode'), null);
    assert.strictEqual(harness.document.activeElement, harness.teardownOpen);

    click(harness.teardownOpen);
    await settle();
    click(harness.teardownRestoreFirst);
    await settle();
    assert.deepStrictEqual(restorePayloads, [{ all: true }]);
    assert.strictEqual(harness.teardownGate.hidden, true);
    assert.strictEqual(harness.document.activeElement, harness.teardownOpen);
  }

  assert.notStrictEqual(stakesByMode.byo, stakesByMode.operated);
});

asyncCase('teardown gate stays phrase-gated when offload status is unavailable, degraded, or incomplete', async () => {
  const backupJsSource = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
  const phrase = /"teardown_confirm_phrase":\s*"([^"]+)"/.exec(backupJsSource)[1];

  const cases = [
    { name: 'http-error', offload: () => response({ success: false, error: 'unavailable' }, 500) },
    { name: 'degraded', offload: () => response({ success: true, offload: { enabled: true }, backup_only: { complete: false, degraded: true, total_days: null, total_bytes: null }, days: [] }) },
    { name: 'incomplete', offload: () => response({ success: true, offload: { enabled: true }, backup_only: { complete: false, degraded: false, unknown_files: 1, total_days: null, total_bytes: null }, days: [] }) },
    { name: 'incomplete-numeric', offload: () => response({ success: true, offload: { enabled: true }, backup_only: { complete: false, degraded: false, total_days: 2, total_bytes: 1024 }, days: [] }) },
    { name: 'complete-omitted', offload: () => response({ success: true, offload: { enabled: true }, backup_only: { degraded: false, total_days: 2, total_bytes: 1024 }, days: [] }) },
  ];

  for (const scenario of cases) {
    const stakesByMode = {};
    for (const mode of ['byo', 'operated']) {
      let teardownCalled = false;
      let teardownBody = 'uncalled';
      const harness = createHarness({
        statusQueue: [{ ...status(), enabled: true, mode }],
        respond(call) {
          if (call.url === '/app/backup/offload/status') return scenario.offload();
          if (call.url === '/app/backup/teardown') {
            teardownCalled = true;
            teardownBody = call.request.body;
            return response({ success: true, operation: { kind: 'teardown', phase: 'starting' } });
          }
        },
      });
      await ready(harness);

      click(harness.teardownOpen);
      await settle();

      assert.strictEqual(harness.teardownGate.hidden, false, `${scenario.name} ${mode}`);
      assert.strictEqual(harness.teardownGate.getAttribute('data-teardown-mode'), null, `${scenario.name} ${mode}`);
      assert.strictEqual(harness.teardownConfirmField.hidden, false, `${scenario.name} ${mode}`);
      assert.strictEqual(harness.teardownConfirm.hidden, false, `${scenario.name} ${mode}`);
      assert.strictEqual(harness.teardownConfirm.disabled, true, `${scenario.name} ${mode}`);
      assert.strictEqual(harness.teardownRestoreFirst.hidden, false, `${scenario.name} ${mode}`);
      assert.strictEqual(harness.teardownRestoreFirst.disabled, false, `${scenario.name} ${mode}`);
      assert.strictEqual(harness.teardownRestoreFirst.classList.contains('primary'), false, `${scenario.name} ${mode}`);
      assert.ok(harness.teardownStakes.textContent.trim().length > 0, `${scenario.name} ${mode}`);
      stakesByMode[mode] = harness.teardownStakes.textContent;

      harness.teardownInput.value = phrase;
      harness.teardownInput.dispatchEvent(event('input'));
      assert.strictEqual(harness.teardownConfirm.disabled, false, `${scenario.name} ${mode}`);
      click(harness.teardownConfirm);
      await settle();
      assert.strictEqual(teardownCalled, true, `${scenario.name} ${mode}`);
      assert.strictEqual(teardownBody, undefined, `${scenario.name} ${mode}`);
    }
    assert.notStrictEqual(stakesByMode.byo, stakesByMode.operated, scenario.name);
  }
});

asyncCase('teardown gate updates live across blocked and zero transitions and disarms typed confirm on reverse transition', async () => {
  const MiB = 1000000;
  const backupJsSource = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
  const phrase = /"teardown_confirm_phrase":\s*"([^"]+)"/.exec(backupJsSource)[1];

  let offloadPayload = {
    success: true,
    offload: { enabled: true },
    backup_only: { complete: true, degraded: false, total_days: 1, total_bytes: 3 * MiB },
    days: [{ day: '20260101', raw_media_bytes: 0, raw_media_complete: true, backup_only_bytes: 3 * MiB, backup_only_segments: 1, backup_only_complete: true }],
  };
  let teardownPosts = 0;

  const harness = createHarness({
    realtime: true,
    respond(call) {
      if (call.url === '/app/backup/status') return response({ ...status(), enabled: true, mode: 'byo' });
      if (call.url === '/app/backup/offload/status') return response(offloadPayload);
      if (call.url === '/app/backup/offload/restore') {
        return response({ success: false, reason_code: 'backup_busy' }, 409);
      }
      if (call.url === '/app/backup/teardown') {
        teardownPosts += 1;
        return response({ success: true, operation: { kind: 'teardown', phase: 'starting' } });
      }
    },
  });
  await ready(harness);

  click(harness.teardownOpen);
  await settle();
  assert.strictEqual(harness.teardownGate.getAttribute('data-teardown-mode'), 'blocked');

  // Trigger a status error inside blocked mode so we can verify mode change clears it.
  click(harness.teardownRestoreFirst);
  await settle();
  assert.ok(harness.teardownStatus.textContent.trim().length > 0);
  assert.strictEqual(harness.teardownGate.hidden, false);

  // Transition blocked -> zero via live offload refresh.
  offloadPayload = {
    success: true,
    offload: { enabled: true },
    backup_only: { complete: true, degraded: false, total_days: 0, total_bytes: 0 },
    days: [],
  };
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' });
  await settle();
  assert.strictEqual(harness.teardownGate.getAttribute('data-teardown-mode'), null);
  assert.strictEqual(harness.teardownConfirmField.hidden, false);
  assert.strictEqual(harness.teardownConfirm.hidden, false);
  assert.strictEqual(harness.teardownRestoreFirst.hidden, true);
  assert.strictEqual(harness.teardownStatus.textContent, '');

  // Identical-mode refresh preserves an in-progress typed confirm phrase.
  harness.teardownInput.value = phrase;
  harness.teardownInput.dispatchEvent(event('input'));
  assert.strictEqual(harness.teardownConfirm.disabled, false);
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' });
  await settle();
  assert.strictEqual(harness.teardownInput.value, phrase);
  assert.strictEqual(harness.teardownConfirm.disabled, false);

  // Reverse transition zero -> blocked clears input, moves focus off the hidden input,
  // hides/disables confirm, and blocks POST.
  harness.teardownInput.focus();
  assert.strictEqual(harness.document.activeElement, harness.teardownInput);
  offloadPayload = {
    success: true,
    offload: { enabled: true },
    backup_only: { complete: true, degraded: false, total_days: 1, total_bytes: 4 * MiB },
    days: [{ day: '20260102', raw_media_bytes: 0, raw_media_complete: true, backup_only_bytes: 4 * MiB, backup_only_segments: 1, backup_only_complete: true }],
  };
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' });
  await settle();
  assert.strictEqual(harness.teardownGate.getAttribute('data-teardown-mode'), 'blocked');
  assert.strictEqual(harness.document.activeElement, harness.teardownCancel);
  assert.strictEqual(harness.teardownInput.value, '');
  assert.strictEqual(harness.teardownConfirmField.hidden, true);
  assert.strictEqual(harness.teardownConfirm.hidden, true);
  assert.strictEqual(harness.teardownConfirm.disabled, true);

  harness.teardownInput.value = phrase;
  harness.teardownInput.dispatchEvent(event('input'));
  assert.strictEqual(harness.teardownConfirm.disabled, true);
  click(harness.teardownConfirm);
  await settle();
  assert.strictEqual(teardownPosts, 0);
});

asyncCase('unsupported host hides media-offload enrollment while keeping backup controls', async () => {
  const harness=createHarness({
    statusQueue:[{...status(),enabled:true,confirmed_recovery_key:true}],
    respond(call) {
      if(call.url === '/app/backup/offload/status') return response({success:true,enable_supported:false,offload:{enabled:false},days:[]});
    },
  });
  await ready(harness);
  assert.strictEqual(harness.root.querySelector('[data-offload-enable-form]').hidden,true);
  assert.strictEqual(harness.root.querySelector('[data-offload-unsupported]').hidden,false);
  assert.ok(harness.root.querySelector('[data-retention-form]'));
});


for (const savedDestination of [null, { repository: 's3:https://storage.example/bucket/old', backend: 's3', credentials_set: true }]) {
  asyncCase('confirmed inactive setup resumes destination with ' + (savedDestination ? 'saved credentials' : 'no destination'), async () => {
    const harness = createHarness({ statusQueue: [Object.assign(status(), {
      recovery_key_confirmed: true, destination: savedDestination,
    })] });
    await settle();
    assert.ok(!harness.destination.hidden, 'confirmed setup resumes at its editable destination');
    assert.ok(!harness.destinationForm.hidden && !harness.enableBackup.disabled);
    assert.ok(harness.calls.every((call) => !call.request.method || call.request.method === 'GET'), 'complete boot ledger has no mutations');
  });
}

for (const payload of [status(), Object.assign(status(), { enabled: true, recovery_key_confirmed: true }), Object.assign(status(), { mode: 'operated', recovery_key_confirmed: true })]) {
  asyncCase('setup entry preserves ' + (payload.enabled ? 'enabled' : payload.mode === 'operated' ? 'operated' : 'unconfirmed') + ' state', async () => {
    const harness = createHarness({ statusQueue: [payload] });
    await settle();
    const panel = payload.enabled || payload.mode === 'operated' ? harness.management : harness.root.querySelector('[data-backup-panel="intro"]');
    assert.ok(!panel.hidden);
    assert.ok(harness.calls.every((call) => !call.request.method || call.request.method === 'GET'));
  });
}

for (const [reasonCode, saved] of [['repo_exists', true], ['auth_failed', false]]) {
  asyncCase('resumed destination save remains editable and enable follows whether it was saved: ' + reasonCode, async () => {
    const resumed = Object.assign(status(), { recovery_key_confirmed: true });
    const harness = createHarness({ statusQueue: [resumed], respond(call) {
      if (call.url === '/app/backup/destination') return response(Object.assign({}, resumed, { destination_status: { reason_code: reasonCode, saved } }));
      if (call.url === '/app/backup/enable') return response(Object.assign({}, resumed, { enabled: true }));
    } });
    await settle();
    assert.ok(!harness.destination.hidden);
    const fields = harness.destinationForm.elements;
    fields.repository.value = 's3:https://storage.example/bucket/replacement';
    fields.access_key_id.value = 'replacement-id';
    fields.secret_access_key.value = 'synthetic-secret';
    harness.destinationForm.dispatchEvent(event('submit'));
    await settle();
    const posts = () => harness.calls.filter((call) => call.request.method === 'POST');
    assert.deepStrictEqual(posts().map((call) => call.url), ['/app/backup/destination']);
    assert.deepStrictEqual(JSON.parse(posts()[0].request.body), {
      repository: fields.repository.value, backend: 's3',
      credentials: { access_key_id: 'replacement-id', secret_access_key: 'synthetic-secret' },
    });
    assert.ok(!harness.destination.hidden && !harness.saveDestination.disabled);
    assert.ok(!harness.destinationStatus.hidden && harness.destinationStatus.textContent.length > 0);
    assert.strictEqual(fields.repository.value, 's3:https://storage.example/bucket/replacement');
    assert.strictEqual(harness.enableBackup.disabled, !saved);
    if (!saved) return;
    click(harness.enableBackup);
    await settle();
    assert.deepStrictEqual(posts().map((call) => call.url), ['/app/backup/destination', '/app/backup/enable']);
    assert.ok(!harness.management.hidden);
  });
}

asyncCase('initial panel decisions match between view and BackupStatus helper', async () => {
  const panelCases = [
    [status(), 'intro'],
    [Object.assign(status(), { recovery_key_confirmed: true, enabled: false, mode: 'byo', operation: null, cleanup_admission: null }), 'destination'],
    [Object.assign(status(), { enabled: true, operation: null }), 'management'],
    [Object.assign(status(), { mode: 'operated', enabled: false, operation: null, recovery_key_confirmed: false }), 'management'],
    [Object.assign(status(restoreOperation('restoring')), { enabled: true }), 'management'],
    [Object.assign(status(restoreOperation('restoring')), { enabled: false, mode: 'byo' }), 'destination'],
    [Object.assign(status(), { cleanup_admission: 'pending', enabled: false, mode: 'byo', operation: null }), 'destination'],
    [Object.assign(status(), { cleanup_admission: 'contended', enabled: false, mode: 'byo', operation: null }), 'destination'],
    [Object.assign(status(restoreOperation('cleanup_pending')), { enabled: false, mode: 'byo' }), 'destination'],
    [Object.assign(status(restoreOperation('done')), { enabled: false, mode: 'byo', cleanup_admission: null, recovery_key_confirmed: false }), 'intro'],
  ];

  for (const [payload, expectedPanel] of panelCases) {
    const harness = createHarness({ statusQueue: [payload] });
    await settle();
    const visiblePanels = harness.root.querySelectorAll('[data-backup-panel]').filter((panel) => !panel.hidden);
    assert.strictEqual(visiblePanels.length, 1, `expected exactly one visible panel for ${expectedPanel}`);
    assert.strictEqual(visiblePanels[0].getAttribute('data-backup-panel'), expectedPanel);
    assert.strictEqual(harness.window.BackupStatus.initialPanel(payload), expectedPanel);
  }
});

for (const routine of ['run', 'verify', 'prune']) {
  for (const mobile of [false, true]) {
    asyncCase(`backup ${routine} ${mobile ? 'embedded' : 'desktop'} completion refreshes the visible result`, async () => {
      const before = { ...status(), enabled: true, last_backup: { status: 'ok', time: 1770000000 } };
      const after = { ...before, last_backup: { status: 'error', time: 1770000100, error_reason: 'key_rejected', last_success: before.last_backup } };
      const harness = createHarness({ realtime: true, statusQueue: [before, after] });
      await ready(harness);
      const previous = harness.lastBackup.textContent;
      const success = harness.root.querySelector('[data-last-successful-backup]').title;
      harness.emit({ event: 'started', service: 'backup', routine: 'backup:' + routine });
      harness.emit({ event: 'stopped', service: 'maintenance:indexer:drain', exit_code: 0 });
      assert.strictEqual(harness.calls.length, 0);
      harness.emit(mobile
        ? { event: 'stopped', service: 'backup', routine: 'backup:' + routine, exit_code: 1 }
        : { event: 'stopped', service: 'maintenance:backup:' + routine,
          cmd: ['solstone', 'journal', 'maintenance', 'run', 'backup:' + routine], exit_code: 1 });
      await settle();
      assert.deepStrictEqual(harness.calls.map((call) => call.url), ['/app/backup/status']);
      assert.notStrictEqual(harness.lastBackup.textContent, previous);
      assert.strictEqual(harness.root.querySelector('[data-last-successful-backup]').title, success);
      assert.strictEqual(harness.root.querySelector('[data-backup-history-note]').hidden, false);
    });
  }
}

for (const mobile of [false, true]) {
  for (const exitCode of [0, 4]) {
    asyncCase(`offload ${mobile ? 'embedded' : 'desktop'} exit ${exitCode} refreshes history without completing a newer operation`, async () => {
      const earlier = 1760000000;
      const current = 1770000000;
      const operation = offloadRestoreOperation({ files_restored: 1, bytes_restored: 1024 }, 'restoring');
      const retained = { status: 'ok', time: earlier, error_reason: 'incomplete', setup_fingerprint: 'previous-setup' };
      const backup = { ...status(operation), enabled: true, recovery_key_confirmed: true,
        last_backup: { status: 'error', time: current, error_reason: 'timeout', last_success: retained } };
      let offload = { success: true, offload: { enabled: true }, days: [],
        last_offload: { status: 'ok', time: earlier, last_ok_time: earlier } };
      const harness = createHarness({ realtime: true, respond(call) {
        if (call.url === '/app/backup/status') return response(backup);
        if (call.url === '/app/backup/offload/status') return response(offload);
      } });
      await ready(harness);
      const phase = harness.root.getAttribute('data-state');
      const result = restoreReportNodes(harness).summary.textContent;
      const success = harness.root.querySelector('[data-last-successful-backup]').title;
      const caveat = harness.root.querySelector('[data-last-successful-backup-reason]').textContent;
      offload = { ...offload, last_offload: { status: 'stalled', time: current,
        reason: 'confirm_failed', last_ok_time: earlier } };
      harness.emit({ event: 'started', service: 'backup', routine: 'backup:offload' });
      assert.strictEqual(harness.calls.length, 0);
      harness.emit(mobile
        ? { event: 'stopped', service: 'backup', routine: 'backup:offload', ref: 'older-offload', exit_code: exitCode }
        : { event: 'stopped', service: 'maintenance:backup:offload', ref: 'older-offload', exit_code: exitCode });
      await settle(32);
      assert.deepStrictEqual(harness.calls.map((call) => call.url).sort(), ['/app/backup/offload/status', '/app/backup/status']);
      assert.strictEqual(harness.lastOffload.getAttribute('data-result-status'), 'stalled');
      assert.strictEqual(harness.lastOffload.title, new Date(current * 1000).toLocaleString());
      assert.strictEqual(harness.runSuccessTime.title, new Date(earlier * 1000).toLocaleString());
      assert.strictEqual(harness.root.getAttribute('data-state'), phase);
      assert.strictEqual(phase, 'restoring');
      assert.strictEqual(restoreReportNodes(harness).summary.textContent, result);
      assert.strictEqual(harness.root.querySelector('[data-last-successful-backup]').title, success);
      assert.strictEqual(harness.root.querySelector('[data-last-successful-backup-reason]').textContent, caveat);
      assert.ok(/incomplete/.test(caveat));
    });
  }
}

asyncCase('offload completion during an older pending read follows it once with current history', async () => {
  let release;
  let reads = 0;
  const previous = { success: true, offload: { enabled: true }, days: [],
    last_offload: { status: 'ok', time: 1760000000, last_ok_time: 1760000000 } };
  const latest = { ...previous, last_offload: { status: 'stalled', time: 1770000000,
    reason: 'confirm_failed', last_ok_time: 1760000000 } };
  const harness = createHarness({ realtime: true, respond(call) {
    if (call.url === '/app/backup/offload/status') {
      reads += 1;
      return reads === 1 ? new Promise((resolve) => { release = resolve; }) : response(latest);
    }
  } });
  await ready(harness);
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload', exit_code: 4 });
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload', exit_code: 4 });
  await settle();
  assert.strictEqual(reads, 1, 'the older read owns the outstanding request');
  release(response(previous));
  await settle(32);
  assert.strictEqual(reads, 2, 'one trailing read observes the current result');
  assert.strictEqual(harness.lastOffload.getAttribute('data-result-status'), 'stalled');
  assert.strictEqual(harness.lastOffload.title, new Date(1770000000 * 1000).toLocaleString());
  assert.strictEqual(harness.runSuccessTime.title, new Date(1760000000 * 1000).toLocaleString());
});

asyncCase('completion during a pending initial read follows it once and recovers an initial failure', async () => {
  let release;
  let reads = 0;
  const harness = createHarness({ realtime: true, respond(call) {
    if (call.url !== '/app/backup/status') return undefined;
    reads += 1;
    if (reads === 1) return new Promise((resolve) => { release = resolve; });
    return response({ ...status(), enabled: true, last_backup: { status: 'ok', time: 1770000200 } });
  } });
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:verify' });
  assert.strictEqual(reads, 1, 'pending initial read is shared');
  release(response({ error: 'unavailable' }, 500));
  await settle(32);
  assert.strictEqual(reads, 2, 'one trailing read observes the terminal result');
  assert.strictEqual(harness.root.querySelector('[data-backup-loading]').hidden, true);
  assert.strictEqual(harness.management.hidden, false);
  assert.notStrictEqual(harness.root.querySelector('[data-backup-summary]').dataset.tone, 'unavailable');
});

asyncCase('completion shares a pending poll and follows its older result', async () => {
  let release;
  let reads = 0;
  const active = { ...status(restoreOperation('restoring')), enabled: true };
  const done = { ...status(restoreOperation('done')), enabled: true,
    last_backup: { status: 'ok', time: 1770000300 } };
  const harness = createHarness({ realtime: true, respond(call) {
    if (call.url !== '/app/backup/status') return undefined;
    reads += 1;
    if (reads === 2) return new Promise((resolve) => { release = resolve; });
    return response(reads === 1 ? active : done);
  } });
  await ready(harness);
  const poll = harness.runTimer(800);
  await settle();
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
  assert.strictEqual(reads, 2, 'event cannot start a parallel status read');
  release(response(active));
  await poll;
  await settle(32);
  assert.strictEqual(reads, 3);
  assert.strictEqual(harness.root.getAttribute('data-state'), 'done');
  assert.ok(!harness.timers.some((timer) => !timer.cleared && timer.delay === 800));
});

asyncCase('late backup acceptance does not overwrite a newer completion read', async () => {
  let releasePost;
  let current = { ...status(), enabled: true, last_backup: { status: 'ok', time: 1770000000 } };
  const old = current;
  const harness = createHarness({ realtime: true, respond(call) {
    if (call.url === '/app/backup/backup-now') return new Promise((resolve) => { releasePost = resolve; });
    if (call.url === '/app/backup/status') return response(current);
    return undefined;
  } });
  await ready(harness);
  click(harness.backupNow);
  await settle();
  current = { ...old, last_backup: { status: 'error', time: 1770000400, error_reason: 'key_rejected', last_success: old.last_backup } };
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run', exit_code: 1 });
  await settle();
  const newest = harness.lastBackup.textContent;
  releasePost(response(old));
  await settle(32);
  assert.strictEqual(harness.lastBackup.textContent, newest);
  assert.strictEqual(harness.calls.filter((call) => call.url === '/app/backup/status').length, 2);
});

asyncCase('reconnect recovers a missed result and preserves incomplete success history', async () => {
  let current = { ...status(), enabled: true, last_backup: { status: 'error', time: 1770000000 } };
  let offload = { success: true, offload: { enabled: true }, days: [],
    last_offload: { status: 'ok', time: 1760000000, last_ok_time: 1760000000 } };
  const harness = createHarness({ realtime: true, respond(call) {
    if (call.url === '/app/backup/status') return response(current);
    if (call.url === '/app/backup/offload/status') return response(offload);
    return undefined;
  } });
  await ready(harness);
  harness.connection(false);
  current = { ...status(), enabled: true, last_backup: {
    status: 'ok', time: 1770000500, error_reason: 'incomplete', setup_fingerprint: 'previous-setup',
  } };
  offload = { ...offload, last_offload: { status: 'stalled', time: 1770000500,
    reason: 'confirm_failed', last_ok_time: 1760000000 } };
  harness.connection(true);
  await settle(32);
  assert.deepStrictEqual(harness.calls.map((call) => call.url).sort(), ['/app/backup/offload/status', '/app/backup/status']);
  assert.strictEqual(harness.lastOffload.getAttribute('data-result-status'), 'stalled');
  assert.strictEqual(harness.runSuccessTime.title, new Date(1760000000 * 1000).toLocaleString());
  assert.strictEqual(harness.root.querySelector('[data-last-successful-backup-reason]').hidden, false);
  const summary = harness.root.querySelector('[data-backup-summary]');
  const expected = harness.window.BackupStatus.select(current);
  assert.strictEqual(summary.dataset.tone, expected.tone);
});

asyncCase('reconnect can recover after the initial status request has already failed', async () => {
  let fail = true;
  const harness = createHarness({ realtime: true, respond(call) {
    if (call.url === '/app/backup/status') return fail
      ? response({ error: 'unavailable' }, 503) : response({ ...status(), enabled: true });
    return undefined;
  } });
  await ready(harness);
  assert.strictEqual(harness.root.querySelector('[data-backup-loading]').hidden, false);
  fail = false;
  harness.connection(false);
  harness.connection(true);
  await settle(32);
  assert.strictEqual(harness.root.querySelector('[data-backup-loading]').hidden, true);
  assert.strictEqual(harness.management.hidden, false);
});

asyncCase('detached workspaces dispose subscriptions and ignore an in-flight response', async () => {
  let release;
  let reads = 0;
  const harness = createHarness({ realtime: true, respond(call) {
    if (call.url !== '/app/backup/status') return undefined;
    reads += 1;
    if (reads === 2) return new Promise((resolve) => { release = resolve; });
    return response({ ...status(), enabled: true });
  } });
  await ready(harness);
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
  await settle();
  const previous = harness.lastBackup.textContent;
  harness.detach();
  assert.strictEqual(harness.subscriptions(), 0);
  release(response({ ...status(), enabled: true, last_backup: { status: 'ok', time: 1770000600 } }));
  await settle();
  assert.strictEqual(harness.lastBackup.textContent, previous);
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
  assert.strictEqual(reads, 2);
  const replacement = createHarness({ realtime: true });
  await ready(replacement);
  assert.strictEqual(replacement.subscriptions(), 2);
});

testCase('a restore from setup or a retried restore reads as a restore, never as unavailable', () => {
  const harness = createHarness();
  const backedUp = { ...status(), enabled: true, last_backup: { status: 'ok', time: 1770000600 } };
  const done = harness.window.BackupStatus.select({
    ...backedUp, operation: { kind: 'restore_recovery', phase: 'done', reason_code: null },
  });
  assert.notStrictEqual(done.tone, 'unavailable', done.text);
  assert.strictEqual(done.text, harness.window.BackupStatus.select(backedUp).text);
  const failed = harness.window.BackupStatus.select({
    ...backedUp, operation: { kind: 'restore_recovery', phase: 'error', reason_code: 'restore_failed' },
  });
  assert.strictEqual(failed.tone, 'attention');
  assert.ok(failed.text.includes("restore: couldn't finish."), failed.text);
});

testCase('a paused backup reads as the owner\'s choice, never as failing', () => {
  const harness = createHarness();
  const view = harness.window.BackupStatus.select({
    ...status(), enabled: true, paused_at: 1770000000,
    last_backup: { status: 'error', error_reason: 'timeout', time: 1769990000 },
  });
  assert.strictEqual(view.tone, 'neutral');
  assert.ok(view.text.startsWith('you paused backup on '), view.text);
});

asyncCase('paused hides back up now and pause, and resume posts', async () => {
  const paused = { ...status(), enabled: true, paused_at: 1770000000 };
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return response(paused);
    if (call.url === '/app/backup/resume') return response({ ...paused, paused_at: null });
    return undefined;
  } });
  await ready(harness);
  assert.strictEqual(harness.pausedSection.hidden, false);
  assert.strictEqual(harness.backupNow.hidden, true);
  assert.strictEqual(harness.pauseSection.hidden, true);
  click(harness.resume);
  await settle();
  assert.ok(harness.calls.some((call) => call.url === '/app/backup/resume'));
  assert.strictEqual(harness.pausedSection.hidden, true);
  assert.strictEqual(harness.backupNow.hidden, false);
  assert.strictEqual(harness.pauseSection.hidden, false);
});

asyncCase('a different repository asks first, then posts the confirmation', async () => {
  const on = { ...status(), enabled: true, mode: 'byo',
    destination: { repository: 's3:host/bucket/old', backend: 's3', credentials_set: true } };
  const posted = [];
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return response(on);
    if (call.url === '/app/backup/destination') {
      const body = JSON.parse(call.request.body);
      posted.push(body);
      return body.confirm_new_repository
        ? response({ error: 'x', reason_code: 'bucket_not_found' }, 400) : undefined;
    }
    return undefined;
  } });
  await ready(harness);
  assert.strictEqual(harness.byoLocation.hidden, false);
  click(harness.destinationEdit);
  await settle();
  assert.strictEqual(harness.destination.hidden, false);
  assert.strictEqual(harness.enableBackup.hidden, true);
  assert.strictEqual(harness.destinationForm.elements.repository.value, 's3:host/bucket/old');
  harness.destinationForm.elements.repository.value = 's3:host/bucket/new';
  harness.destinationForm.dispatchEvent(event('submit', { cancelable: true }));
  await settle();
  assert.strictEqual(posted.length, 0);
  assert.strictEqual(harness.switchGate.hidden, false);
  click(harness.switchConfirm);
  await settle();
  assert.strictEqual(posted.length, 1);
  assert.strictEqual(posted[0].confirm_new_repository, true);
  assert.ok(harness.destinationStatus.textContent.includes('a bucket by that name, so nothing was saved'));
  assert.strictEqual(harness.destinationStatus.getAttribute('data-tone'), 'refused');
  assert.strictEqual(harness.destination.hidden, false);
});

const EARLIER = 's3:host/bucket/earlier';
const askingOperation = (repository = EARLIER) => ({ kind: 'enable', phase: 'error', reason_code: 'existing_backup', detail: repository, elapsed_ms: 1 });
const setUp = (operation = null, repository = EARLIER) => ({ ...status(operation), recovery_key_confirmed: true,
  destination: { repository, backend: 's3', credentials_set: true } });
const allText = (element) => [element.textContent, ...element.children.map(allText)].filter(Boolean).join(' ');
function typeDestination(harness, repository) {
  const fields = harness.destinationForm.elements;
  fields.repository.value = repository;
  fields.access_key_id.value = 'made-up';
  fields.secret_access_key.value = 'made-up-secret';
  harness.destinationForm.dispatchEvent(event('input'));
}

for (const [answered, start] of [['in the answer', 'step'], ['by a poll', 'step'], ['by a poll', 'key']]) {
  asyncCase('turning on asks about a backup already there, ' + answered + ', from the ' + start, async () => {
    let current = setUp();
    if (start === 'key') current = { ...current, recovery_key_confirmed: false };
    const posted = [];
    const harness = createHarness({ respond(call) {
      if (call.url === '/app/backup/status') return response(current);
      if (call.url === '/app/backup/confirm') { current = setUp(); return response(current); }
      if (call.url !== '/app/backup/enable') return undefined;
      posted.push(call.request.body ? JSON.parse(call.request.body) : null);
      if (posted.length > 1) { current = { ...setUp(), enabled: true }; return response(current); }
      current = setUp(askingOperation());
      return response(answered === 'by a poll' ? setUp({ kind: 'enable', phase: 'setting_up' }) : current);
    } });
    await ready(harness);
    if (start === 'key') harness.confirmForm.dispatchEvent(event('submit', { bubbles: true, cancelable: true }));
    else click(harness.enableBackup);
    await settle();
    if (answered === 'by a poll') { harness.runTimer(800); await settle(); }
    assert.strictEqual(harness.destination.hidden, false);
    assert.strictEqual(harness.existingGate.hidden, false);
    assert.strictEqual(harness.existingRepository.textContent, EARLIER);
    assert.strictEqual(harness.banner.hidden, true, 'a question is not a failure');
    assert.deepStrictEqual(posted, [null]);
    // Another tab saves a different destination while the question is open.
    current = setUp(askingOperation(), 's3:host/bucket/other');
    click(harness.existingConfirm);
    await settle();
    assert.deepStrictEqual(posted, [null, { use_existing_backup: EARLIER }]);
    assert.strictEqual(harness.management.hidden, false);
  });
}

asyncCase('turning on says what the destination refused', async () => {
  const refused = { ...askingOperation(), reason_code: 'auth_failed', detail: null };
  const harness = createHarness({ statusQueue: [setUp(refused)] });
  await ready(harness);
  assert.strictEqual(harness.destination.hidden, false);
  assert.strictEqual(harness.banner.hidden, false);
  assert.ok(allText(harness.banner).includes('the destination rejected the key or credentials'), allText(harness.banner));
});

asyncCase('a question about storage that is no longer the saved one is not asked', async () => {
  const harness = createHarness({ statusQueue: [setUp(askingOperation(), 's3:host/bucket/other')] });
  await ready(harness);
  assert.strictEqual(harness.destination.hidden, false);
  assert.strictEqual(harness.existingGate.hidden, true);
});

asyncCase('saving another destination closes the question', async () => {
  const posted = [];
  const harness = createHarness({ statusQueue: [setUp(askingOperation())], respond(call) {
    if (call.request.method === 'POST') posted.push(call.url);
    if (call.url !== '/app/backup/destination') return undefined;
    return response({ ...setUp(askingOperation(), 's3:host/bucket/other'), destination_status: { reason_code: 'repo_missing', saved: true } });
  } });
  await ready(harness);
  assert.strictEqual(harness.existingGate.hidden, false);
  click(harness.existingCancel);
  assert.strictEqual(harness.existingGate.hidden, true);
  assert.deepStrictEqual(posted, []);
  typeDestination(harness, 's3:host/bucket/other');
  assert.strictEqual(harness.enableBackup.disabled, true);
  harness.destinationForm.dispatchEvent(event('submit', { cancelable: true }));
  await settle();
  assert.strictEqual(harness.existingGate.hidden, true);
  assert.strictEqual(harness.enableBackup.disabled, false);
});

asyncCase('turning on waits for what is typed to be saved', async () => {
  let answer;
  const harness = createHarness({ statusQueue: [setUp()], respond(call) {
    if (call.url === '/app/backup/destination') return new Promise((resolve) => { answer = resolve; });
    return undefined;
  } });
  await ready(harness);
  assert.strictEqual(harness.enableBackup.disabled, false, 'an empty form means the saved destination');
  assert.ok(!harness.inUse.hidden && allText(harness.inUse).includes(EARLIER));
  typeDestination(harness, 's3:host/bucket/new');
  assert.strictEqual(harness.enableBackup.disabled, true);
  harness.destinationForm.dispatchEvent(event('submit', { cancelable: true }));
  await settle();
  // Changed again while the first one is being checked.
  typeDestination(harness, 's3:host/bucket/newer');
  answer(response({ ...setUp(null, 's3:host/bucket/new'), destination_status: { reason_code: 'repo_missing', saved: true } }));
  await settle();
  assert.strictEqual(harness.enableBackup.disabled, true);
  assert.ok(allText(harness.inUse).includes('s3:host/bucket/new'));
  for (const name of ['repository', 'access_key_id', 'secret_access_key']) harness.destinationForm.elements[name].value = '';
  harness.destinationForm.dispatchEvent(event('input'));
  assert.strictEqual(harness.enableBackup.disabled, false);
});

asyncCase('an edit asks about a backup already there and sends what was asked about', async () => {
  const posted = [];
  const on = { ...setUp(), enabled: true };
  const harness = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return response(on);
    if (call.url !== '/app/backup/destination') return undefined;
    posted.push(JSON.parse(call.request.body));
    return posted.length === 1 ? response({ error: 'x', reason_code: 'existing_backup' }, 400)
      : response({ ...on, destination_status: { saved: true, change: 'repository', reason_code: 'existing_backup' } });
  } });
  await ready(harness);
  click(harness.destinationEdit);
  harness.destinationForm.elements.repository.value = 's3:host/bucket/new';
  harness.destinationForm.dispatchEvent(event('submit', { cancelable: true }));
  await settle();
  assert.strictEqual(harness.existingGate.hidden, true, 'nobody knows yet');
  click(harness.switchConfirm);
  await settle();
  assert.strictEqual(harness.switchGate.hidden, true);
  assert.strictEqual(harness.existingGate.hidden, false);
  harness.destinationForm.elements.repository.value = 's3:host/bucket/typed-since';
  click(harness.existingConfirm);
  await settle();
  assert.deepStrictEqual(posted[1], { ...posted[0], use_existing_backup: 's3:host/bucket/new' });
  assert.strictEqual(posted[1].confirm_new_repository, true);
  assert.strictEqual(posted[1].repository, 's3:host/bucket/new');
  assert.strictEqual(harness.management.hidden, false);
});

asyncCase('a question is not reported as a backup that failed', async () => {
  const harness = createHarness();
  await ready(harness);
  const { select, renderFacts } = harness.window.BackupStatus;
  const quiet = select(setUp());
  const asking = select(setUp(askingOperation()));
  assert.deepStrictEqual([asking.text, asking.tone], [quiet.text, quiet.tone]);
  const failed = select(setUp({ ...askingOperation(), reason_code: 'failed' }));
  assert.strictEqual(failed.tone, 'attention');
  const facts = (snapshot) => {
    const element = harness.root.ownerDocument.createElement('div');
    renderFacts(element, snapshot);
    return allText(element);
  };
  assert.strictEqual(facts(setUp(askingOperation())), facts(setUp()));
  assert.notStrictEqual(facts(setUp({ ...askingOperation(), reason_code: 'failed' })), facts(setUp()));
});

asyncCase('preparation reconciles a lost reply and an ephemeral page restart without another write', async () => {
  const endpoint = '/api/journal/maintenance/backup:offload';
  let retained = null;
  let writes = 0;
  let archiveHeld = false;
  const options = { respond(call) {
    if (call.url === '/app/backup/status') return response({ ...status(archiveHeld
      ? { kind: 'offload', phase: 'setting_up', reason_code: 'failed', report: { metadata_settled: false } } : null),
      enabled: true, recovery_key_confirmed: true });
    if (call.url === '/app/backup/offload/status') return response({ success: true, prepare_supported: true, offload: { enabled: true }, days: [] });
    if (call.url === endpoint + '/requests') return response({ request: retained });
    if (call.url === endpoint && call.request.method === 'POST') {
      writes += 1;
      retained = { request_id: JSON.parse(call.request.body).request_id, terminal: false, exit_code: null, state: 'accepted' };
      throw new Error('reply lost after receiving');
    }
    if (call.url === endpoint + '/requests/' + retained?.request_id) return response(retained);
    throw new Error('unexpected action ' + call.url);
  } };
  const first = createHarness(options);
  await ready(first);
  const prepare = first.root.querySelector('[data-action="offload-prepare"]');
  assert.strictEqual(prepare.disabled, false);
  click(prepare);
  click(prepare);
  await settle();
  assert.strictEqual(writes, 1);
  assert.strictEqual(prepare.disabled, true);
  first.detach();
  // No session/local storage is carried into this new WebView.
  const reopened = createHarness(options);
  await ready(reopened);
  const next = reopened.root.querySelector('[data-action="offload-prepare"]');
  assert.strictEqual(next.disabled, true);
  assert.strictEqual(writes, 1);
  retained = { ...retained, terminal: true, exit_code: 4, state: 'finished' };
  archiveHeld = true;
  click(reopened.root.querySelector('[data-action="offload-prepare-check"]'));
  await settle(48);
  assert.strictEqual(next.disabled, true, 'a terminal queue receipt cannot release an active archive owner');
  archiveHeld = false;
  click(reopened.root.querySelector('[data-action="offload-prepare-check"]'));
  await settle(48);
  assert.strictEqual(next.disabled, false);
  assert.strictEqual(writes, 1, 'checking and reopening never submit work or approve removal');
});

asyncCase('saving and enabling preserve exact configured offload byte limits', async () => {
  for (const [action, budget, floor] of [
    ['offload-enable', 1074, 1073741824],
    ['offload-save', 1326067785, 2147483749],
  ]) {
    const posted = [];
    const payload = { success: true, offload: { enabled: action === 'offload-save', budget_bytes: budget, floor_bytes: floor }, days: [] };
    const harness = createHarness({ respond(call) {
      if (call.url === '/app/backup/status') return response({ ...status(), enabled: true, recovery_key_confirmed: true });
      if (call.url === '/app/backup/offload/config') posted.push(JSON.parse(call.request.body));
      if (['/app/backup/offload/status', '/app/backup/offload/config', '/app/backup/offload/enable'].includes(call.url)) return response(payload);
      return undefined;
    } });
    await ready(harness);
    click(harness.root.querySelector('[data-action="' + action + '"]'));
    await settle(48);
    assert.deepStrictEqual(posted, [{ budget_bytes: budget, floor_bytes: floor }]);
    harness.detach();
  }
});

async function keyHarness(navigator = {}) {
  const harness = createHarness({ navigator, respond(call) {
    if (call.url === '/app/backup/keys/generate') return response({ recovery_key_display: 'test key words' });
  } });
  await ready(harness);
  click(harness.generateKey);
  await settle();
  return harness;
}

asyncCase('saving a key downloads its bytes without using the clipboard or confirming it', async () => {
  let copied = false;
  const h = await keyHarness({ clipboard: { writeText() { copied = true; } } });
  h.clearCalls();
  click(h.root.querySelector('[data-action="save-key"]'));
  await settle();
  assert.strictEqual(h.document.downloads.length, 1);
  const download = h.document.downloads[0];
  assert.strictEqual(download.name, 'journal-recovery-key.txt');
  assert.strictEqual(await (await fetch(download.url)).text(), 'test key words\n');
  assert.strictEqual(copied, false);
  assert.strictEqual(h.calls.length, 0, 'saving does not confirm recovery possession');
  await h.runTimer(1000);
  await assert.rejects(fetch(download.url));
  h.detach();
});

asyncCase('native key sharing handles cancel and failure without confirming the key', async () => {
  for (const outcome of ['success', 'cancel', 'failure']) {
    let received;
    const h = await keyHarness({ canShare: () => true, async share({ files }) {
      received = files[0];
      if (outcome === 'cancel') throw Object.assign(new Error('cancelled'), { name: 'AbortError' });
      if (outcome === 'failure') throw new Error('destination unavailable');
    } });
    h.clearCalls();
    click(h.root.querySelector('[data-action="save-key"]'));
    await settle();
    assert.strictEqual(await received.text(), 'test key words\n');
    assert.strictEqual(h.document.downloads.length, 0);
    assert.strictEqual(h.calls.length, 0);
    const error = h.root.querySelector('[data-recovery-error]');
    assert.strictEqual(error.hidden, outcome !== 'failure');
    if (outcome === 'failure') assert.ok(error.textContent.length > 0);
    h.detach();
  }
});

asyncCase('an unavailable clipboard leaves a visible recovery path', async () => {
  const h = await keyHarness();
  click(h.root.querySelector('[data-action="copy-key"]'));
  await settle();
  const error = h.root.querySelector('[data-recovery-error]');
  assert.strictEqual(error.hidden, false);
  assert.ok(error.textContent.length > 0);
  h.detach();
});

// The destination form at setup, its backend groups beside the backend field.
async function backendPickHarness() {
  const harness = createHarness({ statusQueue: [Object.assign(status(), { recovery_key_confirmed: true, destination: null })] });
  await settle();
  assert.ok(!harness.destination.hidden, 'the destination form is shown');
  const backend = harness.destinationForm.elements.backend;
  const groups = ['s3', 'b2'].map((name) => add(harness.destinationForm, 'div', { 'data-backend-fields': name }));
  await ready(harness);
  const listeners = () => [harness.document, backend].reduce(
    (total, target) => total + Object.values(target.listeners).reduce((sum, list) => sum + list.length, 0), 0);
  const pick = (value) => {
    backend.focus();
    backend.value = value;
    backend.dispatchEvent(event('change', { bubbles: true }));
  };
  // A phone's late blur: focus goes to the page, with nothing pressed.
  const lateBlur = () => {
    harness.document.activeElement = harness.document.body;
    backend.dispatchEvent(event('blur'));
    backend.dispatchEvent(event('focusout', { bubbles: true }));
  };
  return { harness, backend, groups, listeners, pick, lateBlur };
}

asyncCase("a phone's late blur after a backend pick lands back on that same backend field", async () => {
  const { harness, backend, groups, listeners, pick, lateBlur } = await backendPickHarness();
  const before = listeners();
  const timersBefore = harness.pendingTimers().length;
  pick('b2');
  assert.ok(groups[0].hidden && !groups[1].hidden, 'the pick shows the picked backend\'s fields');
  assert.ok(harness.document.activeElement === backend, 'the pick leaves focus on the field');
  harness.advance(865);
  lateBlur();
  assert.ok(harness.document.activeElement === harness.document.body, 'the blur leaves focus on the page');
  harness.advance(0);
  assert.ok(harness.document.activeElement === backend, 'focus is back on the field it left');
  assert.ok(harness.root.querySelector('[data-field="backend"]') === backend, 'the field was not drawn again');
  assert.strictEqual(listeners(), before);
  assert.strictEqual(harness.pendingTimers().length, timersBefore);
});

asyncCase('a backend pick with no late blur keeps focus, leaves no wait behind and asks the server for nothing', async () => {
  const { harness, backend, listeners, pick } = await backendPickHarness();
  const before = listeners();
  const timersBefore = harness.pendingTimers().length;
  pick('b2');
  await settle();
  harness.advance(2000);
  assert.ok(harness.document.activeElement === backend, 'focus stays on the field');
  assert.strictEqual(listeners(), before);
  assert.strictEqual(harness.pendingTimers().length, timersBefore);
  assert.strictEqual(harness.calls.length, 0);
});

asyncCase('a restored hosted journal can open a signed setup from management', async () => {
  for (const bound of [true, false]) {
    let consentRequests = 0;
    const snapshot = { ...status(null, { bound }), enabled: true, mode: 'operated', recovery_key_confirmed: true };
    const harness = createHarness({
      statusQueue: [snapshot],
      respond(call) {
        if (call.url === '/app/backup/enable-hosted') {
          consentRequests++;
          return response(snapshot);
        }
      },
    });
    await ready(harness);
    const button = harness.management.querySelector('[data-hosted-reconnect]');
    assert.strictEqual(harness.management.hidden, false);
    assert.strictEqual(button.hidden, false);
    assert.strictEqual(consentRequests, 0);
    click(button);
    await settle();
    assert.strictEqual(consentRequests, 1);
  }
  // Once bound and completing backups, the setup button stays hidden.
  const healthy = createHarness({
    statusQueue: [{
      ...status(null, { bound: true }),
      enabled: true,
      mode: 'operated',
      recovery_key_confirmed: true,
      last_backup: { status: 'ok', time: 1775000000 },
    }],
  });
  await ready(healthy);
  assert.strictEqual(healthy.management.querySelector('[data-hosted-reconnect]').hidden, true);
});

asyncCase('recovery key rotation asks before rotating and hosted key confirm returns to management', async () => {
  let rotateCalls = 0;
  let enableCalls = 0;
  const harness = createHarness({
    statusQueue: [{ ...status(), enabled: true, mode: 'operated', destination: { credentials_set: false } }],
    respond(call) {
      if (call.url === '/app/backup/recovery-key/rotate') {
        rotateCalls += 1;
        return response({ success: true, enabled: true, mode: 'operated', destination: { credentials_set: false }, operation: { kind: 'rotate', phase: 'done' }, recovery_key_confirmed: false });
      }
      if (call.url === '/app/backup/confirm') {
        return response({ success: true, enabled: true, mode: 'operated', destination: { credentials_set: false }, recovery_key_confirmed: true });
      }
      if (call.url === '/app/backup/enable') {
        enableCalls += 1;
        return response({ success: true });
      }
    },
  });
  await ready(harness);
  harness.rotateKey.disabled = false;
  click(harness.rotateKey);
  await settle();
  assert.strictEqual(rotateCalls, 0, 'first click opens confirmation instead of rotating immediately');
  assert.strictEqual(harness.rotateGate.hidden, false, 'rotate confirmation gate is visible');
  click(harness.rotateCancel);
  await settle();
  assert.strictEqual(harness.rotateGate.hidden, true, 'cancel closes the rotate confirmation gate');
  assert.strictEqual(rotateCalls, 0);
  click(harness.rotateKey);
  click(harness.rotateConfirm);
  await settle();
  assert.strictEqual(rotateCalls, 1, 'confirmed click triggers key rotation');

  // Confirming the rotated key on hosted backup returns to management instead of BYO destination.
  const confirmForm = harness.root.querySelector('[data-confirm-form]');
  if (confirmForm) {
    const input = harness.root.querySelector('[data-confirm-input]');
    if (input) input.value = 'test-key';
    confirmForm.dispatchEvent(event('submit', { bubbles: true, cancelable: true }));
    await settle();
    assert.strictEqual(harness.management.hidden, false, 'hosted post-rotate confirm returns to management');
    assert.strictEqual(harness.destination.hidden, true, 'hosted post-rotate confirm never drops into BYO destination');
    assert.strictEqual(enableCalls, 0, 'hosted post-rotate confirm does not call BYO /app/backup/enable');
  }
});

asyncCase('initial connecting-to-connected transition does not duplicate cold status fetches', async () => {
  const harness = createHarness({
    realtime: true,
    initialConnected: false,
    statusQueue: [
      { ...status(), enabled: false, mode: 'none', destination: { credentials_set: false }, recovery_key_confirmed: false },
      { ...status(), enabled: false, mode: 'none', destination: { credentials_set: false }, recovery_key_confirmed: false },
    ],
    respond(call) {
      if (call.url === '/app/backup/offload/status') {
        return response({ success: true, offload: {}, days: [] });
      }
    },
  });
  await settle(32);
  const initialStatus = harness.calls.filter((c) => c.url === '/app/backup/status').length;
  const initialOffload = harness.calls.filter((c) => c.url === '/app/backup/offload/status').length;
  assert.strictEqual(initialStatus, 1, 'cold load fetches backup status once');
  assert.strictEqual(initialOffload, 1, 'cold load fetches offload status once');

  harness.connection(true);
  await settle(32);
  assert.strictEqual(
    harness.calls.filter((c) => c.url === '/app/backup/status').length,
    1,
    'first connect does not repeat initial backup status fetch',
  );
  assert.strictEqual(
    harness.calls.filter((c) => c.url === '/app/backup/offload/status').length,
    1,
    'first connect does not repeat initial offload status fetch',
  );

  harness.connection(false);
  harness.connection(true);
  await settle(32);
  assert.strictEqual(
    harness.calls.filter((c) => c.url === '/app/backup/status').length,
    2,
    'reconnect after a disconnect refreshes backup status',
  );
});

asyncCase('first connect recovers when cold initial status load failed while disconnected', async () => {
  let statusAttempt = 0;
  const harness = createHarness({
    realtime: true,
    initialConnected: false,
    respond(call) {
      if (call.url === '/app/backup/status') {
        statusAttempt += 1;
        if (statusAttempt === 1) {
          return response({ error: 'offline' }, 500);
        }
        return response({ ...status(), enabled: false, mode: 'none', destination: { credentials_set: false }, recovery_key_confirmed: false });
      }
      if (call.url === '/app/backup/offload/status') {
        return response({ success: true, offload: {}, days: [] });
      }
    },
  });
  await settle(32);
  assert.strictEqual(statusAttempt, 1, 'initial cold load failed once');
  harness.connection(true);
  await settle(32);
  assert.strictEqual(statusAttempt, 2, 'first connect recovers failed cold load');
  assert.strictEqual(harness.root.querySelector('[data-backup-panel="intro"]').hidden, false, 'recovered status reveals backup view');
});

// What becomes of a change whose reply is lost.

const on = (more = {}) => ({ ...status(), enabled: true, recovery_key_set: true, recovery_key_confirmed: true, paused_at: null,
  destination: { repository: 's3:host/bucket/old', backend: 's3', credentials_set: true },
  last_backup: { status: 'ok', time: 1770000000, snapshot_id: 'copy-a' }, retention: { daily: 7 },
  offload: { enabled: true, budget_bytes: 50e9, floor_bytes: 10e9 }, ...more });
const running = (kind, phase) => ({ kind, phase, reason_code: null, recording_failure: null, portal_url: null });
const messageOf = (harness, id) => harness.window.JournalI18n.render(id);
const UNCONFIRMED = 'journal.window.shared.write.unconfirmed';
const NOT_SENT = 'journal.window.shared.write.not.sent';

// A journal with a status, which `make` changes. It can lose a reply after it
// has made the change (`made-…`) or before (`lost`), and be out of reach.
function backupJournal(saved, make = () => {}) {
  const journal = { saved, mode: 'ok', refusal: null, away: false, posts: [], reads: 0 };
  const lost = () => Promise.reject(new TypeError('Failed to fetch'));
  journal.media = () => ({ success: true, offload: journal.saved.offload, days: [], enable_supported: true });
  journal.respond = ({ url, request }) => {
    if (request.method !== 'POST') {
      if (url === '/app/backup/status') journal.reads += 1;
      if (journal.away) return lost();
      if (url === '/app/backup/status' && journal.slow) return new Promise((resolve) => { journal.answerRead = () => resolve(response(journal.saved)); });
      if (url === '/app/backup/status') return response(journal.saved);
      if (url === '/app/backup/offload/status') return response(journal.media());
      return response({});
    }
    const body = request.body ? JSON.parse(request.body) : null;
    journal.posts.push(body ? [url, body] : [url]);
    if (url.endsWith('/reveal')) return response({ success: true, recovery_key_display: 'aaaa bbbb' });
    if (journal.refusal) return response(journal.refusal[1], journal.refusal[0]);
    if (journal.mode === 'lost') return lost();
    const reply = make(url, body, journal) || journal.saved;
    if (journal.mode === 'made-500') return response({ error: 'x', reason_code: 'internal_error' }, 500);
    if (journal.mode === 'made-cut') return { ...response(reply), text: () => Promise.reject(new TypeError('terminated')), json: () => Promise.reject(new TypeError('terminated')) };
    if (journal.mode === 'made-lost') return lost();
    if (journal.mode === 'held') return new Promise((resolve) => { journal.answer = () => resolve(response(reply)); });
    return response(reply);
  };
  journal.sent = (path) => journal.posts.filter(([url]) => url === `/app/backup/${path}`).length;
  return journal;
}

async function openBackup(journal, options = {}) {
  const harness = createHarness({ realtime: true, respond: journal.respond, ...options });
  await ready(harness);
  harness.offloadForm = harness.root.querySelector('[data-offload-enable-form]');
  harness.note = () => harness.root.querySelector('[data-action-error]')?.textContent || '';
  harness.button = (action) => harness.root.querySelector(`[data-action="${action}"]`);
  harness.panelShown = () => harness.root.querySelectorAll('[data-backup-panel]').find((item) => !item.hidden)?.getAttribute('data-backup-panel');
  harness.keyShown = () => harness.panelShown() === 'display' && harness.root.querySelectorAll('[data-recovery-block]').length === 2;
  harness.press = async (action) => { click(harness.button(action)); await settle(); };
  return harness;
}

const rotates = (url, body, journal) => {
  if (url.endsWith('/rotate')) journal.saved = on({ operation: running('rotate', 'rotating') });
};
const rotated = () => on({ operation: running('rotate', 'done'), recovery_key_confirmed: false });

for (const mode of ['ok', 'made-500', 'made-cut', 'made-lost']) {
  asyncCase(`a key change is sent once and its new key opens when it ends: ${mode}`, async () => {
    const journal = backupJournal(on(), rotates);
    const harness = await openBackup(journal);
    journal.mode = mode;
    await harness.press('rotate-key-confirm');
    assert.strictEqual(harness.root.getAttribute('data-state'), 'rotating');
    assert.strictEqual(harness.note(), '');
    journal.saved = rotated();
    await harness.runTimer(800);
    await settle();
    assert.ok(harness.keyShown());
    assert.strictEqual(journal.sent('recovery-key/rotate'), 1);
  });
}

asyncCase('an earlier key change is no proof of this one, which is not sent again unasked', async () => {
  const journal = backupJournal(rotated(), rotates);
  const harness = await openBackup(journal);
  journal.mode = 'lost';
  await harness.press('rotate-key-confirm');
  assert.strictEqual(harness.note(), messageOf(harness, UNCONFIRMED));
  assert.ok(!harness.keyShown() && !harness.rotateConfirm.disabled);
  await harness.press('rotate-key-confirm');
  assert.strictEqual(journal.sent('recovery-key/rotate'), 1);
  assert.strictEqual(harness.window.SolQuestion.asked, 1);
  harness.window.SolQuestion.yes = true;
  journal.mode = 'ok';
  await harness.press('rotate-key-confirm');
  assert.strictEqual(journal.sent('recovery-key/rotate'), 2);
});

asyncCase('an earlier key change that this page had not seen is no proof either', async () => {
  const journal = backupJournal(on(), rotates);
  const harness = await openBackup(journal);
  journal.saved = rotated();
  journal.mode = 'lost';
  await harness.press('rotate-key-confirm');
  assert.strictEqual(harness.note(), messageOf(harness, UNCONFIRMED));
  assert.ok(!harness.keyShown());
});

asyncCase('a key change that ended before its lost reply was looked for still opens the key', async () => {
  const journal = backupJournal(rotated(), (url, body, it) => { it.saved = rotated(); });
  journal.saved = { ...rotated(), recovery_key_confirmed: true };
  const harness = await openBackup(journal);
  journal.mode = 'made-lost';
  await harness.press('rotate-key-confirm');
  assert.ok(harness.keyShown());
  assert.strictEqual(journal.sent('recovery-key/rotate'), 1);
});

asyncCase('a key change is not sent while the journal cannot be asked, and says so', async () => {
  const journal = backupJournal(on(), rotates);
  const harness = await openBackup(journal);
  journal.away = true;
  await harness.press('rotate-key-confirm');
  assert.strictEqual(harness.note(), messageOf(harness, NOT_SENT));
  assert.deepStrictEqual(journal.posts, []);
});

asyncCase('a refused key change gives the reason where it was asked for, and a double press sends one', async () => {
  const journal = backupJournal(on(), rotates);
  const harness = await openBackup(journal);
  journal.refusal = [400, { error: 'x', reason_code: 'backup_busy' }];
  await harness.press('rotate-key-confirm');
  assert.ok(harness.banner.hidden);
  assert.strictEqual(harness.note(), messageOf(harness, 'journal.window.backup.copy.operation.reason.labels.backup.busy'));
  journal.refusal = null;
  journal.mode = 'held';
  const { reads } = journal;
  click(harness.rotateConfirm);
  click(harness.rotateConfirm);
  await settle();
  assert.strictEqual(harness.rotateConfirm.getAttribute('aria-busy'), 'true');
  click(harness.rotateConfirm);
  await settle();
  assert.strictEqual(journal.reads - reads, 1, 'a press while one is out does nothing at all');
  journal.answer();
  await settle();
  assert.strictEqual(journal.sent('recovery-key/rotate'), 2, 'the refused one, and one more');
  assert.ok(!harness.rotateConfirm.hasAttribute('aria-busy'));
  assert.strictEqual(harness.note(), '');
});

for (const [name, seen] of [
  ['another page asked for it', async (harness) => { await harness.runTimer(800); }],
  ['the page is hidden', async (harness, journal) => {
    journal.saved = on();
    await harness.press('rotate-key-confirm');
    journal.saved = rotated();
    journal.slow = true;
    harness.runTimer(800);
    await settle();
    harness.hide(true);
    journal.answerRead();
  }],
  ['the owner is elsewhere on the page', async (harness, journal) => {
    journal.saved = on();
    await harness.press('rotate-key-confirm');
    click(harness.destinationEdit);
    journal.saved = rotated();
    await harness.runTimer(800);
  }],
]) {
  asyncCase(`a new key does not open by itself when ${name}`, async () => {
    const journal = backupJournal(on({ operation: running('rotate', 'rotating') }), rotates);
    const harness = await openBackup(journal);
    if (name === 'another page asked for it') journal.saved = rotated();
    await seen(harness, journal);
    await settle();
    assert.ok(!harness.keyShown());
    assert.strictEqual(journal.sent('recovery-key/reveal'), 0);
  });
}

asyncCase('missed polls neither end what runs nor blank what is drawn, and rest while the page does', async () => {
  const journal = backupJournal(on({ operation: running('teardown', 'tearing_down') }));
  const harness = await openBackup(journal);
  const drawn = harness.lastBackup.textContent;
  const media = harness.root.querySelector('[data-offload-section]');
  journal.away = true;
  await harness.runTimer(800);
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' });
  await settle();
  assert.strictEqual(harness.root.getAttribute('data-state'), 'tearing_down');
  assert.strictEqual(harness.lastBackup.textContent, drawn);
  assert.strictEqual(media.getAttribute('data-offload-state'), 'ready');
  harness.hide(true);
  await settle();
  assert.ok(!harness.pendingTimers().includes(800));
  const before = journal.reads;
  journal.away = false;
  journal.saved = { ...on({ operation: running('teardown', 'done') }), enabled: false, recovery_key_confirmed: false, recovery_key_set: false };
  harness.hide(false);
  await settle(32);
  assert.strictEqual(journal.reads - before, 1);
  assert.strictEqual(harness.panelShown(), 'intro');
  assert.ok(!harness.pendingTimers().includes(800));
});

asyncCase('a hidden page reads nothing, and once back reads what it missed', async () => {
  const journal = backupJournal(on());
  const harness = await openBackup(journal);
  harness.hide(true);
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' });
  await settle(32);
  assert.strictEqual(harness.calls.length, 0);
  harness.hide(false);
  await settle(32);
  assert.deepStrictEqual(harness.calls.map(({ url }) => url).sort(), ['/app/backup/offload/status', '/app/backup/status']);
});

asyncCase('the end of an operation is handled whichever read finds it', async () => {
  const journal = backupJournal(on({ operation: running('teardown', 'tearing_down') }));
  const harness = await openBackup(journal);
  journal.saved = { ...on({ operation: running('teardown', 'done') }), enabled: false, recovery_key_confirmed: false, recovery_key_set: false };
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
  await settle(32);
  assert.strictEqual(harness.panelShown(), 'intro');
});

asyncCase('the erase notice is read when an operation ends, not at each poll', async () => {
  const journal = backupJournal(on({ operation: running('rotate', 'rotating') }));
  const harness = await openBackup(journal);
  const first = harness.eraseReads.length;
  for (let i = 0; i < 3; i += 1) await harness.runTimer(800);
  assert.strictEqual(harness.eraseReads.length, first);
  journal.saved = on({ operation: running('rotate', 'done') });
  await harness.runTimer(800);
  await settle();
  assert.strictEqual(harness.eraseReads.length, first + 1);
});

asyncCase('back up now with no answer claims nothing, and goes again only with a yes', async () => {
  const journal = backupJournal(on());
  const harness = await openBackup(journal);
  for (const mode of ['made-500', 'made-lost', 'lost']) {
    const fresh = backupJournal(on());
    const other = await openBackup(fresh);
    fresh.mode = mode;
    await other.press('backup-now');
    assert.strictEqual(other.note(), messageOf(other, UNCONFIRMED), mode);
    assert.strictEqual(fresh.sent('backup-now'), 1);
    await other.press('backup-now');
    assert.strictEqual(fresh.sent('backup-now'), 1);
    assert.strictEqual(other.window.SolQuestion.asked, 1);
  }
  journal.refusal = [409, { error: 'paused, in the journal\'s words', reason_code: 'backup_paused' }];
  await harness.press('backup-now');
  assert.ok(harness.note() && harness.note() !== messageOf(harness, UNCONFIRMED));
  journal.refusal = null;
  await harness.press('backup-now');
  assert.strictEqual(harness.note(), '');
  assert.strictEqual(harness.window.SolQuestion.asked, 0, 'a refusal leaves nothing open');
});

asyncCase('a run asked for whose answer comes late is no longer called unconfirmed', async () => {
  const journal = backupJournal(on());
  const harness = await openBackup(journal);
  journal.mode = 'held';
  await harness.press('backup-now');
  harness.advance(61000);
  await settle();
  assert.strictEqual(harness.note(), messageOf(harness, UNCONFIRMED));
  journal.answer();
  await settle();
  assert.strictEqual(harness.note(), '');
});

const pauses = (url, body, journal) => { journal.saved = on({ paused_at: url.endsWith('/pause') ? 1770000900 : null }); };

asyncCase('a pause is shown however its reply went, or said to be unconfirmed, and goes again freely', async () => {
  for (const mode of ['ok', 'made-500', 'made-cut', 'made-lost']) {
    const journal = backupJournal(on(), pauses);
    const harness = await openBackup(journal);
    journal.mode = mode;
    await harness.press('pause');
    assert.ok(!harness.pausedSection.hidden, mode);
    assert.strictEqual(harness.note(), '');
    assert.strictEqual(journal.sent('pause'), 1);
  }
  const journal = backupJournal(on(), pauses);
  const harness = await openBackup(journal);
  journal.mode = 'lost';
  await harness.press('pause');
  assert.strictEqual(harness.note(), messageOf(harness, UNCONFIRMED));
  assert.ok(!harness.pauseSection.hidden && !harness.pause.disabled);
  journal.mode = 'ok';
  await harness.press('pause');
  assert.ok(!harness.pausedSection.hidden);
  assert.strictEqual(harness.window.SolQuestion.asked, 0);
});

asyncCase('a change refused because access ended is not called unconfirmed', async () => {
  const journal = backupJournal(on());
  const harness = await openBackup(journal);
  journal.refusal = [403, { error: 'this device was removed', reason_code: 'pl_revoked' }];
  await harness.press('pause');
  assert.strictEqual(harness.note(), 'this device was removed');
  assert.ok(harness.calls.some(({ url }) => url === '/api/shell'), 'the shell looks at the access itself');
});

const movesTo = (url, body, journal) => {
  journal.saved = { ...journal.saved, destination: { repository: body.repository, backend: body.backend, credentials_set: true } };
  return { ...journal.saved, destination_status: { saved: true, reason_code: 'repo_exists', change: 'repository' } };
};
const submit = async (form) => { form.dispatchEvent(event('submit', { cancelable: true })); await settle(); };

asyncCase('a first destination whose reply was lost is in use, or its fields stay as typed', async () => {
  const off = () => ({ ...on(), enabled: false, destination: { repository: null, backend: null, credentials_set: false } });
  for (const mode of ['made-500', 'made-lost']) {
    const journal = backupJournal(off(), movesTo);
    const harness = await openBackup(journal);
    typeDestination(harness, 's3:host/bucket/new');
    journal.mode = mode;
    await submit(harness.destinationForm);
    assert.strictEqual(harness.destinationStatus.textContent, '', mode);
    assert.strictEqual(harness.root.querySelector('[data-destination-in-use-repository]').textContent, 's3:host/bucket/new');
    assert.ok(!harness.enableBackup.disabled);
    assert.strictEqual(journal.sent('destination'), 1);
  }
  const journal = backupJournal(off(), movesTo);
  const harness = await openBackup(journal);
  typeDestination(harness, 's3:host/bucket/new');
  journal.mode = 'lost';
  await submit(harness.destinationForm);
  assert.strictEqual(harness.destinationStatus.textContent, messageOf(harness, UNCONFIRMED));
  assert.strictEqual(harness.destinationForm.elements.repository.value, 's3:host/bucket/new');
  assert.strictEqual(harness.destinationForm.elements.secret_access_key.value, 'made-up-secret');
  assert.ok(!harness.saveDestination.disabled);
});

asyncCase('new credentials for the same storage cannot be seen in the journal, so a lost reply claims nothing', async () => {
  const journal = backupJournal(on(), movesTo);
  const harness = await openBackup(journal);
  click(harness.destinationEdit);
  typeDestination(harness, 's3:host/bucket/old');
  journal.mode = 'made-lost';
  await submit(harness.destinationForm);
  assert.strictEqual(harness.destinationStatus.textContent, messageOf(harness, UNCONFIRMED));
  assert.strictEqual(harness.destinationForm.elements.secret_access_key.value, 'made-up-secret');
  assert.strictEqual(harness.panelShown(), 'destination');
});

asyncCase('a moved destination is saved when the journal has it; its own 502 is a refusal and a gateway\'s is not', async () => {
  const edit = async (prepare) => {
    const journal = backupJournal(on(), movesTo);
    const harness = await openBackup(journal);
    click(harness.destinationEdit);
    typeDestination(harness, 's3:host/bucket/new');
    await submit(harness.destinationForm);
    prepare(journal);
    click(harness.switchConfirm);
    await settle();
    assert.strictEqual(journal.sent('destination'), 1);
    return harness;
  };
  const moved = await edit((journal) => { journal.mode = 'made-lost'; });
  assert.strictEqual(moved.panelShown(), 'management');
  assert.strictEqual(moved.root.querySelector('[data-byo-location-repository]').textContent, 's3:host/bucket/new');
  const refused = await edit((journal) => { journal.refusal = [502, { error: 'x', reason_code: 'locked' }]; });
  assert.ok(refused.destinationStatus.textContent && refused.destinationStatus.textContent !== messageOf(refused, UNCONFIRMED));
  const gateway = await edit((journal) => { journal.refusal = [502, null]; });
  assert.strictEqual(gateway.destinationStatus.textContent, messageOf(gateway, UNCONFIRMED));
  assert.strictEqual(gateway.destinationForm.elements.repository.value, 's3:host/bucket/new');
});

asyncCase('media settings the journal saved are saved, though it answered that it did not finish', async () => {
  const journal = backupJournal(on({ offload: { enabled: false, budget_bytes: 50e9, floor_bytes: 10e9 } }), (url, body, it) => {
    if (url.endsWith('/enable')) it.saved = on();
  });
  const harness = await openBackup(journal);
  const says = () => harness.root.querySelector('[data-offload-config-status]')?.textContent;
  add(harness.offloadForm, 'p', { 'data-offload-config-status': '' });
  journal.mode = 'made-500';
  await harness.press('offload-enable');
  await settle();
  assert.strictEqual(says(), messageOf(harness, 'journal.window.backup.copy.offload.messages.saved'));
  assert.ok(harness.button('offload-enable').hidden);
  assert.strictEqual(journal.sent('offload/enable'), 1);
});

asyncCase('typed limits and numbers outlive every redraw until they are saved', async () => {
  const journal = backupJournal(on({ operation: running('offload_restore', 'restoring') }), (url, body, it) => {
    if (url.endsWith('/config')) it.saved = { ...it.saved, offload: { ...it.saved.offload, ...body } };
    if (url.endsWith('/config')) return it.media();
    if (url.endsWith('/retention')) it.saved = { ...it.saved, retention: { daily: Number(body.daily) } };
  });
  const harness = createHarness({ realtime: true, respond: journal.respond });
  const daily = add(harness.retention, 'input', { 'data-retention-field': 'daily' });
  await ready(harness);
  const budget = harness.root.querySelector('[data-offload-budget-input]');
  assert.strictEqual(`${budget.value} ${daily.value}`, '50 7');
  budget.value = '64.0';
  daily.value = '14';
  await harness.runTimer(800);
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' });
  await settle(32);
  assert.strictEqual(`${budget.value} ${daily.value}`, '64.0 14');
  journal.mode = 'lost';
  await submit(harness.retention);
  assert.strictEqual(daily.value, '14');
  journal.mode = 'ok';
  click(harness.saveOffload);
  await submit(harness.retention);
  await settle();
  assert.strictEqual(`${budget.value} ${daily.value}`, '64 14');
  journal.saved = { ...journal.saved, retention: { daily: 30 } };
  await harness.runTimer(800);
  assert.strictEqual(daily.value, '30', 'nothing typed, so the saved value');
});

asyncCase('the rows of days that did not change stay where they are', async () => {
  const journal = backupJournal(on({ operation: running('rotate', 'rotating') }));
  const media = journal.media;
  let bytes = 5e9;
  journal.media = () => ({ ...media(), days: [{ day: '20260101', backup_only_bytes: bytes, backup_only_segments: 2 }] });
  const harness = await openBackup(journal);
  const row = harness.button('offload-restore-day');
  await harness.runTimer(800);
  assert.ok(harness.button('offload-restore-day') === row);
  bytes = 0;
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' });
  await settle(32);
  assert.ok(harness.button('offload-restore-day') !== row);
});

asyncCase('a key that comes after the owner moved on stays closed', async () => {
  const journal = backupJournal(on());
  let show;
  const harness = await openBackup(journal, { respond(call) {
    if (call.url.endsWith('/reveal')) return new Promise((resolve) => { show = () => resolve(response({ recovery_key_display: 'aaaa bbbb' })); });
    return journal.respond(call);
  } });
  await harness.press('view-key');
  click(harness.destinationEdit);
  show();
  await settle();
  assert.strictEqual(harness.panelShown(), 'destination');
  assert.strictEqual(harness.root.querySelectorAll('[data-recovery-block]').length, 0);
});

asyncCase('a first key whose reply was lost opens all the same', async () => {
  const none = { ...on(), enabled: false, recovery_key_set: false, recovery_key_confirmed: false };
  const journal = backupJournal(none, (url, body, it) => { it.saved = { ...none, recovery_key_set: true }; });
  const harness = await openBackup(journal);
  journal.mode = 'made-lost';
  await harness.press('understand');
  assert.ok(harness.keyShown());
  assert.strictEqual(journal.sent('keys/generate'), 1);
});

asyncCase('a confirmed key goes on after a lost reply, unless it was confirmed already', async () => {
  const waiting = { ...on(), mode: 'operated', recovery_key_confirmed: false };
  const journal = backupJournal(waiting, (url, body, it) => { it.saved = { ...it.saved, recovery_key_confirmed: true }; });
  const harness = await openBackup(journal);
  const says = () => harness.root.querySelector('[data-confirm-error]').textContent;
  await harness.press('view-key');
  add(harness.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await harness.press('continue-confirm');
  journal.mode = 'made-lost';
  await submit(harness.confirmForm);
  assert.strictEqual(harness.panelShown(), 'management');
  assert.strictEqual(says(), '');
  await harness.press('view-key');
  await harness.press('continue-confirm');
  harness.root.querySelector('[data-confirm-input]').value = 'another';
  journal.mode = 'lost';
  await submit(harness.confirmForm);
  assert.strictEqual(harness.panelShown(), 'confirm');
  assert.strictEqual(says(), messageOf(harness, UNCONFIRMED));
});

asyncCase('turning off and deleting is followed after a lost reply', async () => {
  const journal = backupJournal(on(), (url, body, it) => { it.saved = on({ operation: running('teardown', 'tearing_down') }); });
  const harness = await openBackup(journal);
  await harness.press('teardown-open');
  harness.teardownInput.value = 'delete';
  harness.teardownInput.dispatchEvent(event('input'));
  journal.mode = 'made-lost';
  await harness.press('teardown-confirm');
  assert.strictEqual(harness.teardownStatus.textContent, '');
  assert.strictEqual(harness.root.getAttribute('data-state'), 'tearing_down');
  assert.strictEqual(journal.sent('teardown'), 1);
  assert.ok(harness.pendingTimers().includes(800));
});

async function runAsyncCases() {
  for (const runCase of asyncCases) await runCase();
  console.log('DOM CASES: ' + cases + ' passed');
}

runAsyncCases().catch((error) => {
  console.error(error.stack || error);
  process.exitCode = 1;
});
