// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { loadWindowCatalog, journalContext, portalEnglishNoticeLocales } = require('../../solstone-core-convey-shell/tests/journal_catalog_dom.js');
const { served, standings } = require('./served_status.js');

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

  get nextElementSibling() {
    const siblings = this.parentElement?.children || [];
    return siblings[siblings.indexOf(this) + 1] || null;
  }

  insertAdjacentElement(position, element) {
    const parent = this.parentElement;
    if (!parent) throw new Error('insertAdjacentElement needs a parent');
    element.remove();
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
    text() { return Promise.resolve(JSON.stringify(served(body))); },
    json() { return Promise.resolve(served(body)); },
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
  add(root, 'p', { 'data-backup-linked-folders': '', hidden: '' });
  add(root, 'p', { 'data-backup-schedule-note': '', hidden: '' });
  const banner = add(root, 'div', { 'data-operation-banner': '', hidden: '' });
  add(banner, 'span', { class: 'backup-spinner' });
  add(banner, 'span', { 'data-operation-phase': '' });
  add(banner, 'span', { 'data-operation-error': '' });
  add(banner, 'button', { 'data-action': 'open-portal', hidden: '' });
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
  const success = add(managementGrid, 'section', { 'data-backup-success': '' });
  add(success, 'p', { 'data-last-successful-backup': '' });
  add(success, 'p', { 'data-last-successful-backup-reason': '', hidden: '' });
  add(success, 'p', { 'data-last-successful-backup-setup': '', hidden: '' });
  const history = add(success, 'details', { 'data-backup-history-details': '', hidden: '' });
  add(history, 'summary', { 'data-copy': 'management.status_labels.backup_history_details' });
  add(history, 'p', { 'data-backup-history-note': '', hidden: '', 'data-copy': 'management.status_labels.backup_history_note' });
  const backupNow = add(management, 'button', { 'data-action': 'backup-now' });
  const viewKey = add(management, 'button', { 'data-action': 'view-key' });
  add(management, 'p', { 'data-key-waiting': '', hidden: '' });
  const change = add(management, 'details', { class: 'backup-rotate-key' });
  add(change, 'p', { 'data-copy': 'management.rotate_key_caption' });
  const rotateKey = add(change, 'button', { 'data-action': 'rotate-key', disabled: '' });
  rotateKey.disabled = true;
  const leak = add(change, 'details', { 'data-rotate-leak': '' });
  add(leak, 'summary', { 'data-copy': 'management.rotate_confirm_leak_title' });
  add(leak, 'p', { 'data-copy': 'management.rotate_confirm_leak' });
  add(leak, 'p', { 'data-copy': 'management.rotate_failed_changing', 'data-rotate-unfinished': '', hidden: '' });
  add(leak, 'p', { 'data-copy': 'management.rotate_confirm_leak_wait', 'data-rotate-wait': '', hidden: '' });
  add(leak, 'p', { 'data-copy': 'management.rotate_confirm_leak_own', 'data-rotate-own': '' });
  add(leak, 'p', { 'data-copy': 'management.rotate_confirm_leak_hosted', 'data-rotate-hosted': '', hidden: '' });
  add(leak, 'p', { 'data-rotate-copies': '', hidden: '' });
  const rotateGate = add(change, 'div', { 'data-rotate-gate': '', hidden: '' });
  add(rotateGate, 'div', { 'data-rotate-left': '', hidden: '' });
  add(rotateGate, 'p', { 'data-copy': 'management.rotate_confirm_body' });
  add(rotateGate, 'div', { 'data-rotate-archive': '', role: 'status', hidden: '' });
  const rotateConfirm = add(rotateGate, 'button', { 'data-action': 'rotate-key-confirm' });
  const rotateCancel = add(rotateGate, 'button', { 'data-action': 'rotate-key-cancel' });
  add(management, 'p', { 'data-last-prune': '' });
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
  add(offloadProof, 'div', { 'data-offload-last-run-why': '', hidden: true });
  const lastVerify = add(offloadProof, 'p', { 'data-offload-last-verify': '' });
  add(offloadProof, 'p', { 'data-offload-last-restore': '' });
  add(offloadProof, 'div', { 'data-offload-last-restore-why': '', hidden: '' });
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
  const teardownQuestion = add(teardownGate, 'div', { 'data-teardown-question': '', hidden: '' });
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
  const archiveKey = add(panels, 'section', { 'data-archive-key': '', hidden: '' });
  add(archiveKey, 'h2', { 'data-archive-key-title': '' });
  add(archiveKey, 'p', { 'data-archive-key-why': '' });
  add(archiveKey, 'div', { 'data-archive-key-older': '' });
  add(archiveKey, 'a', { 'data-archive-key-go': '', href: '/app/archive/' });
  add(archiveKey, 'button', { 'data-action': 'view-key' });

  return { confirmForm, inUse, existingGate, existingRepository, existingConfirm, existingCancel, pausedSection, resume, byoLocation, destinationEdit, pauseSection, pause, destinationCancel, switchGate, switchDays, switchConfirm, root, destination, destinationForm, destinationStatus, enableBackup, saveDestination, generateKey, backupNow, viewKey, rotateKey, rotateGate, rotateConfirm, rotateCancel, retention, saveRetention, offloadProof, lastOffload, lastVerify, runHistory, runSuccessTime, verifyHistory, verifySuccessTime, stallReason, saveOffload, destinationByo, destinationHosted, banner, cleanupBanner, cleanup, management, managementGrid, lastBackup, teardownOpen, teardownGate, teardownStakes, teardownConfirmField, teardownPrompt, teardownInput, teardownStatus, teardownRestoreFirst, teardownConfirm, teardownCancel };
}

// A message by its id and the choices that change its meaning, never its words.
function messageName(id, args = []) {
  const chosen = args.filter(([name]) => ['outcome', 'state'].includes(name)).map(([, value]) => value);
  return [id.replace('journal.window.backup.', ''), ...chosen].join(':');
}

// What this page says of each status another crate's test recorded.
async function pageAnswers(recordings) {
  const answers = [];
  for (const { status: recorded, offload } of recordings) {
    const harness = createHarness({ ids: true, respond({ url }) {
      const body = { '/app/backup/status': recorded, '/app/backup/offload/status': offload }[url];
      return body && response(body);
    } });
    await settle(32);
    const summary = harness.root.querySelector('[data-backup-summary]');
    const text = (selector) => harness.document.querySelector(selector).textContent;
    const facts = harness.document.createElement('div');
    harness.window.BackupStatus.renderFacts(facts, recorded);
    answers.push({
      summary: summary.textContent,
      tone: summary.dataset.tone,
      last_backup: harness.document.querySelector('[data-backup-attempt]').hidden ? ''
        : [text('[data-last-backup]'), text('[data-last-backup-reason]')].filter(Boolean).join(' '),
      step: harness.root.querySelector('[data-backup-way-out] p')?.textContent.split('status.step.')[1] ?? '',
      last_check: text('[data-last-verification]'),
      health_last_check: facts.children[0].children.find(({ children: [name] }) => name.textContent.endsWith('fact.last.check')).children[1].textContent,
      // The result and its reason. The date between them depends on the clock.
      offload_last_check: harness.offloadProof.hidden ? ''
        : harness.lastVerify.textContent.split(' \u00b7 ').filter((_, index) => index !== 1).join(' '),
      reconnect: !harness.management.querySelector('[data-hosted-reconnect]').hidden,
      guide: Boolean(harness.root.querySelector('[data-backup-way-out] .backup-way-out-article')),
    });
  }
  return answers;
}

function createHarness(options = {}) {
  const document = new Document();
  if (options.lang) document.documentElement.lang = options.lang;
  const elements = fixture(document);
  const summary = document.createElement('p');
  summary.setAttribute('data-backup-summary', '');
  elements.root.appendChild(summary);
  add(elements.root, 'div', { 'data-backup-way-out': '', hidden: '' });
  add(elements.root, 'div', { 'data-backup-restored': '', hidden: '' });
  const calls = [];
  const timers = [];
  let nextTimer = 1;
  let now = 0;
  const statusQueue = (options.statusQueue || []).slice();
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
    hash: options.hash || '',
    assigned: null,
    get href() { return this.origin + this.pathname; },
    set href(val) { this.assigned = val; },
    assign(val) { this.assigned = val; },
  };
  const navigator = { userAgent: options.userAgent || 'Mozilla/5.0 (X11; Linux x86_64)', ...options.navigator };
  const windowListeners = new Set();
  const fire = (name, listeners = windowListeners) => { for (const entry of [...listeners]) if (entry[0] === name) entry[1]({ type: name }); };
  const window = {
    crypto: require('crypto').webcrypto,
    document,
    console,
    fetch,
    URL,
    location,
    navigator,
    localStorage: options.localStorage,
    top: null,
    open() {
      return {
        closed: false,
        opener: {},
        location: { replaced: null, replace(value) { this.replaced = value; } },
        close() { this.closed = true; },
      };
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
    addEventListener(name, listener) { windowListeners.add([name, listener]); },
    removeEventListener(name, listener) {
      for (const entry of [...windowListeners]) if (entry[0] === name && entry[1] === listener) windowListeners.delete(entry);
    },
    sessionStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    URLSearchParams, AbortController, DOMException, Headers, Response,
    SolQuestion: { asked: 0, yes: null, async ask() { this.asked += 1; return this.yes; } },
    logError() {},
    solShellReady: Promise.resolve(options.shell || null),
  };
  const eventListeners = new Set();
  const connectionListeners = new Set();
  const link = { lost: false, listeners: new Set() };
  window.appEvents = {
    linkLost: () => link.lost,
    onLink(listener) { link.listeners.add(listener); return () => link.listeners.delete(listener); },
    verify: async () => !link.lost,
    listen: () => () => {},
    latestStatus: () => link.status ?? null,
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
  if (options.ids) window.JournalI18n = { ...window.JournalI18n, render: messageName };
  const shellAssets = path.resolve(crateDir, '..', 'solstone-core-convey-shell', 'assets', 'static');
  const hostJs = fs.readFileSync(path.join(shellAssets, 'journal-web-host.js'), 'utf8');
  const navJs = fs.readFileSync(path.join(shellAssets, 'external-navigation.js'), 'utf8');
  vm.runInContext(hostJs, context, { filename: 'journal-web-host.js' });
  if (options.capability) {
    window[window.solstoneJournalWebHost.javascriptCapability] = 1;
  }
  vm.runInContext(navJs, context, { filename: 'external-navigation.js' });
  for (const name of ['api.js', 'store.js', 'continuity.js', 'views.js', 'writes.js']) {
    const source = fs.readFileSync(path.join(shellAssets, name), 'utf8');
    vm.runInContext(`((setTimeout, clearTimeout) => {${source}\n})(soon, unsoon);`, context, { filename: name });
  }
  // As in app.js.
  const notices = [];
  const noticed = [];
  window.AppServices = {
    notifications: { show(notice) { notices.push(notice.title); noticed.push(notice); return notices.length; } },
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
  if (options.shell) for (const name of ['journal_clock.js', 'date_format.js']) vm.runInContext(fs.readFileSync(path.join(shellAssets, name), 'utf8'), context, { filename: name });
  const shellListeners = [...windowListeners];
  const source = fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8');
  vm.runInContext(fs.readFileSync(path.join(crateDir, 'assets', 'backup-status.js'), 'utf8'), context, { filename: 'backup-status.js' });
  vm.runInContext(source, context, { filename: 'backup.js' });
  const told = [];
  window.SolViews.mount('backup', { location: { pathname: '/app/backup/', search: '', hash: '' }, reportReady: (state) => told.push(state) });
  return {
    told,
    fire,
    ...elements,
    document,
    calls,
    timers,
    window,
    location,
    emit(message) {
      if (message.event === 'status') link.status = message;
      for (const listener of [...eventListeners]) listener(message);
    },
    connection(connected) {
      if (!connected) link.status = null;
      for (const listener of [...connectionListeners]) listener({ connected });
      harnessLink(!connected);
    },
    link: harnessLink,
    // As the shell does it. "lock now" is told twice. When the PIN's time runs
    // out the page hears only that a PIN is needed; its own scripts rest anyway.
    async lock() {
      window.solDashboardLock = { covered: true, pinNeeded: true };
      fire('sol-dashboard-pin-needed');
      fire('sol-dashboard-lock-engaged', pinRanOut ? shellListeners : windowListeners);
      window.SolWrites.lock();
      await settle();
    },
    async unlock() {
      window.solDashboardLock.covered = window.solDashboardLock.pinNeeded = false;
      fire('sol-dashboard-unlocked');
      await settle(40);
    },
    hide(hidden) {
      document.hidden = hidden;
      document.dispatchEvent(event('visibilitychange'));
    },
    eraseReads,
    notices,
    noticed,
    subscriptions() { return eventListeners.size + connectionListeners.size; },
    detach() {
      window.SolViews.dispose();
      elements.root.parentElement = null;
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

let pinRanOut = false;
// Once for "lock now", and once for a PIN whose time ran out.
function lockCase(name, fn) {
  for (const ranOut of [false, true]) {
    asyncCase(ranOut ? `${name} (the PIN's time ran out)` : name, async () => {
      pinRanOut = ranOut;
      try { await fn(); } finally { pinRanOut = false; }
    });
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

// A browser can send what is typed in a text field to its maker, to suggest the
// next words.
testCase('the recovery key field takes no help from the browser', () => {
  const workspace = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
  const field = workspace.match(/<textarea\b[^>]*data-confirm-input[^>]*>/)[0];
  for (const off of ['writingsuggestions="false"', 'spellcheck="false"', 'autocomplete="off"']) assert.ok(field.includes(off), off);
});

// The question to replace the key moves into this section when there's no backup,
// and its buttons take their look from the panel they're in.
testCase('the archive section of the backup page is a panel like the others', () => {
  const workspace = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
  assert.match(workspace, /<section class="backup-panel" data-archive-key hidden>/);
});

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
  for (const [name, amount] of [['raw-bytes', 23], ['backup-only-bytes', 3], ['device-free', 31], ['device-total', 100]]) {
    assert.strictEqual(get(name).textContent, amount + ' MB');
  }
  const boundDay = get('days').querySelector('.backup-offload-day');
  assert.strictEqual(boundDay.querySelector('[data-offload-day-backup-only-bytes]').textContent, '3 MB');
  assert.strictEqual(boundDay.querySelector('[data-offload-day-raw-bytes]').textContent, '23 MB');
  assert.ok(!boundDay.querySelector('[data-offload-day-restore]').disabled);
  assert.ok(!boundDay.querySelector('.backup-warning'));
  assert.ok(get('coverage-note').hidden && get('raw-known-row').hidden);
  for (const locations of [['elsewhere'], ['unknown'], ['current', 'elsewhere']]) {
    payload.days[0].recording_storage = locations;
    await refresh();
    assert.ok(!get('coverage-note').hidden);
    assert.strictEqual(get('days').querySelector('[data-offload-day-restore]').disabled, locations.length === 1 && locations[0] === 'elsewhere');
  }
  const tracked = trackMessages(harness);
  payload.days = Array.from({ length: 24 }, (_, i) => ({ ...payload.days[0], day: String(20260101 + i) }));
  await refresh();
  assert.strictEqual(tracked(get('coverage-note'))?.id, 'journal.window.backup.offload.storage.elsewhere.days');
  assert.strictEqual(tracked(get('coverage-note'))?.days, '24');
  assert.ok(!get('coverage-note').textContent.includes('2026'));
  payload.days = Array.from({ length: 4 }, (_, i) => ({ ...payload.days[0], day: String(20260101 + i), recording_storage: ['unknown'] }));
  await refresh();
  assert.strictEqual(tracked(get('coverage-note'))?.id, 'journal.window.backup.offload.storage.unknown.days');
  assert.strictEqual(tracked(get('coverage-note'))?.days, '4');
  payload.days = [];
  click(harness.saveOffload); await settle();
  const completeEmpty = get('days').children[0].textContent;

  payload.backup_only = { total_bytes: null, known_bytes: 2 * MiB, complete: false, degraded: true };
  click(harness.saveOffload); await settle();
  assert.strictEqual(get('raw-bytes').textContent, '23 MB');
  const unavailable = get('backup-only-bytes').textContent;
  assert.ok(unavailable && !/\d/.test(unavailable), unavailable);
  assert.ok(!get('coverage-note').hidden);

  payload.raw_media = { total_bytes: null, known_bytes: 5 * MiB, complete: false };
  payload.backup_only = { total_bytes: null, known_bytes: 2 * MiB, complete: false, unbound_files: 1, degraded: false };
  payload.offload.enabled = false;
  payload.days = [{ day: '20260101', raw_media_bytes: null, raw_media_complete: false, backup_only_bytes: null, backup_only_segments: null, backup_only_complete: false, unbound_files: 1 }];
  click(harness.saveOffload); await settle();
  assert.strictEqual(get('raw-bytes').textContent, unavailable);
  assert.strictEqual(get('backup-only-bytes').textContent, unavailable);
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
  payload.offload.enabled = true;
  await refresh();
  for (const name of ['raw-bytes', 'backup-only-bytes']) assert.strictEqual(get(name).textContent, '0 GB');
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
  assert.ok(harness.root.querySelector('[data-backup-loading]').hidden);
  assert.strictEqual(harness.root.querySelector('[data-backup-summary]').dataset.tone, 'unavailable');
  assert.ok(harness.root.querySelector('[data-backup-way-out] .backup-way-out-help'));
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
  const unavailable = harness.root.querySelector('[data-offload-raw-bytes]').textContent;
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
    assert.ok(explanation.length > 0 && !explanation.includes(reason), `${reason}: ${explanation}`);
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

asyncCase('a linked chronicle explains the failed attempt', async () => {
  const harness = createHarness({ statusQueue: [{
    ...status(restoreOperation('restoring')), enabled: true,
    last_backup: { status: 'error', time: 1770000000, error_reason: 'linked_chronicle' },
  }] });
  await settle();
  const reason = harness.root.querySelector('[data-last-backup-reason]');
  assert.ok(!reason.hidden && reason.textContent.includes('chronicle'), reason.textContent);
  assert.ok(harness.root.querySelector('[data-backup-linked-folders]').hidden);
});

asyncCase('linked folder names follow the last saved copy through refresh', async () => {
  for (const name of ['facets', 'chronicle/20250101']) {
    const copy = { status: 'ok', time: 1769990000, snapshot_id: 'saved', linked_folders: [name] };
    const base = { ...status(restoreOperation('restoring')), enabled: true, last_success_current_setup: true };
    const harness = createHarness({ statusQueue: [
      { ...base, last_backup: { ...copy, last_success: copy } },
      { ...base, last_backup: { status: 'error', time: 1770000000, error_reason: 'timeout', last_success: copy } },
      { ...base, last_backup: { status: 'ok', time: 1770000001 } },
    ] });
    await settle();
    const note = harness.root.querySelector('[data-backup-linked-folders]');
    for (let i = 0; i < 2; i++) {
      assert.ok(!note.hidden && note.textContent.includes(name), note.textContent);
      await harness.runTimer(800);
      await settle();
    }
    assert.ok(note.hidden && !note.textContent);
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

// Which message an element shows, whatever its words are.
function trackMessages(harness) {
  const catalog = harness.window.JournalI18n;
  const shown = new Map();
  harness.window.JournalI18n = { ...catalog, render(id, args) {
    const text = catalog.render(id, args);
    shown.set(text, { id, ...Object.fromEntries(args || []) });
    return text;
  } };
  return element => shown.get(element.textContent);
}

const nowSeconds = () => Math.floor(Date.now() / 1000);
const FINISHED = 'journal.window.backup.status.last.attempt.completed.date';
const FINISHED_AND_NEXT = 'journal.window.backup.status.last.attempt.completed.next.due';
const NEXT = 'journal.window.backup.status.schedule.next.due';
const SCHEDULE = 'journal.window.backup.status.schedule.configuration';

function finishedBackup(ago, extra = {}) {
  const copy = { status: 'ok', time: nowSeconds() - ago, snapshot_id: 'copy-a', error_reason: null };
  return { ...status(), enabled: true, last_backup: { ...copy, last_success: copy }, last_success_current_setup: true,
    schedule: { enabled: true, every: 'hourly', next_due: nowSeconds() + 1800 }, ...extra };
}

for (const [name, payload, expected] of [
  ['a time ahead', finishedBackup(600),
    { summary: FINISHED_AND_NEXT, state: 'ahead', note: null, tile: false }],
  ['a time gone by with nothing finished since',
    finishedBackup(7200, { schedule: { enabled: true, every: 'hourly', next_due: nowSeconds() - 600 } }),
    { summary: FINISHED_AND_NEXT, state: 'passed', note: null, tile: false }],
  ['a time the last backup already met',
    finishedBackup(60, { schedule: { enabled: true, every: 'hourly', next_due: nowSeconds() - 600 } }),
    { summary: FINISHED, note: SCHEDULE, noteState: 'scheduled', tile: false }],
  ['a schedule without a time', finishedBackup(600, { schedule: { enabled: true, every: 'hourly' } }),
    { summary: FINISHED, note: SCHEDULE, noteState: 'scheduled', tile: false }],
  ['no schedule', finishedBackup(600, { schedule: { enabled: false, every: null, next_due: nowSeconds() + 1800 } }),
    { summary: FINISHED, note: SCHEDULE, noteState: 'off', tile: false }],
  ['a schedule that is not known', finishedBackup(600, { schedule: null }),
    { summary: FINISHED, note: SCHEDULE, noteState: 'unknown', tile: false }],
  ['a copy at an earlier destination', finishedBackup(600, { last_success_current_setup: false }),
    { summary: FINISHED_AND_NEXT, state: 'ahead', note: null, tile: true }],
]) {
  asyncCase(`one line says when the last backup finished and when the next is due: ${name}`, async () => {
    const harness = createHarness({ statusQueue: [payload] });
    const messageIn = trackMessages(harness);
    await ready(harness);
    const summary = messageIn(harness.root.querySelector('[data-backup-summary]'));
    assert.strictEqual(summary.id, expected.summary);
    assert.strictEqual(summary.state, expected.state);
    const note = harness.root.querySelector('[data-backup-schedule-note]');
    assert.strictEqual(note.hidden, expected.note === null);
    if (expected.note) {
      assert.strictEqual(messageIn(note).id, expected.note);
      assert.strictEqual(messageIn(note).state, expected.noteState);
    }
    assert.strictEqual(!harness.root.querySelector('[data-backup-success]').hidden, expected.tile);
  });
}

asyncCase('a failed, incomplete, paused or running backup keeps its own state and its last good copy', async () => {
  const backedUp = finishedBackup(7200);
  const good = backedUp.last_backup.last_success;
  const read = async (payload) => {
    const harness = createHarness({ statusQueue: [payload] });
    const messageIn = trackMessages(harness);
    await ready(harness);
    const note = harness.root.querySelector('[data-backup-schedule-note]');
    return {
      summary: messageIn(harness.root.querySelector('[data-backup-summary]'))?.id,
      note: note.hidden ? null : messageIn(note).id,
      tile: !harness.root.querySelector('[data-backup-success]').hidden,
      tone: harness.root.querySelector('[data-backup-summary]').dataset.tone,
    };
  };
  const failed = await read({ ...backedUp,
    last_backup: { status: 'error', time: nowSeconds() - 60, error_reason: 'timeout', last_success: good } });
  assert.deepStrictEqual(failed, { tone: 'attention', tile: true, note: NEXT,
    summary: 'journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed' });
  const partial = { ...good, error_reason: 'incomplete' };
  const incomplete = await read({ ...backedUp, last_backup: { ...partial, last_success: partial } });
  assert.deepStrictEqual(incomplete, { tone: 'attention', tile: true, note: NEXT,
    summary: 'journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is' });
  const paused = await read({ ...backedUp, paused_at: nowSeconds() - 60 });
  assert.deepStrictEqual(paused, { tone: 'neutral', tile: true, note: null,
    summary: 'journal.window.backup.status.paused.on.date' });
  // Other work comes first in the line, and no next time is given while it runs.
  const running = await read({ ...backedUp, operation: restoreOperation('restoring') });
  assert.strictEqual(running.note, SCHEDULE);
  assert.notStrictEqual(running.summary, FINISHED);
  assert.notStrictEqual(running.summary, FINISHED_AND_NEXT);
});

asyncCase('a backup running now is said in place of when the next is due, until it ends', async () => {
  const harness = createHarness({ realtime: true, statusQueue: [
    finishedBackup(7200, { schedule: { enabled: true, every: 'hourly', next_due: nowSeconds() - 600 } })] });
  const messageIn = trackMessages(harness);
  await ready(harness);
  const summary = () => messageIn(harness.root.querySelector('[data-backup-summary]')).id;
  const during = (...tasks) => harness.emit({ event: 'status', tasks: tasks.map((name) => ({ name })) });
  assert.strictEqual(summary(), FINISHED_AND_NEXT);
  during('maintenance:backup:run');
  assert.strictEqual(summary(), 'journal.window.backup.status.last.attempt.completed.running');
  assert.ok(harness.root.querySelector('[data-backup-schedule-note]').hidden, 'said once');
  during('maintenance:indexer:drain');
  assert.strictEqual(summary(), FINISHED_AND_NEXT);
  assert.strictEqual(harness.calls.length, 0, 'the live status is enough');
});

asyncCase('a backup still running after the link comes back is said again', async () => {
  const harness = createHarness({ realtime: true, respond(call) {
    if (call.url !== '/app/backup/status') return undefined;
    return response(finishedBackup(7200, { schedule: { enabled: true, every: 'hourly', next_due: nowSeconds() - 600 } }));
  } });
  const messageIn = trackMessages(harness);
  await ready(harness);
  const summary = () => messageIn(harness.root.querySelector('[data-backup-summary]')).id;
  const runs = () => harness.emit({ event: 'status', tasks: [{ name: 'maintenance:backup:run' }] });
  runs();
  assert.strictEqual(summary(), 'journal.window.backup.status.last.attempt.completed.running');
  harness.connection(false);
  harness.connection(true);
  await settle(32);
  assert.strictEqual(summary(), FINISHED_AND_NEXT, 'nothing has said so since');
  runs();
  assert.strictEqual(summary(), 'journal.window.backup.status.last.attempt.completed.running');
});

asyncCase('the last media count shows with its date while a new one runs, and no control reads it', async () => {
  const MB = 1000000;
  let answer;
  const last = { counted_at: nowSeconds() - 86400, raw_bytes: 23 * MB, backup_only_bytes: 3 * MB };
  const counted = async (media_last_counted) => {
    const harness = createHarness({ respond(call) {
      if (call.url === '/app/backup/status') return response({ ...status(), enabled: true, recovery_key_confirmed: true, media_last_counted });
      if (call.url === '/app/backup/offload/status') return new Promise((resolve) => { answer = resolve; });
    } });
    await ready(harness);
    return harness;
  };
  const harness = await counted(last);
  const messageIn = trackMessages(harness);
  const get = (name) => harness.root.querySelector('[data-offload-' + name + ']');
  assert.strictEqual(get('raw-bytes').textContent, '23 MB');
  assert.strictEqual(get('backup-only-bytes').textContent, '3 MB');
  assert.ok(!get('summary').hidden && !get('loading').hidden);
  assert.ok(get('proof').hidden && get('enable-form').hidden, 'nothing can be changed from a past count');
  answer(response({ success: true, offload: { enabled: true }, days: [],
    raw_media: { total_bytes: 40 * MB, known_bytes: 40 * MB, complete: true },
    backup_only: { total_bytes: 5 * MB, complete: true, degraded: false }, device: { free_bytes: 31 * MB, total_bytes: 100 * MB } }));
  await settle();
  assert.strictEqual(get('raw-bytes').textContent, '40 MB');
  assert.ok(get('loading').hidden);
  assert.strictEqual(messageIn(get('loading')), undefined);

  for (const unusable of [undefined, null, { ...last, raw_bytes: null }]) {
    assert.ok((await counted(unusable)).root.querySelector('[data-offload-summary]').hidden, 'nothing to show yet');
  }
});

asyncCase('a failed read takes the next time away and leaves the last good copy', async () => {
  let fail = false;
  const harness = createHarness({ realtime: true, respond(call) {
    if (call.url !== '/app/backup/status') return undefined;
    return fail ? response({ success: false }, 500) : response(finishedBackup(600));
  } });
  const messageIn = trackMessages(harness);
  await ready(harness);
  const tile = harness.root.querySelector('[data-backup-success]');
  assert.ok(tile.hidden);
  fail = true;
  harness.connection(false);
  harness.connection(true);
  await settle(32);
  const summary = harness.root.querySelector('[data-backup-summary]');
  assert.strictEqual(summary.dataset.tone, 'unavailable');
  assert.ok(![FINISHED, FINISHED_AND_NEXT].includes(messageIn(summary)?.id));
  assert.ok(harness.root.querySelector('[data-backup-schedule-note]').hidden);
  assert.ok(!tile.hidden && tile.querySelector('[data-last-successful-backup]').title);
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

    // Anything that runs next replaces that result, and the page still says it.
    current = status({ kind: 'restore_hosted', phase: 'error', reason_code: 'cancelled' });
    harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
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

for (const restarted of [false, true]) {
  asyncCase(`a turn-off's question is shown and a yes goes back with its code${restarted ? ', after a reload too' : ''}`, async () => {
    const phrase = /"teardown_confirm_phrase":\s*"([^"]+)"/.exec(
      fs.readFileSync(path.join(crateDir, 'assets', 'backup.js'), 'utf8'))[1];
    const none = { count: 0, bytes: 0, uploaded: null };
    const day = Date.UTC(2026, 2, 2, 12) / 1000;
    const asks = (code, question, cause) => ({
      ...status({
        kind: 'teardown', phase: 'error', reason_code: 'backup_unaccounted', ...cause,
        report: { refusal: { kind: 'question', code, changed: false, looked: true, copies: none, others: none, ...question } },
      }), enabled: true, mode: 'byo', recovery_key_confirmed: true,
    });
    const first = asks('aaaa', { copies: { count: 214, bytes: 3200000000, uploaded: [day, day + 9 * 86400] } });
    const second = asks('bbbb', { changed: true, looked: false, others: { count: 2, bytes: null, uploaded: [day, day] } },
      { detail: 'timeout', error_text: 'Fatal: no answer from the storage' });
    const posted = [];
    const kept = new Map();
    const localStorage = {
      getItem: (key) => kept.get(key) ?? null,
      setItem: (key, value) => kept.set(key, String(value)),
      removeItem: (key) => kept.delete(key),
    };
    const opensAgain = async () => {
      const reloaded = createHarness({ statusQueue: [second] });
      reloaded.window.localStorage = localStorage;
      await ready(reloaded);
      return !reloaded.teardownGate.hidden;
    };
    const harness = createHarness({
      statusQueue: [restarted ? first : { ...status(), enabled: true, mode: 'byo', recovery_key_confirmed: true }],
      respond(call) {
        if (call.url !== '/app/backup/teardown') return undefined;
        posted.push(call.request.body && JSON.parse(call.request.body));
        return response(posted.length + restarted === 1 ? first : second);
      },
    });
    harness.window.localStorage = localStorage;
    await ready(harness);
    const box = harness.root.querySelector('[data-teardown-question]');
    const asked = () => [...box.children].map((line) => line.textContent).join(' ');
    const confirm = async () => {
      harness.teardownInput.value = phrase;
      harness.teardownInput.dispatchEvent(event('input'));
      click(harness.teardownConfirm);
      await settle();
    };
    if (!restarted) {
      click(harness.teardownOpen);
      await settle();
      assert.strictEqual(box.hidden, true);
      await confirm();
    }
    assert.strictEqual(harness.teardownGate.hidden, false);
    assert.strictEqual(box.hidden, false);
    assert.strictEqual(harness.root.querySelector('[data-operation-banner]').hidden, true);
    assert.match(asked(), /214.*3\.2 GB.*Mar 2, 2026.*Mar 11, 2026/);
    assert.strictEqual(harness.teardownRestoreFirst.hidden, true);
    assert.strictEqual(harness.teardownStakes.hidden, true);
    const page = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
    assert.ok(page.includes(`data-teardown-question role="group" aria-labelledby="${box.children[0].id}"`));
    // Seeing it is no yes: that takes the word again.
    assert.strictEqual(harness.teardownInput.value, '');
    assert.strictEqual(harness.teardownConfirm.disabled, true);

    const lines = box.children.length;
    await confirm();
    assert.deepStrictEqual(posted.at(-1), { answer: 'aaaa' });
    assert.strictEqual(box.children.length, lines + 2);
    assert.doesNotMatch(asked(), /214/);
    // Why it couldn't look is right under the line that says so, and stays closed.
    const why = box.querySelector('details');
    assert.ok(!why.open);
    assert.deepStrictEqual([...why.children].slice(1).map((line) => line.textContent),
      ['timeout', 'Fatal: no answer from the storage']);
    assert.ok(box.querySelector('.backup-way-out-help'));
    await confirm();
    assert.deepStrictEqual(posted.at(-1), { answer: 'bbbb' });

    // Keeping the backup drops the code with the question, on the next visit too.
    // Leaving without an answer doesn't.
    assert.strictEqual(await opensAgain(), true);
    click(harness.teardownCancel);
    assert.strictEqual(harness.teardownGate.hidden, true);
    assert.strictEqual(await opensAgain(), false);
    click(harness.teardownOpen);
    await settle();
    assert.strictEqual(box.hidden, true);
    assert.strictEqual(harness.teardownStakes.hidden, false);
    await confirm();
    assert.strictEqual(posted.at(-1), undefined);
    assert.strictEqual(await opensAgain(), true);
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
    [setUp(running('enable', 'cleanup_pending')), 'destination'],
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
  const expected = harness.window.BackupStatus.select(served(current));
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
  assert.strictEqual(harness.root.querySelector('[data-backup-summary]').dataset.tone, 'unavailable');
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
  const done = harness.window.BackupStatus.select(served({
    ...backedUp, operation: { kind: 'restore_recovery', phase: 'done', reason_code: null },
  }));
  assert.notStrictEqual(done.tone, 'unavailable', done.text);
  assert.strictEqual(done.text, harness.window.BackupStatus.select(served(backedUp)).text);
  const failed = harness.window.BackupStatus.select(served({
    ...backedUp, operation: { kind: 'restore_recovery', phase: 'error', reason_code: 'restore_failed' },
  }));
  assert.strictEqual(failed.tone, 'attention');
  assert.ok(failed.text.includes("restore: couldn't finish."), failed.text);
});

asyncCase('an action the portal stopped names it, and a restore with unconfirmed settings says it was restored', async () => {
  const said = async (operation) => {
    const harness = createHarness({ statusQueue: [{ ...status(), enabled: true, operation }] });
    await ready(harness);
    return harness.root.querySelector('[data-operation-error]').textContent;
  };
  const stopped = (kind, reason_code) => said({ kind, phase: 'error', reason_code, elapsed_ms: 0 });
  const portal = await stopped('enable_hosted', 'portal_error');
  assert.ok(portal.includes('portal'), portal);
  for (const kind of ['restore_hosted', 'restore_recovery']) {
    const restored = await stopped(kind, 'configuration_unconfirmed');
    assert.ok(restored.includes('was restored'), restored);
  }
  const moved = await stopped('offload', 'configuration_unconfirmed');
  assert.ok(!moved.includes('was restored'), moved);
});

testCase('a paused backup reads as the owner\'s choice, never as failing', () => {
  const harness = createHarness();
  const view = harness.window.BackupStatus.select(served({
    ...status(), enabled: true, paused_at: 1770000000,
    last_backup: { status: 'error', error_reason: 'timeout', time: 1769990000 },
  }));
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

asyncCase('switching storage and back updates day actions in the open page', async () => {
  const saved = { ...status(), enabled: true, recovery_key_confirmed: true, mode: 'byo',
    destination: { repository: 's3:host/bucket/old', backend: 's3', credentials_set: true } };
  const h = createHarness({ respond(call) {
    if (call.url === '/app/backup/status') return response(saved);
    if (call.url === '/app/backup/offload/status') {
      const storage = saved.destination.repository.endsWith('/old') ? 'current' : 'elsewhere';
      return response({ success: true, offload: { enabled: true }, days: [{
        day: '20260101', backup_only_segments: 1, backup_only_bytes: 12, backup_only_complete: true, recording_storage: [storage],
      }], backup_only: { total_days: 1, total_bytes: 12, complete: true, degraded: false } });
    }
    if (call.url === '/app/backup/destination') {
      saved.destination = { ...saved.destination, repository: JSON.parse(call.request.body).repository };
      return response({ ...saved, ok: true, destination_status: { change: 'repository', reason_code: 'repo_exists' } });
    }
  } });
  await ready(h);
  for (const name of ['new','old']) {
    click(h.destinationEdit);
    await settle();
    h.destinationForm.elements.repository.value = 's3:host/bucket/' + name;
    await submit(h.destinationForm);
    click(h.switchConfirm);
    await settle();
    assert.strictEqual(h.root.querySelector('[data-offload-days]').querySelector('[data-offload-day-restore]').disabled, name === 'new');
  }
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
  const { renderFacts } = harness.window.BackupStatus;
  const select = (snapshot) => harness.window.BackupStatus.select(served(snapshot));
  const quiet = select(setUp());
  const asking = select(setUp(askingOperation()));
  assert.deepStrictEqual([asking.text, asking.tone], [quiet.text, quiet.tone]);
  const failed = select(setUp({ ...askingOperation(), reason_code: 'failed' }));
  assert.strictEqual(failed.tone, 'attention');
  const facts = (snapshot) => {
    const element = harness.root.ownerDocument.createElement('div');
    renderFacts(element, served(snapshot));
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

asyncCase('leaving takes the shown key and what was typed with it, and a late answer brings none of it back', async () => {
  const h = await keyHarness();
  const blocks = () => h.root.querySelectorAll('[data-recovery-block]').length;
  const fields = ['secret_access_key', 'account_key', 'teardown_confirm', 'recovery_key']
    .map((name) => h.root.querySelector(`[name="${name}"]`)).filter(Boolean);
  assert.ok(fields.length);
  fields.forEach((field) => { field.value = 'typed here'; });
  assert.ok(blocks());
  h.detach();
  assert.deepStrictEqual([blocks(), fields.map((field) => field.value).join('')], [0, '']);

  // The key is on its way when the owner leaves.
  let answer;
  const late = createHarness({ respond(call) {
    if (call.url === '/app/backup/keys/generate') return new Promise((resolve) => { answer = resolve; });
    return undefined;
  } });
  await ready(late);
  const panel = () => late.root.querySelectorAll('[data-backup-panel]').find((item) => !item.hidden)?.getAttribute('data-backup-panel');
  click(late.generateKey);
  await settle();
  const before = panel();
  late.detach();
  answer(response({ recovery_key_display: 'test key words' }));
  await settle(32);
  assert.deepStrictEqual([late.root.querySelectorAll('[data-recovery-block]').length, panel()], [0, before]);
});

asyncCase('a page the browser may bring back whole has no key on it, and nothing typed', async () => {
  for (const type of [() => keyHarness(), async () => { const h = createHarness(); await ready(h); return h; }]) {
    const h = await type();
    const fields = ['repository', 'access_key_id', 'secret_access_key', 'account_id', 'account_key', 'teardown_confirm', 'recovery_key']
      .map((name) => h.root.querySelector(`[name="${name}"]`)).filter(Boolean);
    const budget = h.root.querySelector('[name="budget_gb"]');
    assert.ok(fields.length);
    fields.forEach((field) => { field.value = 'typed here'; });
    if (budget) { budget.setAttribute('type', 'number'); budget.value = '40'; }
    h.fire('pagehide');
    assert.strictEqual(fields.map((field) => field.value).join(''), '');
    if (budget) assert.strictEqual(budget.value, '40', 'a saved setting stays');
    h.detach();
  }
  const h = await keyHarness();
  h.fire('pagehide');
  assert.strictEqual(h.root.querySelectorAll('[data-recovery-block]').length, 0);
  assert.strictEqual(h.root.querySelector('[data-backup-panel="display"]').hidden, true);
  h.detach();
});

asyncCase('the view says when it has drawn, and again once a failed first read has been made up for', async () => {
  const drawn = createHarness({ realtime: true });
  await ready(drawn);
  assert.deepStrictEqual(drawn.told, ['content']);
  drawn.detach();
  let down = true;
  const h = createHarness({ realtime: true, respond(call) {
    return down && call.url === '/app/backup/status' ? response({ error: 'down' }, 500) : undefined;
  } });
  await ready(h);
  assert.deepStrictEqual(h.told, ['error']);
  down = false;
  h.connection(false);
  h.connection(true);
  await settle(32);
  assert.deepStrictEqual(h.told, ['error', 'content']);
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
    const snapshot = { ...status(null, { bound }), enabled: true, mode: 'operated', recovery_key_confirmed: true, offer_hosted_reconnect: true };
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
  // When a rotation's link is refused while last_backup is still ok, management
  // stays visible and the reconnect button is immediately shown and enabled.
  const refusedRotate = createHarness({
    statusQueue: [{
      ...status({ kind: 'rotate', phase: 'error', standing: 'trouble', reason_code: 'binding_invalid' }, { bound: true }),
      enabled: true,
      mode: 'operated',
      recovery_key_confirmed: true,
      offer_hosted_reconnect: true,
      last_backup: { status: 'ok', time: 1775000000 },
    }],
  });
  await ready(refusedRotate);
  const reconnectButton = refusedRotate.management.querySelector('[data-hosted-reconnect]');
  assert.strictEqual(refusedRotate.management.hidden, false);
  assert.strictEqual(reconnectButton.hidden, false);
  assert.strictEqual(reconnectButton.disabled, false);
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
    if (journal.mode === 'held') {
      return new Promise((resolve, reject) => {
        journal.answer = () => resolve(response(reply));
        journal.lose = () => reject(new TypeError('Failed to fetch'));
        journal.reject = (payload, code) => resolve(response(payload, code));
      });
    }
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

asyncCase('returning during setup follows it to the saved destination without enabling twice', async () => {
  const journal = backupJournal(setUp(running('enable', 'setting_up')));
  const h = await openBackup(journal);
  assert.strictEqual(h.panelShown(), 'management');
  assert.ok(h.destination.hidden && h.byoLocation.hidden);
  journal.saved = { ...setUp(running('enable', 'done')), enabled: true };
  await h.runTimer(800);
  await settle();
  assert.strictEqual(h.panelShown(), 'management');
  assert.ok(!h.byoLocation.hidden && allText(h.byoLocation).includes(EARLIER));
  assert.ok(!h.backupNow.hidden && !h.backupNow.disabled && h.destination.hidden);

  await h.press('destination-edit');
  const replacement = 's3:host/bucket/replacement';
  typeDestination(h, replacement);
  const before = journal.reads;
  h.connection(false);
  h.connection(true);
  await settle();
  assert.ok(journal.reads > before);
  assert.strictEqual(h.panelShown(), 'destination');
  assert.strictEqual(h.destinationForm.elements.repository.value, replacement);
  assert.deepStrictEqual(journal.posts, []);
});

for (const reason of ['auth_failed', 'existing_backup']) {
  asyncCase('returning during setup still shows the destination response for ' + reason, async () => {
    const journal = backupJournal(setUp(running('enable', 'setting_up')));
    const h = await openBackup(journal);
    const question = reason === 'existing_backup';
    journal.saved = setUp({ ...askingOperation(), reason_code: reason, detail: question ? EARLIER : null });
    await h.runTimer(800);
    await settle();
    assert.strictEqual(h.panelShown(), 'destination');
    assert.strictEqual(h.existingGate.hidden, !question);
    assert.strictEqual(h.banner.hidden, question);
    if (question) assert.strictEqual(h.existingRepository.textContent, EARLIER);
    else assert.ok(allText(h.banner).includes('the destination rejected the key or credentials'));
    assert.deepStrictEqual(journal.posts, []);
  });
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

// restic has no way to shut out someone who already opened the backup, so the
// question says so, and what the owner can still do about it.
asyncCase('before the key is replaced, its limit is said, and storage of their own gets a way to close it', async () => {
  for (const [mode, own] of [['byo', true], ['operated', false]]) {
    const h = await openBackup(backupJournal(on({ mode })));
    const line = (name) => h.root.querySelector(`[data-copy="management.rotate_confirm_${name}"]`);
    // The limit itself is always in view. What it means, and what helps, opens under it.
    assert.ok(line('leak_title').textContent.endsWith('replacing it may not be enough'));
    // It can hold the only copy of some media, so what they could delete counts too.
    assert.match(line('leak').textContent, /^someone who already opened or copied your backup can still read .* may be able to delete it all\.$/);
    // The new key comes first, and a new repository alone would keep nobody out:
    // it has the same inner password as the one before. The new credentials are in
    // the next backup, so the old ones can't stay.
    assert.ok(/first finish replacing your key and save the new one\. then make new credentials .* delete the old ones there right away\.$/.test(line('leak_own').textContent) && !line('leak_own').textContent.includes('repository'));
    // The sign-in comes before the key. Someone who can still sign in could start a
    // restore after the key was replaced, and finish it after they were signed out.
    // Access they already have runs on for up to three days, and the next backup
    // has the new key in it, so the key is replaced once more after that.
    const steps = ['only you can open your email', 'remove any email or passkey', 'sign out every other device', 'if you can\'t remove one, replace your key anyway and get help', 'now replace your key, even if', 'up to three more days', 'once more after three days'].map((step) => line('leak_hosted').textContent.indexOf(step));
    assert.ok(steps.every((at, n) => at > (n ? steps[n - 1] : 0)), steps.join());
    assert.deepStrictEqual([line('leak_own').hidden, line('leak_hosted').hidden], [!own, own], mode);
  }
  // Restore refuses a key that no backup has in it yet, and a paused one makes none.
  const h = await openBackup(backupJournal(on()));
  const says = (name) => h.root.querySelector(`[data-copy="management.${name}"]`).textContent;
  assert.match(says('rotate_confirm_body'), /once the old key is replaced, neither key can restore your journal on a new computer until your next backup has finished\. if backup is paused, resume it/);
  assert.ok(!/restor/.test(h.window.JournalI18n.render('journal.window.backup.copy.management.paused.body')));
  // The old key may still restore right after the change, and the new one can't yet.
  assert.match(says('rotate_key_caption'), /^once you replace your key, the old one stops restoring your backup\. you don't need it to make a new one here\./);
  assert.ok(!/right away|new (one|key) (can )?restore|restore with/.test(says('rotate_key_caption')), says('rotate_key_caption'));
  // Replacing the key again only finishes a change that didn't finish. So the steps
  // that keep someone out come after it, whoever keeps the storage.
  for (const mode of ['byo', 'operated']) {
    const stuck = await openBackup(backupJournal(on({ mode, recovery_key_revocation_unresolved: true })));
    const at = (mark) => stuck.root.querySelector(`[data-rotate-${mark}]`);
    assert.deepStrictEqual(['unfinished', 'wait', 'own', 'hosted'].map((mark) => at(mark).hidden), [false, false, true, true], mode);
    assert.match(at('wait').textContent, /^finish this first\. once it's done, you can read here how to keep someone out of your storage\.$/);
    assert.match(at('unfinished').textContent, /didn't finish\. .*replace the key again to finish with the same new key/);
  }
  for (const mark of ['unfinished', 'wait']) assert.strictEqual(h.root.querySelector(`[data-rotate-${mark}]`).hidden, true);
  assert.match(h.window.JournalI18n.render('journal.window.backup.copy.management.rotate.failed.replaced'), /it can restore once a backup made with it has finished\.$/);
  // It's read before the key is replaced, and it's still there when that's done:
  // the question itself goes away with the answer.
  const page = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
  const part = page.slice(page.indexOf('data-place="new-key"'), page.indexOf('rotate-key-confirm'));
  assert.deepStrictEqual(part.match(/management\.rotate_\w+|data-rotate-\w+|data-action="rotate-key"|<\/?details/g), ['management.rotate_key_summary', 'management.rotate_key_caption', '<details', 'data-rotate-leak', 'management.rotate_confirm_leak_title', 'management.rotate_confirm_leak', 'management.rotate_failed_changing', 'data-rotate-unfinished', 'management.rotate_confirm_leak_wait', 'data-rotate-wait', 'management.rotate_confirm_leak_own', 'data-rotate-own', 'management.rotate_confirm_leak_hosted', 'data-rotate-hosted', 'data-rotate-copies', '</details', 'data-action="rotate-key"', 'data-rotate-gate', 'management.rotate_confirm_title', 'data-rotate-left', 'management.rotate_confirm_body', 'data-rotate-archive']);
});

// The archive's drives open with the same key. Its answer is asked for only
// where the shell lists it.
const DRIVE = { id: 'p1', name: 'blue drive', kind: 'external', there: true };
const AHEAD = [{ place: 'p1', name: 'blue drive', there: true }];
async function withArchive(saved, now, { lists = true, make = rotates, places = [DRIVE], before = () => {} } = {}) {
  const journal = backupJournal(saved, make);
  before(journal);
  const { respond } = journal;
  Object.assign(journal, { now, places, asked: 0 });
  journal.respond = (call) => {
    if (!call.url.startsWith('/app/archive/')) return respond(call);
    journal.asked += 1;
    const { now, wait } = journal;
    if (wait && call.url.endsWith('/now')) return wait.then(() => (journal.down ? response({ reason_code: 'busy' }, 503) : response(now)));
    if (journal.down) return response({ reason_code: 'busy' }, 503);
    if (call.url === '/app/archive/api/places') return response({ places: journal.places });
    assert.strictEqual(call.url, '/app/archive/api/now');
    return journal.now ? response(journal.now) : response({ reason_code: 'not_on' }, 404);
  };
  const h = await openBackup(journal, { shell: { app_names: lists ? ['archive', 'backup'] : ['backup'] } });
  await settle(40);
  return Object.assign(h, {
    journal, section: h.root.querySelector('[data-archive-key]'), change: h.root.querySelector('.backup-rotate-key'),
    said: () => h.root.querySelector('[data-rotate-archive]').children.map((line) => line.textContent), body: () => h.root.querySelector('[data-copy="management.rotate_confirm_body"]').textContent,
  });
}
const keyOnly = (over = {}) => ({ ...status(), recovery_key_set: true, recovery_key_confirmed: true, ...over });
const ON = { archive: 'on' };
const OFF = { archive: 'can_turn_on', was: { place: 'p1', name: 'blue drive', bundles: 3 } };
const CHANGED = '2025-01-10T17:30:00Z';
const shipped = createHarness();
const say = (id, args) => shipped.window.JournalI18n.render(`journal.window.archive.${id}`, args);
const blue = ['place', 'blue drive'];
const HERE = say('change.here', [blue]);
const AWAY = say('change.away', [blue]);
const OLDER = say('why.key.earlier', [blue, ['day', "fri jan 10 '25"]]);
const NEWER = say('old.newer', [blue]);
const KEEP_KEY = [{ before: CHANGED, places: [{ place: 'p1', name: 'blue drive' }] }];

asyncCase('without an archive, nothing is asked about one and the page stays as it was', async () => {
  for (const [now, lists, places] of [[ON, false], [null, true], [{ archive: 'can_turn_on' }, true], [ON, true, []]]) {
    const h = await withArchive(on(), now, { lists, places });
    const before = h.body();
    h.rotateKey.disabled = false;
    click(h.rotateKey);
    await settle(40);
    assert.strictEqual(h.journal.asked > 0, lists);
    assert.ok(h.section.hidden && h.change.parentElement === h.management);
    assert.ok(h.root.querySelector('[data-rotate-archive]').hidden && h.body() === before && !/archive|key you have now/.test(before) && h.root.querySelector('[data-rotate-copies]').hidden);
  }
});

asyncCase('with a backup too, the question says what each drive knows, and nothing else changes', async () => {
  const h = await withArchive(on(), ON, { places: [{ ...DRIVE, there: false }] });
  const words = (name) => h.root.querySelector(`[data-copy="management.${name}"]`).textContent;
  assert.ok(h.section.hidden && h.change.parentElement === h.management, 'it stays where it was');
  h.rotateKey.disabled = false;
  click(h.rotateKey);
  await settle(40);
  const none = await withArchive(on(), null);
  for (const name of ['rotate_key_caption', 'rotate_confirm_body']) assert.strictEqual(words(name), none.root.querySelector(`[data-copy="management.${name}"]`).textContent, name);
  const copies = h.root.querySelector('[data-rotate-copies]');
  assert.ok(!h.root.querySelector('[data-rotate-leak]').hidden && !copies.hidden && copies.textContent === say('change.copies'));
  assert.deepStrictEqual(h.said(), [AWAY]);
  assert.ok(!h.rotateConfirm.hidden && !h.rotateConfirm.disabled, 'a drive that is away never stops it');
  h.journal.places = [DRIVE];
  await h.runTimer(3000);
  await settle(40);
  assert.deepStrictEqual(h.said(), [HERE]);
  click(h.rotateCancel);
  const { asked } = h.journal;
  await settle();
  assert.strictEqual(h.journal.asked, asked);
});

asyncCase('changing where the backup goes keeps the key where it was', async () => {
  const h = await withArchive(on(), ON);
  await h.press('destination-edit');
  assert.strictEqual(h.panelShown(), 'destination');
  assert.ok(h.section.hidden && h.change.parentElement === h.management);
});

asyncCase('each drive has one sentence: it gets the new key, or only knows the one of now or an earlier one', async () => {
  const said = async (now, places) => (await withArchive(on(), now, { places })).said();
  const red = { ...DRIVE, id: 'p3', name: 'red drive' };
  const redly = (words) => words.replace('blue drive', 'red drive');
  assert.deepStrictEqual(await said(ON, [DRIVE, { ...red, there: false }]), [HERE, redly(AWAY)]);
  // One that's lost can turn up, and one that isn't used gets it when it is again.
  assert.deepStrictEqual(await said(ON, [{ ...DRIVE, state: 'lost', there: true }]), [AWAY]);
  assert.deepStrictEqual(await said(OFF), [AWAY]);
  // One that missed a change already needs the key from before that.
  assert.deepStrictEqual(await said({ ...ON, keep_key: KEEP_KEY }, [{ ...DRIVE, there: false }, red]), [OLDER, redly(HERE)]);
  assert.deepStrictEqual(await said({ ...OFF, keep_key: KEEP_KEY }), [OLDER]);
  assert.deepStrictEqual(await said({ ...ON, keep_key: [{ before: null, places: [{ place: 'p1', name: '' }] }] }), [say('why.key.earlier.some', [['place', say('setup.nameless')]])]);
  // One with a newer key than this journal isn't said to get anything.
  assert.deepStrictEqual(await said({ ...ON, newer_key: AHEAD }, [{ ...DRIVE, there: false, key: { is: 'newer' } }, red]), [NEWER, redly(HERE)]);
  assert.deepStrictEqual(await said({ ...OFF, newer_key: AHEAD }), [NEWER]);
  assert.deepStrictEqual(await said({ archive: 'can_turn_on', newer_key: AHEAD }), [NEWER], 'also when nothing else names it');
  // One that was turned off, or lost, still has bundles that its key opens, and
  // the key of now can't be shown anymore once it's replaced.
  const grey = { place: 'p2', name: 'grey drive', there: false, state: 'off' };
  const greyly = (words) => words.replace('blue drive', 'grey drive');
  assert.deepStrictEqual(await said({ ...ON, unused: [{ ...grey, opens: true }] }), [HERE, greyly(AWAY)]);
  assert.deepStrictEqual(await said({ ...ON, unused: [grey], keep_key: [{ before: CHANGED, places: [grey] }] }), [HERE, greyly(OLDER)]);
  assert.deepStrictEqual(await said({ ...ON, keep_key: [{ before: CHANGED, places: [grey] }] }), [HERE, greyly(OLDER)]);
  assert.deepStrictEqual(await said({ ...OFF, unused: [{ ...OFF.was, state: 'off', opens: true }, { ...grey, opens: true }] }), [AWAY, greyly(AWAY)]);
  assert.deepStrictEqual(await said({ archive: 'can_turn_on', unused: [{ ...grey, state: 'lost', opens: true }] }), [greyly(AWAY)]);
  // Where the key of now opens everything, that one is to be kept as well.
  const left = [{ before: CHANGED, places: [{ place: 'p1', name: 'blue drive', opens: true }] }];
  assert.deepStrictEqual(await said({ ...ON, keep_key: left }, [{ ...DRIVE, there: false }]), [AWAY, say('old.part', [blue])]);
  assert.deepStrictEqual(await said({ ...ON, keep_key: [...left, { ...left[0], before: '2024-06-02T17:30:00Z' }] }), [HERE, say('old.part', [blue])], 'once for one drive');
  // It's a date, also when that was today.
  const [line] = await said({ ...ON, keep_key: [{ before: new Date().toISOString(), places: KEEP_KEY[0].places }] });
  assert.match(line, / on [a-z]{3} [a-z]{3} \d/);
});

asyncCase('without a backup, what a drive still needs is said beside the key of now', async () => {
  const beside = async (now) => (await withArchive(keyOnly(), now)).root.querySelector('[data-archive-key-older]').children.map((line) => line.textContent);
  assert.deepStrictEqual(await beside(ON), []);
  assert.deepStrictEqual(await beside({ ...ON, keep_key: KEEP_KEY }), [OLDER]);
  assert.deepStrictEqual(await beside({ ...ON, newer_key: AHEAD }), [NEWER]);
  assert.strictEqual((await beside({ ...ON, keep_key: [...KEEP_KEY, { before: '2024-06-02T17:30:00Z', places: KEEP_KEY[0].places }] })).length, 2);
});

asyncCase('without a backup the key can be seen and replaced, and the new one is shown and confirmed', async () => {
  const h = await withArchive(keyOnly(), ON, { make: (url, body, journal) => { if (url.endsWith('/rotate')) journal.saved = keyOnly({ operation: running('rotate', 'rotating') }); } });
  assert.strictEqual(h.panelShown(), 'destination');
  assert.ok(!h.section.hidden && h.change.parentElement === h.section);
  assert.ok(allText(h.section).includes(say('change.only')) && h.change.querySelector('[data-copy="management.rotate_key_caption"]').textContent === `${say('change.caption')} ${say('change.copies')}`);
  assert.ok(!allText(h.section).includes('your backups'));
  // What's in storage and when it restores again is only about a backup.
  assert.ok(h.root.querySelector('[data-rotate-leak]').hidden && h.body() === say('change.body'), h.body());
  await h.press('rotate-key-confirm');
  assert.strictEqual(h.journal.sent('recovery-key/rotate'), 1);
  h.journal.saved = keyOnly({ operation: running('rotate', 'done'), recovery_key_confirmed: false });
  await h.runTimer(800);
  await settle(40);
  assert.ok(h.keyShown() && h.section.hidden, 'the new key has the page to itself');
});

asyncCase('without a backup, a change that failed halfway says to save the new key and nothing about a backup', async () => {
  const failed = { recovery_key_revocation_unresolved: false, recovery_key_confirmed: false, operation: { kind: 'rotate', phase: 'error', reason_code: 'failed', detail: 'recovery_key_replaced', standing: 'trouble' } };
  const said = async (saved) => (await withArchive(saved, ON)).root.querySelector('[data-operation-error]').textContent;
  assert.ok((await said(keyOnly(failed))).endsWith(say('change.failed')));
  assert.ok((await said(on(failed))).endsWith('it can restore once a backup made with it has finished.'));
  // However it ended, the key that was replaced is named right away, not only once the new one is confirmed.
  for (const ended of [failed, { recovery_key_confirmed: false, operation: running('rotate', 'done') }]) {
    const h = await withArchive(keyOnly(), ON);
    // The question's own read never comes back. Its answer would be from before the change.
    h.journal.wait = new Promise(() => {});
    h.rotateKey.disabled = false;
    click(h.rotateKey);
    await settle(40);
    await h.press('rotate-key-confirm');
    h.journal.wait = null;
    h.journal.saved = keyOnly(ended);
    h.journal.now = { ...ON, keep_key: [{ before: CHANGED, places: [{ place: 'p1', name: 'blue drive' }] }] };
    await h.runTimer(800);
    await settle(40);
    assert.ok(allText(h.section).includes(OLDER), allText(h.section));
  }
});

asyncCase('a key that nobody has confirmed says so, and so does an archive with only a lost drive', async () => {
  const h = await withArchive(keyOnly({ recovery_key_confirmed: false }), OFF);
  assert.strictEqual(h.panelShown(), 'intro');
  assert.ok(!h.section.hidden && allText(h.section).includes(say('change.unconfirmed')));
  const lost = await withArchive(keyOnly(), ON, { places: [{ ...DRIVE, state: 'lost', there: false }] });
  assert.ok(!lost.section.hidden && lost.change.parentElement === lost.section);
});

// It was asked for on the archive's account, so that's where it goes on.
testCase('the section about the key can take the focus and leads to the archive', () => {
  const page = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
  const section = page.slice(page.indexOf('data-archive-key hidden'), page.indexOf('backup-state-markers'));
  // What's said about the drives is read out with the question.
  assert.ok(/aria-describedby="backup-rotate-left backup-rotate-body backup-rotate-archive"/.test(page) && /id="backup-rotate-left" data-rotate-left hidden/.test(page) && /id="backup-rotate-archive" data-rotate-archive/.test(page));
  assert.ok(/<h2 data-archive-key-title tabindex="-1">/.test(section) && /<a class="backup-link" href="\/app\/archive\/"[^>]* data-archive-key-go>/.test(section));
});

asyncCase('without a backup, confirming the key leads on to the archive and not to turning a backup on', async () => {
  for (const [now, at] of [[ON, true], [null, false]]) {
    const kept = { ...now, keep_key: [{ before: CHANGED, places: [{ place: 'p1', name: 'blue drive' }] }] };
    // The drive needs the key that was just replaced, and nobody reloads.
    const h = await withArchive(keyOnly({ recovery_key_confirmed: false }), now, { make: (url, body, journal) => { journal.saved = keyOnly(); if (now) journal.now = kept; } });
    assert.ok(!allText(h.section).includes(OLDER));
    await h.press('view-key');
    add(h.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
    await h.press('continue-confirm');
    await submit(h.confirmForm);
    await settle(40);
    assert.strictEqual(h.panelShown(), 'destination');
    assert.strictEqual(h.document.activeElement === h.section.querySelector('h2'), at);
    const go = h.section.querySelector('[data-archive-key-go]');
    assert.strictEqual(h.section.hidden, !at);
    assert.strictEqual(allText(h.section).includes(OLDER), at);
    if (at) assert.deepStrictEqual([go.textContent, go.getAttribute('href')], ['go to the archive', '/app/archive/']);
  }
});

asyncCase('without a backup, the sentence about a drive goes by itself once it has the new key', async () => {
  const retries = (page) => page.pendingTimers().filter((delay) => delay === 3000).length;
  const h = await withArchive(keyOnly(), { ...ON, keep_key: KEEP_KEY });
  assert.ok(allText(h.section).includes(OLDER) && retries(h) === 1);
  h.journal.now = ON;
  await h.runTimer(3000);
  await settle(40);
  assert.deepStrictEqual([allText(h.section).includes(OLDER), retries(h)], [false, 0]);
  // Nothing happens to one that isn't used, or where only something is left over.
  for (const over of [{ state: 'off' }, { opens: true }]) assert.strictEqual(retries(await withArchive(keyOnly(), { ...ON, keep_key: [{ before: CHANGED, places: [{ ...KEEP_KEY[0].places[0], ...over }] }] })), 0);
  // With a backup the section isn't there, so nobody asks for it.
  assert.strictEqual(retries(await withArchive(on(), { ...ON, keep_key: KEEP_KEY })), 0);
});

asyncCase('after the key was confirmed, the page goes on before the archive has answered', async () => {
  let answer;
  const h = await withArchive(keyOnly({ recovery_key_confirmed: false }), ON, { make: (url, body, journal) => { journal.saved = keyOnly(); journal.wait = new Promise((done) => { answer = done; }); } });
  await h.press('view-key');
  add(h.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await h.press('continue-confirm');
  await submit(h.confirmForm);
  await settle(40);
  assert.strictEqual(h.panelShown(), 'destination');
  // Somebody who has gone on to something else by then stays there.
  const typing = h.root.querySelector('[data-destination-form]');
  typing.focus();
  assert.strictEqual(h.document.activeElement, typing);
  h.journal.wait = null;
  answer();
  await settle(40);
  assert.ok(!h.section.hidden && h.document.activeElement === typing);
});

asyncCase('when the archive cannot be read after the key was confirmed, nothing from before the change is said', async () => {
  const h = await withArchive(keyOnly({ recovery_key_confirmed: false }), ON, { make: (url, body, journal) => { journal.saved = keyOnly(); journal.now = null; } });
  await h.press('view-key');
  add(h.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await h.press('continue-confirm');
  await submit(h.confirmForm);
  await settle(40);
  assert.deepStrictEqual([h.panelShown(), h.section.hidden], ['destination', true]);
});

asyncCase('an archive that could not be read is not an archive that is not there', async () => {
  const UNREAD = say('change.unread');
  const ASKED = [UNREAD];
  const down = (journal) => { journal.down = true; };
  // Without a backup this is the one place for the key, so it's there, and says why it knows no more.
  const h = await withArchive(keyOnly(), ON, { before: down });
  assert.ok(!h.section.hidden && h.change.parentElement === h.section && allText(h.section).includes(UNREAD) && !allText(h.section).includes(say('change.only')), allText(h.section));
  h.rotateKey.disabled = false;
  click(h.rotateKey);
  await settle(40);
  assert.deepStrictEqual(h.said(), ASKED);
  assert.ok(!h.rotateConfirm.disabled && h.body() === say('change.body'));
  // It asks again by itself.
  h.journal.down = false;
  await h.runTimer(3000);
  await settle(40);
  assert.ok(!allText(h.section).includes(UNREAD) && h.said()[0] === HERE, h.said().join('|'));
  // Also while no question is open.
  const quiet = await withArchive(keyOnly(), ON, { before: down });
  const retries = (page) => page.pendingTimers().filter((delay) => delay === 3000).length;
  assert.ok(allText(quiet.section).includes(UNREAD));
  assert.strictEqual(retries(quiet), 1);
  quiet.journal.down = false;
  await quiet.runTimer(3000);
  await settle(40);
  assert.ok(!allText(quiet.section).includes(UNREAD) && !quiet.section.hidden, allText(quiet.section));
  assert.strictEqual(retries(quiet), 0, 'it stops asking once it knows');
  const left = await withArchive(keyOnly(), ON, { before: down });
  left.detach();
  assert.strictEqual(retries(left), 0, 'nobody asks for a page that is gone');
  // One that fails only once the page is gone starts nothing.
  let fail;
  const late = await withArchive(keyOnly(), ON, { before: (journal) => { journal.wait = new Promise((done) => { fail = done; }); journal.down = true; } });
  late.detach();
  fail();
  await settle(40);
  assert.strictEqual(retries(late), 0);
  // No archive after all: the question goes with its section, and the focus never went there.
  const none = await withArchive(keyOnly(), { archive: 'can_turn_on' }, { before: down });
  none.rotateKey.disabled = false;
  click(none.rotateKey);
  await settle(40);
  none.journal.down = false;
  await none.runTimer(3000);
  await settle(40);
  assert.deepStrictEqual([none.section.hidden, none.root.querySelector('[data-rotate-gate]').hidden, retries(none)], [true, true, 0]);
  // What the question says is about a backup again.
  for (const name of ['rotate.key.caption', 'rotate.confirm.body']) assert.strictEqual(none.root.querySelector(`[data-copy="management.${name.replaceAll('.', '_')}"]`).textContent, messageOf(none, `journal.window.backup.copy.management.${name}`));
  // A new key that nobody has saved yet is said first.
  const unsaved = await withArchive(keyOnly({ recovery_key_confirmed: false }), ON, { before: down });
  assert.ok(allText(unsaved.section).includes(say('change.unconfirmed')) && allText(unsaved.section).includes(UNREAD));
  // What was read before still holds while one read fails.
  h.journal.down = true;
  await h.runTimer(3000);
  await settle(40);
  assert.strictEqual(h.said()[0], HERE);
  // With a backup the question says it, and it goes when there turns out to be no archive.
  const both = await withArchive(on(), { archive: 'can_turn_on' }, { before: down });
  const own = both.root.querySelector('[data-copy="management.rotate_confirm_body"]');
  both.rotateKey.disabled = false;
  click(both.rotateKey);
  await settle(40);
  assert.ok(both.section.hidden && !both.root.querySelector('[data-rotate-leak]').hidden);
  assert.deepStrictEqual(both.said(), ASKED);
  both.journal.down = false;
  await both.runTimer(3000);
  await settle(40);
  assert.ok(both.root.querySelector('[data-rotate-archive]').hidden && own.textContent.startsWith('save and confirm the new key'), own.textContent);
  // After the key was confirmed, what was read before it changed isn't said, and the section stays.
  const after = await withArchive(keyOnly({ recovery_key_confirmed: false }), ON, { make: (url, body, journal) => { journal.saved = keyOnly(); journal.down = true; } });
  await after.press('view-key');
  add(after.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await after.press('continue-confirm');
  await submit(after.confirmForm);
  await settle(40);
  assert.deepStrictEqual([after.panelShown(), after.section.hidden, allText(after.section).includes(UNREAD)], ['destination', false, true]);
  assert.ok(after.document.activeElement !== after.section.querySelector('h2'), 'the focus waits until there is an archive to go to');
  // The first key for a first backup: there's no archive, so the focus doesn't go to its section either.
  const first = await withArchive(keyOnly({ recovery_key_confirmed: false }), { archive: 'can_turn_on' }, { make: (url, body, journal) => { journal.saved = keyOnly(); } });
  await first.press('view-key');
  add(first.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await first.press('continue-confirm');
  await submit(first.confirmForm);
  await settle(40);
  assert.deepStrictEqual([first.panelShown(), first.section.hidden], ['destination', true]);
  assert.ok(first.document.activeElement !== first.section.querySelector('h2'), 'never to a section that is hidden');
});

asyncCase('an answer asked for before the key changed is not used after it', async () => {
  const kept = { ...ON, keep_key: [{ before: CHANGED, places: [{ place: 'p1', name: 'blue drive' }] }] };
  const h = await withArchive(keyOnly({ recovery_key_confirmed: false }), ON, { make: (url, body, journal) => { journal.saved = keyOnly(); journal.now = kept; } });
  // A read is out, and hangs until the new key was confirmed.
  let answer;
  h.journal.wait = new Promise((done) => { answer = done; });
  h.rotateKey.disabled = false;
  click(h.rotateKey);
  await settle(40);
  h.journal.wait = null;
  await h.press('view-key');
  add(h.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await h.press('continue-confirm');
  await submit(h.confirmForm);
  await settle(40);
  const says = () => allText(h.section).includes(OLDER);
  assert.ok(says(), allText(h.section));
  answer();
  await settle(40);
  assert.ok(says(), 'the late answer changes nothing');
});

asyncCase('once the key was replaced, the drives are asked about again', async () => {
  const h = await withArchive(keyOnly(), ON, { make: (url, body, journal) => { if (url.endsWith('/rotate')) journal.saved = keyOnly({ operation: running('rotate', 'rotating') }); } });
  await h.press('rotate-key-confirm');
  const { asked } = h.journal;
  h.journal.saved = keyOnly({ operation: running('rotate', 'done'), recovery_key_confirmed: false });
  await h.runTimer(800);
  await settle(40);
  assert.ok(h.journal.asked > asked);
});

const holds = (harness) => harness.window.SolViews.current().ctx.kept;

asyncCase('a typed recovery key is asked about before it goes, not once it is on its way, and never kept', async () => {
  const journal = backupJournal({ ...status(), recovery_key_set: true, recovery_key_confirmed: false });
  const harness = await openBackup(journal);
  harness.root.querySelectorAll('[data-backup-panel]').forEach((item) => { item.hidden = item.getAttribute('data-backup-panel') !== 'confirm'; });
  const input = harness.root.querySelector('[data-confirm-input]');
  assert.strictEqual(holds(harness).blocks(), false);
  input.value = 'aaaa bbbb';
  assert.strictEqual(holds(harness).blocks(), true);
  assert.strictEqual(holds(harness).save, undefined, 'the shell keeps where the page stood, and nothing in it');
  journal.mode = 'held';
  harness.confirmForm.dispatchEvent(event('submit', { bubbles: true, cancelable: true }));
  await settle();
  assert.strictEqual(holds(harness).blocks(), false);
  input.value = 'aaaa cccc';
  assert.strictEqual(holds(harness).blocks(), true, 'another one is typed since');
  harness.root.querySelectorAll('[data-backup-panel]').forEach((item) => { item.hidden = item.getAttribute('data-backup-panel') !== 'display'; });
  assert.strictEqual(holds(harness).blocks(), true, 'the key is looked at once more');
});

asyncCase('typed storage is asked about until it is sent, and again when it is refused', async () => {
  const journal = backupJournal(setUp());
  const harness = await openBackup(journal);
  assert.strictEqual(harness.panelShown(), 'destination');
  assert.strictEqual(holds(harness).blocks(), false);
  harness.destinationForm.elements.backend.value = 'b2';
  assert.strictEqual(holds(harness).blocks(), false, 'the menu alone is nothing typed');
  harness.destinationForm.elements.backend.value = 's3';
  typeDestination(harness, 's3:host/bucket/new');
  assert.strictEqual(holds(harness).blocks(), true);
  journal.mode = 'held';
  harness.destinationForm.dispatchEvent(event('submit', { bubbles: true, cancelable: true }));
  await settle();
  assert.strictEqual(holds(harness).blocks(), false, 'the check goes on without the page');
  journal.reject({ error: 'no', reason_code: 'auth_failed' }, 502);
  await settle();
  assert.strictEqual(holds(harness).blocks(), true);
  journal.mode = 'ok';
  harness.destinationForm.dispatchEvent(event('submit', { bubbles: true, cancelable: true }));
  await settle();
  assert.strictEqual(holds(harness).blocks(), false, 'saved');
  const fields = harness.destinationForm.elements;
  fields.backend.value = 'b2';
  assert.strictEqual(holds(harness).blocks(), false, 'the menu alone, after a save too');
  fields.account_key.value = 'made-up-other';
  assert.strictEqual(holds(harness).blocks(), true);
  fields.backend.value = 's3';
  assert.strictEqual(holds(harness).blocks(), true, 'typed for the kind of storage that the menu hides now');
});

asyncCase('an opened storage form is nothing typed, and a changed one is', async () => {
  const harness = await openBackup(backupJournal(on()));
  await harness.press('destination-edit');
  assert.strictEqual(harness.panelShown(), 'destination');
  assert.strictEqual(holds(harness).blocks(), false);
  harness.destinationForm.elements.repository.value = 's3:host/bucket/new';
  assert.strictEqual(holds(harness).blocks(), true);
  await harness.press('destination-edit-cancel');
  assert.strictEqual(holds(harness).blocks(), false);
});

asyncCase('a changed number is asked about, and an open turn-off is not', async () => {
  const harness = await openBackup(backupJournal(on()));
  const budget = harness.root.querySelector('[data-offload-budget-input]');
  assert.strictEqual(budget.value, '50');
  await harness.press('teardown-open');
  harness.teardownInput.value = 'turn off backup';
  assert.strictEqual(holds(harness).blocks(), false);
  budget.value = '64';
  assert.strictEqual(holds(harness).blocks(), true);
  await harness.press('destination-edit');
  assert.strictEqual(harness.panelShown(), 'destination');
  assert.strictEqual(holds(harness).blocks(), true, 'behind the storage form too');
  await harness.press('destination-edit-cancel');
  budget.value = '50';
  assert.strictEqual(holds(harness).blocks(), false);
});

testCase('the page names its parts, and no control that starts or confirms something', () => {
  const html = fs.readFileSync(path.join(crateDir, 'assets', 'workspace.html'), 'utf8');
  const named = [...html.matchAll(/data-place="([^"]+)"/g)].map((match) => match[1]);
  assert.ok(named.length > 5 && new Set(named).size === named.length);
  for (const [tag] of html.matchAll(/<[^>]*data-place-part="[^"]+"[^>]*>/g)) assert.ok(tag.startsWith('<a '), tag);
});

// A key change that stopped at storage the journal has left since.
const LEFT = { recovery_key_left_behind: 'answer-1', recovery_key_left_behind_where: 's3:host/earlier' };
const rotateWords = (h, name, args) => h.window.JournalI18n.render(`journal.window.backup.copy.management.rotate.${name}`, args);
const leftPart = (h) => h.root.querySelector('[data-rotate-left]');
const leftSaid = (h) => (leftPart(h).hidden ? null : leftPart(h).children.map((line) => line.textContent));
const sentAnswers = (journal) => journal.posts.filter(([url]) => url.endsWith('/recovery-key/rotate')).map(([, body]) => body ?? null);
async function askRotate(h) {
  h.rotateKey.disabled = false;
  click(h.rotateKey);
  await settle(40);
}

asyncCase('a key change that never finished elsewhere is named in the question, and the yes goes with it', async () => {
  for (const [where, line] of [['s3:host/earlier', 'left.at'], ['operated', 'left.hosted'], ['', 'left.earlier'], [null, 'left.earlier']]) {
    const journal = backupJournal(on({ ...LEFT, recovery_key_left_behind_where: where }), rotates);
    const h = await openBackup(journal);
    assert.strictEqual(leftSaid(h), null, 'not before the question is open');
    await askRotate(h);
    assert.deepStrictEqual(leftSaid(h), [rotateWords(h, line, line === 'left.at' ? [['where', where]] : undefined), rotateWords(h, 'left.body')]);
    assert.strictEqual(leftSaid(h)[0].includes('s3:host/earlier'), line === 'left.at');
    assert.ok(!/operated"|null|undefined/.test(leftSaid(h).join()));
    await h.press('rotate-key-confirm');
    assert.deepStrictEqual(sentAnswers(journal), [{ leave_behind: 'answer-1' }]);
  }
});

asyncCase('without one the question has no such part, and the key is replaced as before', async () => {
  for (const none of [{}, { recovery_key_left_behind: null, recovery_key_left_behind_where: null }]) {
    const journal = backupJournal(on(none), rotates);
    const h = await openBackup(journal);
    await askRotate(h);
    assert.strictEqual(leftSaid(h), null);
    await h.press('rotate-key-confirm');
    assert.deepStrictEqual(sentAnswers(journal), [null]);
  }
});

asyncCase('the yes belongs to what was read: a later status changes neither the question nor the answer', async () => {
  for (const later of [{ recovery_key_left_behind: 'answer-2', recovery_key_left_behind_where: 's3:host/other' }, { recovery_key_left_behind: null, recovery_key_left_behind_where: null }]) {
    const journal = backupJournal(on({ ...LEFT, operation: running('backup', 'backing_up') }), rotates);
    const h = await openBackup(journal);
    await askRotate(h);
    const before = leftSaid(h);
    const reads = journal.reads;
    journal.saved = on({ ...later, operation: running('backup', 'done') });
    await h.runTimer(800);
    await settle(40);
    assert.ok(journal.reads > reads, 'the status was read again');
    assert.deepStrictEqual(leftSaid(h), before);
    await h.press('rotate-key-confirm');
    assert.deepStrictEqual(sentAnswers(journal), [{ leave_behind: 'answer-1' }]);
  }
});

asyncCase('an answer that came too late says so, and the question is asked anew', async () => {
  const journal = backupJournal(on(LEFT), rotates);
  const h = await openBackup(journal);
  await askRotate(h);
  await h.press('rotate-key-cancel');
  await askRotate(h);
  await h.press('rotate-key-confirm');
  const refused = { kind: 'rotate', phase: 'error', reason_code: 'backup_setup_changed', detail: null, standing: 'trouble' };
  journal.saved = on({ recovery_key_left_behind: 'answer-2', recovery_key_left_behind_where: 'operated', operation: refused });
  await h.runTimer(800);
  await settle(40);
  const error = () => h.root.querySelector('[data-operation-error]').textContent;
  assert.strictEqual(error(), rotateWords(h, 'failed.left'));
  await askRotate(h);
  assert.strictEqual(leftSaid(h)[0], rotateWords(h, 'left.hosted'));
  await h.press('rotate-key-confirm');
  assert.deepStrictEqual(sentAnswers(journal), [{ leave_behind: 'answer-1' }, { leave_behind: 'answer-2' }]);
  // With nothing left behind, the reason is another one.
  const other = await openBackup(backupJournal(on({ operation: refused })));
  assert.notStrictEqual(other.root.querySelector('[data-operation-error]').textContent, rotateWords(h, 'failed.left'));
});

asyncCase('a backup that was given up is refused with its own words, hosted or not', async () => {
  for (const [kind, name] of [['enable', 'left.refused.enable'], ['enable_hosted', 'left.refused.hosted']]) {
    const h = await openBackup(backupJournal(on({ enabled: false, operation: { kind, phase: 'error', reason_code: 'backup_setup_changed', detail: null, standing: 'trouble' } })));
    assert.strictEqual(h.root.querySelector('[data-operation-error]').textContent, rotateWords(h, name), kind);
  }
  const journal = backupJournal(on());
  const h = await openBackup(journal);
  click(h.destinationEdit);
  typeDestination(h, 's3:host/earlier');
  await submit(h.destinationForm);
  journal.refusal = [502, { error: 'x', reason_code: 'backup_setup_changed' }];
  click(h.switchConfirm);
  await settle();
  assert.strictEqual(h.destinationStatus.textContent, rotateWords(h, 'left.refused'));
});

asyncCase('without a backup it can be left behind too, and nothing says that replacing the key again finishes it', async () => {
  const half = { ...LEFT, recovery_key_revocation_unresolved: true, recovery_key_revocation_pending: true };
  const h = await withArchive(keyOnly(half), ON, { make: (url, body, journal) => { if (url.endsWith('/rotate')) journal.saved = keyOnly({ operation: running('rotate', 'rotating') }); } });
  await askRotate(h);
  assert.deepStrictEqual(leftSaid(h), [rotateWords(h, 'left.at', [['where', 's3:host/earlier']]), rotateWords(h, 'left.body')]);
  await h.press('rotate-key-confirm');
  assert.deepStrictEqual(sentAnswers(h.journal), [{ leave_behind: 'answer-1' }]);
  const failed = { operation: { kind: 'rotate', phase: 'error', reason_code: 'failed', detail: null, standing: 'trouble' }, recovery_key_revocation_unresolved: true };
  const said = async (more) => (await withArchive(keyOnly({ ...failed, ...more }), ON)).root.querySelector('[data-operation-error]').textContent;
  assert.ok((await said({})).includes(rotateWords(h, 'failed.changing')));
  assert.ok(!(await said(LEFT)).includes(rotateWords(h, 'failed.changing')) && await said(LEFT));
});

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

for (const [name, over, label] of [
  ['with nowhere to back up to', { destination: { repository: null, backend: null, credentials_set: false } }, 'confirm.key'],
  ['with no destination at all', { destination: null }, 'confirm.key'],
  ['with a saved destination', {}, 'enable'],
  ['with backup on', { enabled: true }, 'confirm.rotated.key'],
]) {
  asyncCase('confirming the key says what it does ' + name, async () => {
    const harness = await openBackup(backupJournal({ ...on(), enabled: false, recovery_key_confirmed: false, ...over }));
    add(harness.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
    const submits = add(harness.confirmForm, 'button', { type: 'submit', 'data-confirm-submit': '' });
    await harness.press('continue-confirm');
    assert.strictEqual(harness.panelShown(), 'confirm');
    assert.strictEqual(submits.textContent, messageOf(harness, 'journal.window.backup.copy.action.labels.' + label));
  });
}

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

// The reply is lost with the link, for longer than anyone waits for it.
async function loseLink(harness, journal, press) {
  journal.mode = 'made-lost';
  await press();
  harness.advance(61000);
  await settle(40);
  journal.mode = 'ok';
}
// The page rests, and is back in use.
async function comeBack(harness, journal) {
  harness.hide(true);
  await settle();
  journal.away = false;
  harness.hide(false);
  await settle(40);
}
const away = (make) => (url, body, journal) => { const reply = make(url, body, journal); journal.away = true; return reply; };
const waits = (harness) => {
  const line = harness.root.querySelector('[data-key-waiting]');
  return !line.hidden && line.textContent !== '';
};
const confirmed = () => ({ ...rotated(), recovery_key_confirmed: true });

for (const [name, back] of [['over', () => rotated()], ['still running', () => null]]) {
  asyncCase(`a key change nobody confirmed is followed once the link is back, ${name} by then`, async () => {
    const journal = backupJournal(on(), away(rotates));
    const harness = await openBackup(journal);
    await loseLink(harness, journal, () => harness.press('rotate-key-confirm'));
    assert.strictEqual(harness.note(), messageOf(harness, UNCONFIRMED));
    journal.saved = back() || journal.saved;
    await comeBack(harness, journal);
    assert.strictEqual(harness.note(), '');
    if (!back()) {
      journal.saved = rotated();
      await harness.runTimer(800);
      await settle(40);
    }
    assert.ok(harness.keyShown());
    assert.strictEqual(journal.sent('recovery-key/rotate'), 1);
  });
}

asyncCase('a key change that starts after nobody could confirm it is found without a return', async () => {
  const journal = backupJournal(on(), rotates);
  const harness = await openBackup(journal);
  journal.mode = 'lost';
  await harness.press('rotate-key-confirm');
  assert.strictEqual(harness.note(), messageOf(harness, UNCONFIRMED));
  journal.saved = on({ operation: running('rotate', 'rotating') });
  await harness.runTimer(15000);
  await settle();
  assert.strictEqual(harness.note(), '');
  assert.strictEqual(harness.root.getAttribute('data-state'), 'rotating');
  assert.ok(!harness.pendingTimers().includes(15000), 'and is followed like any other');
  journal.saved = rotated();
  await harness.runTimer(800);
  await settle();
  assert.ok(harness.keyShown());
});

asyncCase('a key change answered late is followed, and one refused late says why', async () => {
  for (const refused of [false, true]) {
    const journal = backupJournal(on(), (url, body, it) => (refused ? undefined : rotates(url, body, it)));
    const harness = await openBackup(journal, { respond(call) {
      if (refused && call.url.endsWith('/rotate')) {
        journal.posts.push([call.url]);
        return new Promise((resolve) => { journal.answer = () => resolve(response({ error: 'x', reason_code: 'backup_busy' }, 400)); });
      }
      return journal.respond(call);
    } });
    journal.mode = 'held';
    journal.away = false;
    const reads = journal.saved;
    await harness.press('rotate-key-confirm');
    const started = journal.saved;
    // Nothing of it shows until the answer comes.
    journal.saved = reads;
    harness.advance(61000);
    await settle(40);
    assert.strictEqual(harness.note(), messageOf(harness, UNCONFIRMED));
    journal.saved = started;
    journal.mode = 'ok';
    journal.answer();
    await settle(40);
    if (refused) {
      assert.strictEqual(harness.note(), messageOf(harness, 'journal.window.backup.copy.operation.reason.labels.backup.busy'));
      // Another page's change, then: its key opens there, not here.
      journal.saved = on({ operation: running('rotate', 'rotating') });
      await comeBack(harness, journal);
    } else {
      assert.strictEqual(harness.note(), '');
    }
    journal.saved = rotated();
    await harness.runTimer(800);
    await settle();
    assert.strictEqual(harness.keyShown(), !refused);
    assert.strictEqual(waits(harness), true);
  }
});

asyncCase('turning off and deleting that ended while the link was gone is shown as ended', async () => {
  const journal = backupJournal(on(), away((url, body, it) => { it.saved = on({ operation: running('teardown', 'tearing_down') }); }));
  const harness = await openBackup(journal);
  await harness.press('teardown-open');
  harness.teardownInput.value = 'delete';
  harness.teardownInput.dispatchEvent(event('input'));
  await loseLink(harness, journal, () => harness.press('teardown-confirm'));
  journal.saved = { ...on({ operation: running('teardown', 'done') }), enabled: false, recovery_key_set: false, recovery_key_confirmed: false };
  await comeBack(harness, journal);
  assert.strictEqual(harness.panelShown(), 'intro');
  assert.strictEqual(harness.teardownStatus.textContent, '');
});

asyncCase('a new key nobody saved yet is said beside the button that shows it, until it is confirmed', async () => {
  const journal = backupJournal(on({ operation: running('rotate', 'rotating') }), (url, body, it) => {
    if (url.endsWith('/confirm')) it.saved = confirmed();
  });
  // Loaded while the key was being replaced.
  const harness = await openBackup(journal);
  assert.ok(!waits(harness));
  journal.saved = rotated();
  await harness.runTimer(800);
  await settle();
  assert.strictEqual(harness.panelShown(), 'management');
  assert.ok(waits(harness));
  await harness.press('view-key');
  assert.ok(harness.keyShown());
  add(harness.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await harness.press('continue-confirm');
  await submit(harness.confirmForm);
  assert.strictEqual(harness.panelShown(), 'management');
  assert.ok(!waits(harness));
  // One the page knows nothing of but from the read on the way back.
  journal.saved = rotated();
  await comeBack(harness, journal);
  assert.ok(waits(harness));
  await harness.press('view-key');
  assert.ok(harness.keyShown());
  journal.saved = on({ recovery_key_set: false, recovery_key_confirmed: false, enabled: false, mode: 'operated' });
  await comeBack(harness, journal);
  assert.ok(!waits(harness), 'there is no key yet');
});

for (const seen of [true, false]) {
  asyncCase(`a key replaced again, long after one nobody confirmed, is replaced: ${seen ? 'seen' : 'not seen'} here meanwhile`, async () => {
    const journal = backupJournal(on(), rotates);
    const harness = await openBackup(journal);
    journal.mode = 'lost';
    await harness.press('rotate-key-confirm');
    // It came through after all, and its key was confirmed.
    journal.saved = confirmed();
    if (seen) await comeBack(harness, journal);
    journal.mode = 'ok';
    await harness.press('rotate-key-confirm');
    assert.strictEqual(journal.sent('recovery-key/rotate'), 2);
    assert.strictEqual(harness.window.SolQuestion.asked, 0);
    assert.strictEqual(harness.root.getAttribute('data-state'), 'rotating');
  });
}

asyncCase('a second press after a key change nobody confirmed shows the key that one made', async () => {
  const journal = backupJournal(on(), rotates);
  const harness = await openBackup(journal);
  journal.mode = 'lost';
  await harness.press('rotate-key-confirm');
  journal.saved = rotated();
  journal.mode = 'ok';
  await harness.press('rotate-key-confirm');
  assert.ok(harness.keyShown());
  assert.strictEqual(journal.sent('recovery-key/rotate'), 1);
});

asyncCase('the same day is restored again when it is asked for again', async () => {
  const journal = backupJournal(on(), (url, body, it) => { it.saved = on({ operation: running('offload_restore', 'restoring') }); });
  const media = journal.media;
  journal.media = () => ({ ...media(), days: [{ day: '20260101', backup_only_bytes: 5e9, backup_only_segments: 2 }] });
  const harness = await openBackup(journal);
  journal.mode = 'lost';
  await harness.press('offload-restore-day');
  journal.saved = on({ operation: { ...running('offload_restore', 'error'), reason_code: 'locked' } });
  journal.mode = 'ok';
  await harness.press('offload-restore-day');
  assert.strictEqual(journal.sent('offload/restore'), 2);
  assert.strictEqual(harness.root.getAttribute('data-state'), 'restoring');
});

asyncCase('a destination that is there already is no proof that new credentials for it were saved', async () => {
  const journal = backupJournal(on(), movesTo);
  const harness = await openBackup(journal);
  click(harness.destinationEdit);
  typeDestination(harness, 's3:host/bucket/new');
  await submit(harness.destinationForm);
  // Moved there with other credentials, unseen here.
  journal.saved = on({ destination: { repository: 's3:host/bucket/new', backend: 's3', credentials_set: true } });
  journal.mode = 'lost';
  click(harness.switchConfirm);
  await settle();
  assert.strictEqual(harness.panelShown(), 'destination');
  assert.strictEqual(harness.destinationStatus.textContent, messageOf(harness, UNCONFIRMED));
});

asyncCase('a key confirmed elsewhere is no proof that the one typed here matched', async () => {
  const journal = backupJournal(on({ recovery_key_confirmed: false }));
  const harness = await openBackup(journal);
  await harness.press('view-key');
  add(harness.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await harness.press('continue-confirm');
  journal.saved = on();
  journal.mode = 'lost';
  await submit(harness.confirmForm);
  assert.strictEqual(harness.panelShown(), 'confirm');
  assert.strictEqual(harness.root.querySelector('[data-confirm-error]').textContent, messageOf(harness, UNCONFIRMED));
});

asyncCase('a destination answered late closes its form, unless something else was typed since', async () => {
  for (const typed of [false, true]) {
    const journal = backupJournal(on(), movesTo);
    const harness = await openBackup(journal);
    click(harness.destinationEdit);
    typeDestination(harness, 's3:host/bucket/old');
    journal.mode = 'held';
    await submit(harness.destinationForm);
    harness.advance(301000);
    await settle(40);
    assert.strictEqual(harness.destinationStatus.textContent, messageOf(harness, UNCONFIRMED));
    if (typed) harness.destinationForm.elements.secret_access_key.value = 'another-made-up';
    journal.answer();
    await settle();
    assert.strictEqual(harness.destinationStatus.textContent, '');
    assert.strictEqual(harness.panelShown(), typed ? 'destination' : 'management');
  }
});

for (const [gate, action] of [['turning off', 'teardown-open'], ['moving', 'destination']]) {
  asyncCase(`asking about ${gate} with the link gone keeps the media that is drawn, and doesn't count on it`, async () => {
    const journal = backupJournal(on());
    const media = journal.media;
    journal.media = () => ({ ...media(), backup_only: { total_days: 3, total_bytes: 5e9, total_segments: 9, degraded: false, complete: true } });
    const harness = await openBackup(journal);
    const section = harness.root.querySelector('[data-offload-section]');
    const drawn = section.getAttribute('data-offload-state');
    journal.away = true;
    if (action === 'destination') {
      click(harness.destinationEdit);
      typeDestination(harness, 's3:host/bucket/new');
      await submit(harness.destinationForm);
      assert.strictEqual(harness.switchDays.textContent, messageOf(harness, 'journal.window.backup.copy.destination.edit.confirm.days.unavailable'));
    } else {
      await harness.press(action);
      assert.ok(!harness.teardownConfirmField.hidden);
      assert.strictEqual(harness.teardownStakes.textContent, messageOf(harness, 'journal.window.backup.copy.management.teardown.gate.unavailable.lead'));
    }
    assert.strictEqual(section.getAttribute('data-offload-state'), drawn);
    await comeBack(harness, journal);
    if (action !== 'destination') assert.ok(harness.teardownConfirmField.hidden, 'three days are only there');
  });
}

asyncCase('leaving while the status is read before a key change: not sent, and said so', async () => {
  const journal = backupJournal(on(), rotates);
  const harness = await openBackup(journal);
  journal.slow = true;
  await harness.press('rotate-key-confirm');
  harness.detach();
  harness.window.beginViewGeneration();
  journal.answerRead();
  await settle();
  assert.deepStrictEqual(journal.posts, []);
  assert.deepStrictEqual(harness.notices, [messageOf(harness, NOT_SENT)]);
});

asyncCase('what became of a change after the owner left is said where they are', async () => {
  for (const [mode, refusal, says] of [['lost', null, UNCONFIRMED], ['ok', [409, { error: 'in the journal\'s words' }], null], ['ok', null, false]]) {
    const journal = backupJournal(on(), pauses);
    const harness = await openBackup(journal);
    Object.assign(journal, { mode, refusal });
    click(harness.pause);
    harness.detach();
    harness.window.beginViewGeneration();
    await settle(40);
    assert.deepStrictEqual(harness.notices, says === false ? [] : [says ? messageOf(harness, says) : 'in the journal\'s words']);
  }
});

asyncCase('a number changed while backup is still being turned on is asked about', async () => {
  const starting = on({ enabled: false, operation: running('enable', 'setting_up') });
  const h = await openBackup(backupJournal(on({ enabled: false }), (url, body, it) => { it.saved = starting; }));
  await h.press('enable-backup');
  await settle(40);
  assert.strictEqual(h.panelShown(), 'management');
  assert.strictEqual(holds(h).blocks(), false);
  h.root.querySelector('[data-offload-budget-input]').value = '64';
  assert.strictEqual(holds(h).blocks(), true);
});

asyncCase('a second save takes the first one over, and its numbers are on their way all the same', async () => {
  const { journal, h, press } = await openLocked(LOCKED['media limits']);
  assert.strictEqual(holds(h).blocks(), true);
  journal.mode = 'held';
  await press(h);
  h.root.querySelector('[data-offload-floor-input]').value = '12';
  assert.strictEqual(holds(h).blocks(), true);
  await press(h);
  await settle(40);
  assert.strictEqual(holds(h).blocks(), false);
});

asyncCase('a backup whose turning on is answered late shows as one that is on', async () => {
  const off = on({ enabled: false });
  const journal = backupJournal(off, (url, body, it) => { it.saved = on({ operation: running('enable', 'setting_up') }); });
  const harness = await openBackup(journal);
  assert.strictEqual(harness.panelShown(), 'destination');
  journal.mode = 'held';
  await harness.press('enable-backup');
  const started = journal.saved;
  journal.saved = off;
  harness.advance(61000);
  await settle(40);
  assert.strictEqual(harness.destinationStatus.textContent, messageOf(harness, UNCONFIRMED));
  journal.saved = started;
  journal.answer();
  await settle();
  assert.strictEqual(harness.panelShown(), 'management');
  assert.strictEqual(harness.destinationStatus.textContent, '');
});

// The lock, over every change with a way of its own. `make` is what the journal
// does, `press` asks for it, `says` is where its answer is told, and `done`
// whether the page shows it.
const noKey = () => ({ ...on(), enabled: false, recovery_key_set: false, recovery_key_confirmed: false });
const noPlace = () => ({ ...on(), enabled: false, destination: { repository: null, backend: null, credentials_set: false } });
const runs = (kind, phase, more) => (url, body, it) => { it.saved = { ...it.saved, ...more, operation: running(kind, phase) }; };
const shows = (state) => (harness) => harness.root.getAttribute('data-state') === state;
const line = (selector) => (harness) => harness.root.querySelector(selector)?.textContent || '';
const days = (journal) => {
  const media = journal.media;
  journal.media = () => ({ ...media(), days: [{ day: '20260101', backup_only_bytes: 5e9, backup_only_segments: 2 }] });
};
const toConfirm = async (harness) => {
  await harness.press('view-key');
  add(harness.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await harness.press('continue-confirm');
};
const toTeardown = async (harness) => {
  await harness.press('teardown-open');
  harness.teardownInput.value = 'delete';
  harness.teardownInput.dispatchEvent(event('input'));
};
const LOCKED = {
  'a first key': { from: noKey, path: 'keys/generate', make: (url, body, it) => { it.saved = { ...it.saved, recovery_key_set: true }; },
    press: (h) => h.press('understand'), done: () => true },
  'a key confirmed': { from: () => on({ mode: 'operated', recovery_key_confirmed: false }), path: 'confirm', prepare: toConfirm,
    make: (url, body, it) => { it.saved = { ...it.saved, recovery_key_confirmed: true }; },
    press: (h) => submit(h.confirmForm), says: line('[data-confirm-error]'), done: (h) => h.panelShown() === 'management' && !waits(h) },
  'a first destination': { from: noPlace, path: 'destination', make: movesTo,
    prepare: (h) => typeDestination(h, 's3:host/bucket/new'), press: (h) => submit(h.destinationForm),
    says: (h) => h.destinationStatus.textContent, done: (h) => line('[data-destination-in-use-repository]')(h) === 's3:host/bucket/new' && !h.enableBackup.disabled },
  'a destination moved': { path: 'destination', make: movesTo,
    async prepare(h) { click(h.destinationEdit); typeDestination(h, 's3:host/bucket/new'); await submit(h.destinationForm); },
    press: async (h) => { click(h.switchConfirm); await settle(); }, says: (h) => h.destinationStatus.textContent,
    done: (h) => h.panelShown() === 'management' && line('[data-byo-location-repository]')(h) === 's3:host/bucket/new' },
  'turning on': { from: () => on({ enabled: false }), path: 'enable', make: runs('enable', 'setting_up', { enabled: true }),
    press: (h) => h.press('enable-backup'), says: (h) => h.destinationStatus.textContent, done: (h) => h.panelShown() === 'management' && shows('setting_up')(h) },
  'signing in again': { from: () => on({ mode: 'operated' }), path: 'enable-hosted', make: runs('enable_hosted', 'waiting'),
    press: (h) => h.press('reconnect-hosted'), done: shows('waiting') },
  'a key replaced': { path: 'recovery-key/rotate', make: runs('rotate', 'rotating'),
    press: (h) => h.press('rotate-key-confirm'), done: shows('rotating') },
  'turning off': { path: 'teardown', make: runs('teardown', 'tearing_down'), prepare: toTeardown,
    press: (h) => h.press('teardown-confirm'), says: (h) => h.teardownStatus.textContent, done: shows('tearing_down') },
  'a day brought back': { path: 'offload/restore', make: runs('offload_restore', 'restoring'), setup: days,
    press: (h) => h.press('offload-restore-day'), says: line('[data-offload-restore-status]'), done: shows('restoring') },
  'a pause': { path: 'pause', make: pauses, press: (h) => h.press('pause'), done: (h) => !h.pausedSection.hidden && h.pauseSection.hidden },
  'how long copies stay': { path: 'retention', make: (url, body, it) => { it.saved = { ...it.saved, retention: { daily: Number(body.daily) } }; },
    prepare(h) {
      h.daily = add(h.retention, 'input', { 'data-retention-field': 'daily' });
      add(h.retention, 'p', { 'data-retention-status': '' });
      h.daily.value = '14';
    }, press: (h) => submit(h.retention), says: line('[data-retention-status]'), done: (h) => h.daily.value === '14' },
  'media limits': { path: 'offload/config', make(url, body, it) { it.saved = { ...it.saved, offload: { ...it.saved.offload, ...body } }; return it.media(); },
    prepare(h) { h.root.querySelector('[data-offload-budget-input]').value = '64'; },
    press: (h) => h.press('offload-save'), says: line('[data-offload-config-status]'), told: 'journal.window.backup.copy.offload.messages.saved',
    done: (h) => h.root.querySelector('[data-offload-budget-input]').value === '64' },
  'media turned on': { from: () => on({ offload: { enabled: false, budget_bytes: 0, floor_bytes: 0 } }), path: 'offload/enable',
    make(url, body, it) { it.saved = on(); return it.media(); },
    press: (h) => h.press('offload-enable'), says: line('[data-offload-config-status]'), told: 'journal.window.backup.copy.offload.messages.saved',
    done: (h) => h.button('offload-enable').hidden },
  'media turned off': { path: 'offload/disable', make(url, body, it) { it.saved = on({ offload: { enabled: false, budget_bytes: 0, floor_bytes: 0 } }); return it.media(); },
    prepare: (h) => { add(h.offloadForm, 'button', { 'data-action': 'offload-disable' }); },
    press: (h) => h.press('offload-disable'), says: line('[data-offload-config-status]'), told: 'journal.window.backup.copy.offload.messages.saved',
    done: (h) => !h.button('offload-enable').hidden },
};

async function openLocked({ from = () => on(), make, setup, prepare, says, told, ...change }, answers = null) {
  const journal = backupJournal(from(), make);
  setup?.(journal);
  const h = await openBackup(journal, answers ? { respond: (call) => answers(call, journal.respond(call)) } : {});
  if (says && change.path.startsWith('offload/') && !says(h)) add(h.offloadForm, 'p', { 'data-offload-config-status': '' });
  if (change.path === 'offload/restore') add(h.offloadForm, 'p', { 'data-offload-restore-status': '' });
  await prepare?.(h);
  return { journal, h, ...change, says: () => (says || h.note)(h), quiet: () => (says || h.note)(h) === (told ? messageOf(h, told) : '') };
}
const busy = (h) => h.root.querySelectorAll('[aria-busy]').length > 0 || h.saveDestination.disabled;

for (const [name, change] of Object.entries(LOCKED)) {
  for (const answered of [false, true]) {
    lockCase(`${name}, made and ${answered ? 'answered behind' : 'its answer lost to'} the lock: one read shows it, sent once`, async () => {
      const { journal, h, press, done, says, quiet, path } = await openLocked(change);
      journal.mode = 'held';
      await press(h);
      assert.strictEqual(journal.sent(path), 1);
      await h.lock();
      const [reads, told] = [journal.reads, h.root.textContent];
      journal[answered ? 'answer' : 'lose']();
      await settle(40);
      assert.ok(journal.reads === reads && h.root.textContent === told, 'nothing is read or drawn behind the lock');
      journal.mode = 'ok';
      await h.unlock();
      assert.strictEqual(journal.reads, reads + 1, 'one read');
      assert.ok(quiet() && done(h), says());
      assert.ok(!busy(h));
      assert.strictEqual(journal.sent(path), 1);
    });
  }

  lockCase(`${name}, made only after the unlock: not confirmed at first, and shown by the next return`, async () => {
    const { journal, h, press, done, says, quiet, path } = await openLocked(change);
    const before = journal.saved;
    journal.mode = 'held';
    await press(h);
    const made = journal.saved;
    journal.saved = before;
    await h.lock();
    const reads = journal.reads;
    await h.unlock();
    assert.strictEqual(says(), messageOf(h, UNCONFIRMED));
    assert.strictEqual(journal.reads, reads + 1);
    assert.ok(!busy(h));
    journal.saved = made;
    journal.answer();
    await settle(40);
    assert.ok(says() === messageOf(h, UNCONFIRMED) && journal.reads === reads + 1, 'the late answer tells nothing');
    await comeBack(h, journal);
    assert.strictEqual(journal.reads, reads + 2);
    assert.ok(quiet() && done(h), says());
    assert.strictEqual(journal.sent(path), 1);
  });

  for (const end of ['answer', 'lose']) asyncCase(`${name}, still out when the page is used again: one read once it has ended, ${end === 'lose' ? 'its answer lost' : 'answered'}`, async () => {
    const { journal, h, press, done, says, path } = await openLocked(change);
    journal.mode = 'held';
    const before = journal.saved;
    await press(h);
    const made = journal.saved;
    journal.saved = before;
    const reads = journal.reads;
    await comeBack(h, journal);
    assert.strictEqual(journal.reads, reads);
    journal.saved = made;
    journal[end]();
    await settle(40);
    // A key is read again after its answer, so that it is the current one.
    const key = path === 'keys/generate';
    assert.strictEqual(journal.reads, reads + (key ? 2 : 1));
    assert.ok(key ? h.keyShown() : done(h), says());
  });
}

lockCase('a run asked for under a lock stays unconfirmed, and goes again only with a yes', async () => {
  for (const answered of [false, true]) {
    const journal = backupJournal(on());
    const harness = await openBackup(journal);
    journal.mode = 'held';
    await harness.press('backup-now');
    await harness.lock();
    journal[answered ? 'answer' : 'lose']();
    journal.mode = 'ok';
    const reads = journal.reads;
    await harness.unlock();
    assert.strictEqual(harness.note(), messageOf(harness, UNCONFIRMED));
    assert.strictEqual(journal.reads, reads + 1);
    assert.ok(!busy(harness));
    await harness.press('backup-now');
    assert.strictEqual(journal.sent('backup-now'), 1);
    assert.strictEqual(harness.window.SolQuestion.asked, 1);
    harness.window.SolQuestion.yes = true;
    await harness.press('backup-now');
    assert.strictEqual(journal.sent('backup-now'), 2);
    assert.strictEqual(harness.note(), '');
  }
});

const signsIn = (url, body, journal) => {
  journal.saved = { ...journal.saved, operation: { ...running('enable_hosted', 'waiting_for_browser'), portal_url: 'https://services.solstone.app/enable/backup?nonce=made-up' } };
};
lockCase('a sign-in whose answer a lock took is one press away, and is not asked for again', async () => {
  const journal = backupJournal(on({ mode: 'operated' }), signsIn);
  const harness = await openBackup(journal);
  const opened = [];
  harness.window.solstoneOutside = { openDelayed: (url) => opened.push(url) };
  assert.ok(harness.button('open-portal').hidden);
  journal.mode = 'held';
  await harness.press('reconnect-hosted');
  await harness.lock();
  journal.lose();
  journal.mode = 'ok';
  await harness.unlock();
  assert.deepStrictEqual([opened.length, harness.note()], [0, '']);
  assert.ok(!harness.button('open-portal').hidden);
  await harness.press('open-portal');
  assert.deepStrictEqual(opened, [journal.saved.operation.portal_url]);
  assert.strictEqual(journal.sent('enable-hosted'), 1);
  // Over, there is nothing left to open.
  journal.saved = on({ mode: 'operated', operation: { ...journal.saved.operation, phase: 'done' } });
  await comeBack(harness, journal);
  assert.ok(harness.button('open-portal').hidden);
});

for (const [name, meanwhile, panel] of [
  ['nothing', () => {}, 'management'],
  ['another destination typed', (h) => typeDestination(h, 's3:host/bucket/another'), 'destination'],
  ['the key opened', async (h) => { click(h.destinationCancel); await h.press('view-key'); }, 'display'],
  ['the key being confirmed', async (h) => { click(h.destinationCancel); await toConfirm(h); }, 'confirm'],
  ['another edit begun', (h) => { click(h.destinationCancel); click(h.destinationEdit); typeDestination(h, 's3:host/bucket/another'); }, 'destination'],
]) {
  asyncCase(`a destination answered in time closes only its own edit, with ${name} meanwhile`, async () => {
    const journal = backupJournal(on(), movesTo);
    const harness = await openBackup(journal);
    click(harness.destinationEdit);
    typeDestination(harness, 's3:host/bucket/new');
    await submit(harness.destinationForm);
    journal.mode = 'held';
    click(harness.switchConfirm);
    await settle();
    const answer = journal.answer;
    assert.strictEqual(journal.sent('destination'), 1);
    journal.mode = 'ok';
    await meanwhile(harness);
    answer();
    await settle(40);
    assert.strictEqual(harness.panelShown(), panel);
    if (panel === 'destination') assert.strictEqual(harness.destinationForm.elements.repository.value, 's3:host/bucket/another');
    else assert.strictEqual(line('[data-byo-location-repository]')(harness), 's3:host/bucket/new');
    if (panel === 'display') assert.ok(harness.keyShown());
    assert.strictEqual(harness.destinationStatus.textContent, '');
    assert.ok(!busy(harness));
  });
}

asyncCase('a reply older than the status drawn since does not stay on the page', async () => {
  const journal = backupJournal(on({ operation: running('offload_restore', 'restoring') }), (url, body, it) => ({ ...it.saved, paused_at: 1770000900 }));
  const harness = await openBackup(journal);
  journal.mode = 'held';
  await harness.press('pause');
  journal.saved = on({ operation: running('offload_restore', 'done'), paused_at: 1770000900 });
  await harness.runTimer(800);
  await settle(40);
  const state = harness.root.getAttribute('data-state');
  assert.notStrictEqual(state, 'restoring');
  journal.answer();
  await settle(40);
  assert.strictEqual(harness.root.getAttribute('data-state'), state);
  assert.ok(!harness.pausedSection.hidden);
});

lockCase('a read still out from before the lock is followed by a newer one', async () => {
  const journal = backupJournal(on(), pauses);
  const harness = await openBackup(journal);
  journal.slow = true;
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
  await settle();
  const [reads, older] = [journal.reads, journal.answerRead];
  assert.ok(older);
  journal.slow = false;
  await harness.lock();
  // Paused from another window meanwhile.
  const before = journal.saved;
  pauses('/pause', {}, journal);
  const now = journal.saved;
  await harness.unlock();
  journal.saved = before;
  older();
  journal.saved = now;
  await settle(40);
  assert.strictEqual(journal.reads, reads + 1);
  assert.ok(!harness.pausedSection.hidden);
});

for (const [name, from, watched] of [['nothing running', on, []], ['something running', () => on({ operation: running('rotate', 'rotating') }), [800]]]) {
  lockCase(`a lock with no change out and ${name}: one read, and the next press works`, async () => {
    const journal = backupJournal(from(), pauses);
    const harness = await openBackup(journal);
    const reads = journal.reads;
    await harness.lock();
    harness.advance(60000);
    await settle();
    assert.strictEqual(journal.reads, reads, 'nothing is read behind the lock');
    await harness.unlock();
    assert.strictEqual(journal.reads, reads + 1);
    for (const ms of watched) assert.ok(harness.pendingTimers().includes(ms), 'followed on');
    await harness.press('pause');
    assert.ok(!harness.pausedSection.hidden);
    assert.strictEqual(harness.window.SolQuestion.asked, 0);
  });
}

lockCase('what a read from before a lock says is asked again after it', async () => {
  const journal = backupJournal(on());
  const harness = await openBackup(journal);
  journal.slow = true;
  harness.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
  await settle();
  const before = journal.answerRead;
  await harness.lock();
  journal.saved = on({ paused_at: 1770000900 });
  journal.slow = false;
  await harness.unlock();
  before();
  await settle(40);
  assert.ok(!harness.pausedSection.hidden);
});

lockCase('a lock while the status is read before a change: it is not sent, then or later', async () => {
  for (const back of ['behind', 'after']) {
    const journal = backupJournal(on(), rotates);
    const harness = await openBackup(journal);
    journal.slow = true;
    await harness.press('rotate-key-confirm');
    const answer = journal.answerRead;
    journal.slow = false;
    await harness.lock();
    if (back === 'behind') answer();
    await settle();
    await harness.unlock();
    answer();
    await settle(40);
    assert.strictEqual(harness.note(), messageOf(harness, NOT_SENT), back);
    assert.deepStrictEqual(journal.posts, []);
    harness.window.SolQuestion.yes = true;
    await harness.press('rotate-key-confirm');
    assert.strictEqual(journal.sent('recovery-key/rotate'), 1);
  }
});

lockCase('what was typed and what was asked is still there after a lock, and can be closed', async () => {
  const journal = backupJournal(on());
  const harness = await openBackup(journal);
  const daily = add(harness.retention, 'input', { 'data-retention-field': 'daily' });
  const budget = harness.root.querySelector('[data-offload-budget-input]');
  await comeBack(harness, journal);
  daily.value = '14';
  budget.value = '64';
  await toTeardown(harness);
  harness.rotateKey.disabled = false;
  click(harness.rotateKey);
  await harness.lock();
  await harness.unlock();
  assert.strictEqual(`${daily.value} ${budget.value} ${harness.teardownInput.value}`, '14 64 delete');
  assert.ok(!harness.teardownGate.hidden && !harness.teardownConfirm.disabled && !harness.rotateGate.hidden);
  await harness.press('teardown-cancel');
  await harness.press('rotate-key-cancel');
  assert.ok(harness.teardownGate.hidden && harness.rotateGate.hidden);
  click(harness.destinationEdit);
  typeDestination(harness, 's3:host/bucket/new');
  await submit(harness.destinationForm);
  await harness.lock();
  await harness.unlock();
  assert.strictEqual(harness.panelShown(), 'destination');
  assert.ok(!harness.switchGate.hidden);
  assert.strictEqual(harness.destinationForm.elements.secret_access_key.value, 'made-up-secret');
  await harness.press('destination-edit-cancel');
  assert.strictEqual(harness.panelShown(), 'management');
  assert.deepStrictEqual(journal.posts, []);
});

// A journal that makes another key for each copy of a press that it runs.
function keyJournal(more) {
  const words = ['', 'one', 'two', 'three', 'four'];
  const keys = { made: 1, reveals: 0 };
  const journal = backupJournal(on(more), (url, body, it) => {
    if (url.endsWith('/rotate')) it.saved = { ...it.saved, operation: running('rotate', 'rotating') };
  });
  const copies = (url) => url.endsWith('/rotate') && journal.saved.operation?.phase === 'rotating';
  const respond = (call) => {
    if (call.url.endsWith('/reveal')) {
      keys.reveals += 1;
      if (keys.lost) return Promise.reject(new TypeError('Failed to fetch'));
      const answer = response({ success: true, recovery_key_display: `${words[keys.made]} ${words[keys.made]}` });
      return keys.hold ? new Promise((resolve) => { keys.answer = () => resolve(answer); }) : answer;
    }
    if (call.url.endsWith('/confirm')) {
      journal.posts.push([call.url]);
      const typed = JSON.parse(call.request.body).recovery_key;
      if (typed !== words[keys.made]) return response({ error: 'x', reason_code: 'recovery_key_mismatch' }, 400);
      journal.saved = { ...journal.saved, recovery_key_confirmed: true };
      return response(journal.saved);
    }
    if (call.request.method === 'POST' && copies(call.url)) {
      journal.posts.push([call.url]);
      return response({ error: 'x', reason_code: 'backup_busy' }, 400);
    }
    if (call.url.endsWith('/rotate') && keys.twice) {
      // The browser sent it twice, and the page hears the second one's answer.
      journal.respond(call);
      return respond(call);
    }
    return journal.respond(call);
  };
  journal.word = () => words[keys.made];
  // The browser's second copy of a press, which gets there on its own.
  journal.copy = () => respond({ url: '/app/backup/recovery-key/rotate', request: { method: 'POST' } });
  journal.ends = () => {
    keys.made += 1;
    journal.saved = { ...journal.saved, operation: running('rotate', 'done'), recovery_key_confirmed: false };
  };
  return { journal, keys, respond };
}
async function openKeys(more) {
  const { journal, keys, respond } = keyJournal(more);
  const h = await openBackup(journal, { respond });
  const grid = () => h.root.querySelectorAll('[data-recovery-block]').map((block) => block.textContent);
  return {
    journal, keys, h,
    blank: () => grid().length === 0,
    current: () => h.keyShown() && grid().every((word) => word === journal.word()),
    async polls(ms) { await h.runTimer(ms); await settle(40); },
  };
}

asyncCase('a second copy of a key change, refused while the first runs, is that change', async () => {
  const { journal, keys, h, current, polls } = await openKeys();
  keys.twice = true;
  await h.press('rotate-key-confirm');
  assert.strictEqual(journal.sent('recovery-key/rotate'), 2, 'two copies came');
  assert.strictEqual(h.note(), '');
  assert.ok(shows('rotating')(h));
  journal.ends();
  await polls(800);
  assert.ok(current());
});

asyncCase('a key replaced by a second copy while it is on the page is taken off it, with the way to the new one', async () => {
  const { journal, h, blank, current, polls } = await openKeys();
  await h.press('rotate-key-confirm');
  journal.ends();
  await polls(800);
  assert.ok(current());
  journal.copy();
  h.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
  await settle(40);
  assert.ok(blank() && h.panelShown() === 'management' && shows('rotating')(h));
  journal.ends();
  await polls(800);
  assert.ok(blank() && waits(h), 'nobody asked for it here, so it waits behind its button');
  await h.press('view-key');
  assert.ok(current());
});

asyncCase('a key is taken off the page when the status shows the next one, whatever ran when it was drawn', async () => {
  const { journal, h, blank, current } = await openKeys({ operation: running('offload_restore', 'restoring') });
  await h.press('view-key');
  assert.ok(current());
  for (const saved of [on(), on({ operation: running('rotate', 'rotating') })]) {
    assert.ok(!blank());
    journal.saved = saved;
    h.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
    await settle(40);
  }
  assert.ok(blank() && h.panelShown() === 'management');
});

asyncCase('a key change whose second copy is refused late is followed all the same', async () => {
  const journal = backupJournal(on(), rotates);
  let answer;
  const harness = await openBackup(journal, { respond(call) {
    if (!call.url.endsWith('/rotate')) return journal.respond(call);
    journal.posts.push([call.url]);
    return new Promise((resolve) => { answer = () => resolve(response({ error: 'x', reason_code: 'backup_busy' }, 400)); });
  } });
  await harness.press('rotate-key-confirm');
  harness.advance(61000);
  await settle(40);
  assert.strictEqual(harness.note(), messageOf(harness, UNCONFIRMED));
  journal.saved = on({ operation: running('rotate', 'rotating') });
  answer();
  await settle(40);
  assert.strictEqual(harness.note(), '');
  assert.ok(shows('rotating')(harness));
  journal.saved = rotated();
  await harness.runTimer(800);
  await settle(40);
  assert.ok(harness.keyShown());
});

asyncCase('a key replaced between two reads that look the same is taken off the page', async () => {
  const { journal, h, blank, current, polls } = await openKeys();
  await h.press('rotate-key-confirm');
  journal.ends();
  await polls(800);
  await comeBack(h, journal);
  assert.ok(current(), 'the same key stays');
  journal.copy();
  journal.ends();
  await comeBack(h, journal);
  assert.ok(blank() && h.panelShown() === 'management' && waits(h));
  await h.press('view-key');
  assert.ok(current());
});

asyncCase('a key read while the next one is being made is not drawn; the next one is', async () => {
  const { journal, keys, h, blank, current, polls } = await openKeys();
  keys.hold = true;
  await h.press('view-key');
  journal.copy();
  keys.hold = false;
  keys.answer();
  await settle(40);
  assert.ok(blank() && shows('rotating')(h));
  journal.ends();
  await polls(800);
  assert.ok(current());
});

asyncCase('a key whose reveal was lost after it was made is said to be unconfirmed, and another can be made', async () => {
  const { journal, keys, h, blank, current, polls } = await openKeys();
  await h.press('rotate-key-confirm');
  journal.ends();
  keys.lost = true;
  await polls(800);
  assert.strictEqual(h.note(), messageOf(h, UNCONFIRMED));
  assert.ok(blank() && waits(h) && h.panelShown() === 'management');
  keys.lost = false;
  h.rotateKey.disabled = false;
  click(h.rotateKey);
  assert.ok(!h.rotateGate.hidden && !h.rotateConfirm.disabled);
  await h.press('rotate-key-confirm');
  assert.strictEqual(journal.sent('recovery-key/rotate'), 2);
  assert.strictEqual(h.note(), '');
  journal.ends();
  await polls(800);
  assert.ok(current());
});

asyncCase('a first key whose reveal was lost is said to be unconfirmed, and the next press shows it', async () => {
  const { journal, keys, respond } = keyJournal();
  journal.saved = noKey();
  const h = await openBackup(journal, { respond(call) {
    if (!call.url.endsWith('/generate')) return respond(call);
    journal.posts.push([call.url]);
    journal.saved = { ...journal.saved, recovery_key_set: true };
    return Promise.reject(new TypeError('Failed to fetch'));
  } });
  keys.lost = true;
  await h.press('understand');
  assert.strictEqual(h.note(), messageOf(h, UNCONFIRMED));
  assert.ok(!h.keyShown());
  keys.lost = false;
  await h.press('understand');
  assert.ok(h.keyShown());
  assert.strictEqual(journal.sent('keys/generate'), 1);
});

for (const [name, cuts] of [['the link', (h) => { h.link(true); h.link(false); }], ['another tab', (h) => { h.hide(true); h.hide(false); }]]) {
  asyncCase(`busy, for a key change that was out during ${name}, is no refusal; the next is made on purpose`, async () => {
    const { journal, h, current, polls } = await openKeys({ operation: running('rotate', 'done'), recovery_key_confirmed: false });
    journal.mode = 'held';
    let answer;
    const fetches = journal.respond;
    journal.respond = (call) => {
      if (!call.url.endsWith('/rotate')) return fetches(call);
      journal.posts.push([call.url]);
      return new Promise((resolve) => { answer = () => resolve(response({ error: 'x', reason_code: 'backup_busy' }, 400)); });
    };
    await h.press('rotate-key-confirm');
    cuts(h);
    await settle(40);
    answer();
    await settle(40);
    assert.strictEqual(h.note(), messageOf(h, UNCONFIRMED));
    assert.ok(!h.keyShown() && !h.rotateConfirm.disabled);
    journal.respond = fetches;
    journal.mode = 'ok';
    h.window.SolQuestion.yes = true;
    await h.press('rotate-key-confirm');
    journal.ends();
    await polls(800);
    assert.strictEqual(journal.sent('recovery-key/rotate'), 2);
    assert.ok(current());
  });
}

asyncCase('busy with something else is a refusal, and says so', async () => {
  const { journal, h } = await openKeys();
  journal.saved = on({ operation: running('offload_restore', 'restoring') });
  journal.refusal = [400, { error: 'x', reason_code: 'backup_busy' }];
  await h.press('rotate-key-confirm');
  assert.strictEqual(h.note(), messageOf(h, 'journal.window.backup.copy.operation.reason.labels.backup.busy'));
});

asyncCase('a key that was replaced since it was written down does not match, and one press shows the current one', async () => {
  const { journal, h, current, polls } = await openKeys();
  await h.press('rotate-key-confirm');
  journal.ends();
  await polls(800);
  assert.ok(current());
  add(h.root.querySelector('[data-backup-panel="display"]'), 'button', { 'data-action': 'continue-confirm' });
  await h.press('continue-confirm');
  h.root.querySelector('[data-confirm-input]').value = journal.word();
  journal.copy();
  journal.ends();
  await submit(h.confirmForm);
  assert.strictEqual(h.panelShown(), 'confirm');
  assert.ok(line('[data-confirm-error]')(h) !== '' && line('[data-confirm-error]')(h) !== messageOf(h, UNCONFIRMED));
  assert.strictEqual(line('[data-confirm-error]')(h), messageOf(h, 'journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch'));
  add(h.confirmForm, 'button', { 'data-action': 'see-key-again' });
  await h.press('see-key-again');
  assert.ok(current(), 'and one press shows the current one');
  await h.press('continue-confirm');
  h.root.querySelector('[data-confirm-input]').value = journal.word();
  await submit(h.confirmForm);
  assert.strictEqual(h.panelShown(), 'management');
  assert.ok(!waits(h));
});

lockCase('a key leaves the page behind a lock, and is drawn again only as the journal gives it', async () => {
  for (const [name, meanwhile] of [['the same', () => {}], ['another', (journal) => journal.ends()], ['no answer', (journal, keys) => { keys.lost = true; }]]) {
    const { journal, keys, h, blank, current } = await openKeys({ operation: running('rotate', 'done'), recovery_key_confirmed: false });
    await h.press('view-key');
    assert.ok(current());
    await h.lock();
    assert.ok(blank());
    meanwhile(journal, keys);
    const [reads, reveals] = [journal.reads, keys.reveals];
    await h.unlock();
    assert.ok(journal.reads === reads + 1 && keys.reveals === reveals + 1, name);
    if (name === 'the same') assert.ok(current());
    else assert.ok(blank() && waits(h), name);
    keys.lost = false;
    if (blank()) await h.press('view-key');
    assert.ok(current(), name);
  }
});

lockCase('a key asked for just before a lock is not drawn behind it', async () => {
  const { keys, h, blank, current } = await openKeys();
  keys.hold = true;
  await h.press('view-key');
  await h.lock();
  keys.hold = false;
  keys.answer();
  await settle(40);
  assert.ok(blank());
  await h.unlock();
  await h.press('view-key');
  assert.ok(current());
});

lockCase('a key that was made and ended behind a lock is one press away', async () => {
  const { journal, h, blank, current } = await openKeys();
  journal.mode = 'held';
  await h.press('rotate-key-confirm');
  await h.lock();
  journal.mode = 'ok';
  journal.ends();
  journal.lose();
  await h.unlock();
  assert.strictEqual(h.note(), '');
  if (blank()) await h.press('view-key');
  assert.ok(current());
  assert.strictEqual(journal.sent('recovery-key/rotate'), 1);
});

lockCase('a key change nobody can confirm after a lock asks before another one is made', async () => {
  const { journal, h, current, polls } = await openKeys();
  const before = journal.saved;
  journal.mode = 'held';
  await h.press('rotate-key-confirm');
  journal.saved = before;
  await h.lock();
  journal.lose();
  await h.unlock();
  assert.strictEqual(h.note(), messageOf(h, UNCONFIRMED));
  journal.mode = 'ok';
  await h.press('rotate-key-confirm');
  assert.strictEqual(journal.sent('recovery-key/rotate'), 1);
  h.window.SolQuestion.yes = true;
  await h.press('rotate-key-confirm');
  assert.strictEqual(journal.sent('recovery-key/rotate'), 2);
  journal.ends();
  await polls(800);
  assert.ok(current());
});

asyncCase('a refusal that names no reason is said as one, and is not called unconfirmed', async () => {
  for (const code of [401, 403]) {
    const journal = backupJournal(on());
    const harness = await openBackup(journal);
    journal.refusal = [code, { error: 'not from here' }];
    for (const action of ['pause', 'rotate-key-confirm', 'backup-now']) {
      await harness.press(action);
      assert.strictEqual(harness.note(), 'not from here');
    }
  }
});

for (const [name, change] of Object.entries(LOCKED)) {
  asyncCase(`${name}, made by the first of two copies, is done though the second was refused`, async () => {
    const one = await openLocked(change);
    await one.press(one.h);
    const { journal, h, press, done, says, path } = await openLocked(change, (call, answer) => (
      call.url === `/app/backup/${change.path}` ? response({ error: 'x', reason_code: 'already_there' }, 409) : answer));
    await press(h);
    assert.ok(path === 'keys/generate' ? h.keyShown() : done(h), says());
    assert.ok(['', one.says()].includes(says()), says());
    assert.strictEqual(journal.sent(path), 1);
  });
}

const SAVED = 'journal.window.backup.copy.offload.messages.saved';
const editTo = async (h, journal, mode) => {
  click(h.destinationEdit);
  typeDestination(h, 's3:host/bucket/new');
  await submit(h.destinationForm);
  journal.mode = mode;
  click(h.switchConfirm);
  await settle();
};
const beginAnother = (h) => { click(h.destinationCancel); click(h.destinationEdit); typeDestination(h, 's3:host/bucket/another'); };

// Three choices about the same media settings, and two about the pause.
const media = (enabled, more = {}) => on({ offload: { enabled, budget_bytes: 50e9, floor_bytes: 10e9, ...more } });
const CHOICES = [
  { paths: { pause: 'pause', resume: 'resume' }, from: () => on(), make: pauses,
    holds: { pause: ({ paused_at }) => paused_at !== null, resume: ({ paused_at }) => paused_at === null } },
  { paths: { 'offload-save': 'offload/config', 'offload-enable': 'offload/enable', 'offload-disable': 'offload/disable' }, from: (first) => media(first !== 'offload-enable'),
    make(url, body, it) {
      it.saved = { ...it.saved, offload: { ...it.saved.offload, ...body, ...(url.endsWith('/config') ? {} : { enabled: url.endsWith('/enable') }) } };
      return it.media();
    },
    holds: { 'offload-save': ({ offload }) => offload.budget_bytes === 64 * 1e9, 'offload-enable': ({ offload }) => offload.enabled, 'offload-disable': ({ offload }) => !offload.enabled } },
];
async function openChoices({ from, make }, first) {
  const journal = backupJournal(from(first), make);
  const h = await openBackup(journal);
  add(h.offloadForm, 'button', { 'data-action': 'offload-disable', 'data-offload-disable': '' });
  add(h.offloadForm, 'p', { 'data-offload-config-status': '' });
  // Turning on saves the limits first where there are any.
  h.choose = async (action) => {
    if (action.startsWith('offload-')) {
      h.root.querySelector('[data-offload-budget-input]').value = action === 'offload-save' ? '64' : '';
      h.root.querySelector('[data-offload-floor-input]').value = action === 'offload-save' ? '10' : '';
    }
    await h.press(action);
  };
  h.offers = (action) => !h.button(action).disabled && !h.button(action).hidden;
  return { journal, h };
}
for (const group of CHOICES) {
  for (const first of Object.keys(group.paths)) {
    for (const second of Object.keys(group.paths)) {
      if (first === second) continue;
      // Turning on is only offered while there are no limits to save on their own.
      if (first !== 'offload-save' || second !== 'offload-enable') asyncCase(`${second}, pressed after ${first} that nobody could confirm, is made`, async () => {
        let pressed = 0;
        for (const landed of [false, true]) {
          const { journal, h } = await openChoices(group, first);
          journal.mode = 'lost';
          await h.choose(first);
          assert.strictEqual(journal.sent(group.paths[first]), 1);
          if (landed) group.make(`/${group.paths[first]}`, first === 'offload-save' ? { budget_bytes: 64 * 1e9 } : null, journal);
          journal.mode = 'ok';
          h.window.SolQuestion.yes = true;
          if (landed) await comeBack(h, journal);
          if (!h.offers(second)) continue;
          pressed += 1;
          await h.choose(second);
          assert.strictEqual(journal.sent(group.paths[second]), 1);
          assert.ok(group.holds[second](journal.saved));
          assert.ok(!busy(h) && !h.root.textContent.includes(messageOf(h, UNCONFIRMED)));
        }
        assert.ok(pressed);
      });

      asyncCase(`${second}, pressed while ${first} is out, is made once that is answered`, async () => {
        const { journal, h } = await openChoices(group, first);
        journal.mode = 'held';
        await h.choose(first);
        assert.strictEqual(journal.sent(group.paths[first]), 1);
        h.button(second).disabled = false;
        await h.choose(second);
        assert.strictEqual(journal.sent(group.paths[second]), 0);
        journal.mode = 'ok';
        journal.answer();
        await settle(40);
        assert.strictEqual(journal.sent(group.paths[second]), 1);
        assert.ok(group.holds[second](journal.saved));
        if (group.paths.resume) assert.strictEqual(h.pausedSection.hidden, second !== 'pause');
        else assert.strictEqual(line('[data-offload-config-status]')(h), messageOf(h, SAVED));
        assert.ok(!busy(h) && h.note() === '');
      });
    }
  }
}

// Turning media off isn't offered until the journal says it is on, and the other
// way round. So the second is pressed after a lock when the first was made and
// its reply is still out, or when another device made the same change.
for (const [first, second] of [['offload-enable', 'offload-disable'], ['offload-disable', 'offload-enable']]) {
  const group = CHOICES[1];
  for (const [by, ends] of [['this one', 'answered'], ['this one', 'out for good'], ['another device', 'landing late'], ['another device', 'refused'], ['another device', 'out for good']]) {
    asyncCase(`${first}, still out over a lock and made by ${by}, then ${second}: not past it, and ${ends}`, async () => {
      const { journal, h } = await openChoices(group, first);
      const make = () => group.make(`/${group.paths[first]}`, null, journal);
      const before = journal.saved;
      journal.mode = 'held';
      await h.choose(first);
      await h.lock();
      if (by === 'another device') { journal.saved = before; make(); }
      journal.mode = 'ok';
      await h.unlock();
      assert.ok(h.offers(second), 'the page shows the journal');
      h.window.SolQuestion.yes = true;
      await h.choose(second);
      assert.strictEqual(journal.sent(group.paths[second]), 0, 'not past the one that is out');
      if (ends === 'out for good') {
        h.advance(31000);
        await settle(40);
        assert.strictEqual(journal.sent(group.paths[second]), 0);
        assert.strictEqual(line('[data-offload-config-status]')(h), h.window.SolWrites.unsettledText('not_sent'));
        assert.ok(!busy(h) && h.offers(second), 'it can be pressed');
      }
      if (ends === 'refused') turnDown(journal);
      else {
        if (by === 'another device') make();
        journal.answer();
      }
      await settle(40);
      if (ends === 'out for good') {
        assert.strictEqual(journal.sent(group.paths[second]), 0, 'nothing goes by itself');
        await h.choose(second);
      }
      assert.strictEqual(journal.sent(group.paths[second]), 1);
      assert.ok(group.holds[second](journal.saved), 'the newer one is what the journal has');
      assert.ok(!busy(h) && !h.offers(second) && h.offers(first), 'and what the page shows');
    });
  }

  asyncCase(`${first}, denied after a lock, then ${second}: not sent, and the page doesn't say it is made`, async () => {
    const { journal, h } = await openChoices(group, first);
    const before = journal.saved;
    journal.mode = 'held';
    await h.choose(first);
    await h.lock();
    journal.saved = before;
    group.make(`/${group.paths[first]}`, null, journal);
    journal.mode = 'ok';
    await h.unlock();
    h.window.SolQuestion.yes = true;
    await h.choose(second);
    journal.reject({ error: 'this device was removed', reason_code: 'pl_revoked' }, 403);
    await settle(40);
    h.advance(31000);
    await settle(40);
    assert.strictEqual(journal.sent(group.paths[second]), 0);
    assert.ok(group.holds[first](journal.saved));
    assert.notStrictEqual(line('[data-offload-config-status]')(h), messageOf(h, SAVED));
  });

  asyncCase(`${first}, still out as another journal answers at this address, then ${second}: that one is asked at once`, async () => {
    const { journal, h } = await openChoices(group, first);
    journal.mode = 'held';
    await h.choose(first);
    await h.lock();
    group.make(`/${group.paths[first]}`, null, journal);
    journal.mode = 'ok';
    h.window.SolWrites.otherJournal();
    await h.unlock();
    await h.choose(second);
    assert.strictEqual(journal.sent(group.paths[second]), 1);
    assert.ok(group.holds[second](journal.saved) && h.offers(first));
    const shown = line('[data-offload-config-status]')(h);
    journal.answer();
    await settle(40);
    assert.ok(h.offers(first) && line('[data-offload-config-status]')(h) === shown, 'the other journal\'s answer tells nothing here');
  });
}

// The later of two choices goes after the first, and doesn't stand for it.
const BUSY = 'journal.window.backup.copy.operation.reason.labels.backup.busy';
const turnDown = (journal) => journal.reject({ error: 'x', reason_code: 'backup_busy' }, 400);
for (const [first, second] of [['offload-disable', 'offload-save'], ['offload-save', 'offload-disable']]) {
  asyncCase(`${first}, turned down or lost while ${second} waits for it, is told by its name`, async () => {
    for (const how of ['refused', 'lost', 'made and lost']) {
      const { journal, h } = await openChoices(CHOICES[1], first);
      h.button(first).textContent = 'what was pressed first';
      const before = journal.saved;
      journal.mode = 'held';
      await h.choose(first);
      if (how !== 'made and lost') journal.saved = before;
      h.button(second).disabled = false;
      await h.choose(second);
      journal.mode = 'ok';
      if (how === 'refused') turnDown(journal);
      else journal.lose();
      await settle(60);
      assert.strictEqual(journal.sent(CHOICES[1].paths[second]), how === 'refused' ? 1 : 0);
      assert.strictEqual(line('[data-offload-config-status]')(h), messageOf(h, how === 'refused' ? SAVED : NOT_SENT));
      assert.deepStrictEqual(h.noticed.map(({ title, message }) => [title, message]), how === 'made and lost' ? []
        : [[messageOf(h, how === 'refused' ? BUSY : UNCONFIRMED), 'what was pressed first']], how);
      assert.ok(!busy(h));
    }
  });
}

asyncCase('other limits after limits stand for the first ones, also when those are turned down', async () => {
  const { journal, h } = await openChoices(CHOICES[1], 'offload-save');
  const before = journal.saved;
  journal.mode = 'held';
  await h.choose('offload-save');
  journal.saved = before;
  h.root.querySelector('[data-offload-budget-input]').value = '80';
  await h.press('offload-save');
  journal.mode = 'ok';
  turnDown(journal);
  await settle(60);
  assert.strictEqual(journal.saved.offload.budget_bytes, 80 * 1e9);
  assert.deepStrictEqual(h.notices, []);
});

asyncCase('turning on, overtaken by other limits while its own are out, is said not to have been sent', async () => {
  const { journal, h } = await openChoices(CHOICES[1], 'offload-enable');
  const limit = h.root.querySelector('[data-offload-budget-input]');
  h.button('offload-enable').textContent = 'what was pressed first';
  limit.value = '64';
  journal.mode = 'held';
  await h.press('offload-enable');
  limit.value = '80';
  h.button('offload-save').disabled = false;
  await h.press('offload-save');
  journal.mode = 'ok';
  journal.answer();
  await settle(60);
  assert.strictEqual(journal.sent('offload/enable'), 0);
  assert.strictEqual(journal.saved.offload.budget_bytes, 80 * 1e9);
  assert.deepStrictEqual(h.noticed.map(({ title, message }) => [title, message]),
    [[messageOf(h, NOT_SENT), 'what was pressed first']]);
});

lockCase('a choice turned down behind the lock while another waits is told once, after the unlock', async () => {
  const { journal, h } = await openChoices(CHOICES[1], 'offload-disable');
  const before = journal.saved;
  journal.mode = 'held';
  await h.choose('offload-disable');
  journal.saved = before;
  await h.choose('offload-save');
  journal.mode = 'ok';
  await h.lock();
  turnDown(journal);
  await settle(40);
  assert.deepStrictEqual(h.notices, []);
  await h.unlock();
  assert.deepStrictEqual(h.notices, [messageOf(h, NOT_SENT)]);
});

asyncCase('a number changed and saved again while the first save is out is the one that is kept', async () => {
  const { journal, h, says } = await openLocked(LOCKED['how long copies stay']);
  journal.mode = 'held';
  await submit(h.retention);
  await submit(h.retention);
  h.daily.value = '30';
  await submit(h.retention);
  assert.deepStrictEqual(journal.posts.map(([, body]) => body.daily), ['14']);
  const first = journal.answer;
  first();
  await settle(40);
  assert.deepStrictEqual(journal.posts.map(([, body]) => body.daily), ['14', '30']);
  assert.ok(says() === '' && busy(h), 'the second is still out');
  journal.answer();
  await settle(40);
  assert.strictEqual(journal.saved.retention.daily, 30);
  assert.ok(h.daily.value === '30' && says() && !busy(h));
});

for (const [name, selector, sent, next] of [
  ['how long copies stay', '[data-retention-field]', '14', '30'],
  ['media limits', '[data-offload-budget-input]', '64', '80'],
]) {
  asyncCase(`${name}: saved is said only while the field holds what was`, async () => {
    for (const when of ['before the answer', 'before a late answer', 'after it']) {
      const { journal, h, press, says } = await openLocked(LOCKED[name]);
      const field = h.root.querySelector(selector);
      const type = () => { field.value = next; field.dispatchEvent(event('input', { bubbles: true })); };
      // Drawn as saved, and then typed.
      h.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
      await settle(40);
      field.value = sent;
      const before = journal.saved;
      journal.mode = when === 'after it' ? 'ok' : 'held';
      await press(h);
      const made = journal.saved;
      if (when === 'before a late answer') {
        journal.saved = before;
        h.advance(61000);
        await settle(40);
        assert.strictEqual(says(), messageOf(h, UNCONFIRMED));
      }
      if (when === 'after it') assert.ok(says());
      type();
      journal.saved = made;
      if (when !== 'after it') journal.answer();
      await settle(40);
      assert.strictEqual(says(), '', when);
      assert.strictEqual(field.value, next);
    }
  });

  asyncCase(`${name}: a number on its way isn't asked about, and one typed since is`, async () => {
    const { journal, h, press } = await openLocked(LOCKED[name]);
    const field = h.root.querySelector(selector);
    h.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
    await settle(40);
    field.value = sent;
    assert.strictEqual(holds(h).blocks(), true);
    journal.refusal = [400, { error: 'no', reason_code: 'invalid_config_value' }];
    await press(h);
    await settle(40);
    assert.strictEqual(holds(h).blocks(), true, 'refused, so it is only here');
    Object.assign(journal, { refusal: null, mode: 'held' });
    await press(h);
    assert.strictEqual(holds(h).blocks(), false, 'it goes on without the page');
    field.value = next;
    assert.strictEqual(holds(h).blocks(), true);
    field.value = sent;
    journal.answer();
    await settle(40);
    assert.strictEqual(holds(h).blocks(), false, 'saved');
  });
}

asyncCase('a second day asked for while the first is out goes after it, and says it was turned down', async () => {
  const journal = backupJournal(on(), (url, body, it) => { it.saved = on({ operation: running('offload_restore', 'restoring') }); });
  const media = journal.media;
  journal.media = () => ({ ...media(), days: ['20260101', '20260102'].map((day) => ({ day, backup_only_bytes: 5e9, backup_only_segments: 2 })) });
  const h = await openBackup(journal);
  add(h.offloadForm, 'p', { 'data-offload-restore-status': '' });
  const [one, two] = h.root.querySelectorAll('[data-action="offload-restore-day"]');
  const said = line('[data-offload-restore-status]');
  journal.mode = 'held';
  click(one);
  click(one);
  await settle();
  click(two);
  await settle();
  const expects = said(h);
  assert.ok(expects);
  journal.refusal = [400, { error: 'x', reason_code: 'backup_busy' }];
  journal.answer();
  await settle(40);
  assert.deepStrictEqual(journal.posts.map(([, body]) => body.day), [one, two].map((day) => day.getAttribute('data-offload-day-value')));
  assert.ok(said(h) && said(h) !== expects);
  assert.ok(shows('restoring')(h) && !busy(h), 'the first is shown as it runs');
  assert.deepStrictEqual(h.notices, []);
});

asyncCase('the first of two days, turned down once the second was pressed, is told by its day', async () => {
  const journal = backupJournal(on(), (url, body, it) => { it.saved = on({ operation: running('offload_restore', 'restoring') }); });
  const media = journal.media;
  journal.media = () => ({ ...media(), days: ['20260101', '20260102'].map((day) => ({ day, backup_only_bytes: 5e9, backup_only_segments: 2 })) });
  const h = await openBackup(journal);
  const [one, two] = h.root.querySelectorAll('[data-action="offload-restore-day"]');
  const [before, name] = [journal.saved, one.getAttribute('aria-label')];
  journal.mode = 'held';
  click(one);
  await settle();
  journal.saved = before;
  click(two);
  await settle();
  journal.mode = 'ok';
  turnDown(journal);
  await settle(60);
  assert.strictEqual(journal.sent('offload/restore'), 2);
  assert.ok(name && name !== two.getAttribute('aria-label'));
  assert.deepStrictEqual(h.noticed.map(({ title, message }) => [title, message]), [[messageOf(h, BUSY), name]]);
  assert.ok(shows('restoring')(h) && !busy(h));
});

asyncCase('a day that another one overtook before it was sent is said not to have been sent', async () => {
  const journal = backupJournal(on(), (url, body, it) => { it.saved = on({ operation: running('offload_restore', 'restoring') }); });
  const media = journal.media;
  journal.media = () => ({ ...media(), days: ['20260101', '20260102'].map((day) => ({ day, backup_only_bytes: 5e9, backup_only_segments: 2 })) });
  const h = await openBackup(journal);
  add(h.offloadForm, 'p', { 'data-offload-restore-status': '' });
  const [one, two] = h.root.querySelectorAll('[data-action="offload-restore-day"]');
  click(one);
  click(two);
  const expects = line('[data-offload-restore-status]')(h);
  await settle(40);
  assert.deepStrictEqual(journal.posts.map(([, body]) => body.day), [two.getAttribute('data-offload-day-value')]);
  assert.deepStrictEqual(h.notices, [messageOf(h, NOT_SENT)]);
  assert.strictEqual(line('[data-offload-restore-status]')(h), expects);
  assert.ok(shows('restoring')(h) && !busy(h));
});

asyncCase('a destination that landed after all is saved when it is pressed again', async () => {
  const journal = backupJournal(on(), movesTo);
  const h = await openBackup(journal);
  await editTo(h, journal, 'lost');
  assert.strictEqual(h.destinationStatus.textContent, messageOf(h, UNCONFIRMED));
  movesTo('', { repository: 's3:host/bucket/new', backend: 's3' }, journal);
  journal.mode = 'ok';
  await submit(h.destinationForm);
  click(h.switchConfirm);
  await settle(40);
  assert.strictEqual(journal.sent('destination'), 1);
  assert.strictEqual(h.panelShown(), 'management');
  assert.strictEqual(line('[data-byo-location-status]')(h), messageOf(h, SAVED));
  assert.strictEqual(line('[data-byo-location-repository]')(h), 's3:host/bucket/new');
});

asyncCase('media turned on while the owner is asked whether to send it again is on, and not sent again', async () => {
  const { journal, h } = await openChoices(CHOICES[1], 'offload-enable');
  journal.mode = 'lost';
  await h.choose('offload-enable');
  assert.strictEqual(line('[data-offload-config-status]')(h), messageOf(h, UNCONFIRMED));
  h.window.SolQuestion.ask = async () => { journal.saved = media(true); return true; };
  journal.mode = 'ok';
  await h.press('offload-enable');
  assert.strictEqual(journal.sent('offload/enable'), 1);
  assert.strictEqual(line('[data-offload-config-status]')(h), messageOf(h, SAVED));
  assert.ok(h.button('offload-enable').hidden);
});

for (const [name, leave, panel] of [
  ['closed', (h) => click(h.destinationCancel), 'management'],
  ['closed and begun again', beginAnother, 'destination'],
]) {
  asyncCase(`a destination refused once its edit is ${name}: told by name, and the page is left alone`, async () => {
    for (const [status, code] of [[400, 'auth_failed'], [400, 'existing_backup'], [502, 'locked']]) {
      const journal = backupJournal(on(), movesTo);
      const h = await openBackup(journal);
      const before = journal.saved;
      await editTo(h, journal, 'held');
      journal.saved = before;
      leave(h);
      const drawn = h.destinationStatus.textContent;
      journal.reject({ error: 'in the journal\'s words', reason_code: code }, status);
      await settle(40);
      assert.strictEqual(h.panelShown(), panel);
      assert.ok(h.existingGate.hidden && h.destinationStatus.textContent === drawn, code);
      assert.strictEqual(h.noticed.length, 1);
      assert.ok(h.noticed[0].title && h.noticed[0].title !== messageOf(h, UNCONFIRMED));
      assert.strictEqual(h.noticed[0].message, 's3:host/bucket/new');
      if (panel === 'destination') assert.strictEqual(h.destinationForm.elements.repository.value, 's3:host/bucket/another');
      assert.ok(!busy(h));
    }
  });
}

asyncCase('what a late answer clears is only what was said of its own press', async () => {
  const journal = backupJournal(on());
  const h = await openBackup(journal);
  journal.mode = 'held';
  await h.press('backup-now');
  h.advance(61000);
  await settle();
  assert.strictEqual(h.note(), messageOf(h, UNCONFIRMED));
  journal.refusal = [409, { error: 'in the journal\'s words' }];
  await h.press('pause');
  assert.strictEqual(h.note(), 'in the journal\'s words');
  journal.answer();
  await settle();
  assert.strictEqual(h.note(), 'in the journal\'s words');
});

asyncCase('bringing days back first leaves a gate that was closed meanwhile, and the focus, alone', async () => {
  const journal = backupJournal(on(), (url, body, it) => { it.saved = on({ operation: running('offload_restore', 'restoring') }); });
  const h = await openBackup(journal);
  await h.press('teardown-open');
  journal.mode = 'held';
  click(h.teardownRestoreFirst);
  await settle();
  click(h.teardownCancel);
  await settle();
  h.budget = h.root.querySelector('[data-offload-budget-input]');
  h.budget.focus();
  let moved = 0;
  h.teardownOpen.focus = () => { moved += 1; };
  journal.answer();
  await settle(40);
  assert.strictEqual(moved, 0);
  assert.ok(h.teardownGate.hidden && shows('restoring')(h));
});

asyncCase('a run the journal can\'t start gives its reason, and goes again without a question', async () => {
  const journal = backupJournal(on());
  const h = await openBackup(journal);
  journal.refusal = [503, { error: 'in the journal\'s words', reason_code: 'backup_unavailable' }];
  await h.press('backup-now');
  assert.strictEqual(h.note(), 'in the journal\'s words');
  journal.refusal = null;
  await h.press('backup-now');
  assert.deepStrictEqual([h.note(), h.window.SolQuestion.asked, journal.sent('backup-now')], ['', 0, 2]);
});

asyncCase('only a reason the destination check gives is a refusal, and not the one of the journal\'s own gate', async () => {
  for (const [code, says] of [['restic_unavailable', false], ['service_busy', true]]) {
    const journal = backupJournal(on(), movesTo);
    const h = await openBackup(journal);
    journal.refusal = [503, { error: 'in the journal\'s words', reason_code: code }];
    await editTo(h, journal, 'ok');
    assert.strictEqual(h.destinationStatus.textContent === messageOf(h, UNCONFIRMED), says, code);
    assert.ok(h.destinationStatus.textContent);
  }
});

asyncCase('a change refused as busy after the page was away is only a maybe', async () => {
  const journal = backupJournal(on());
  const h = await openBackup(journal);
  journal.mode = 'held';
  await h.press('rotate-key-confirm');
  h.hide(true);
  await settle();
  h.hide(false);
  await settle();
  journal.reject({ error: 'x', reason_code: 'backup_busy' }, 400);
  await settle(40);
  assert.strictEqual(h.note(), messageOf(h, UNCONFIRMED));
});

asyncCase('what nobody could confirm is asked about now and then only when it runs on, and only until it is answered', async () => {
  const asked = (h) => h.pendingTimers().includes(15000);
  const unsure = async (action) => {
    const journal = backupJournal(on(), rotates);
    const h = await openBackup(journal);
    journal.mode = 'lost';
    await h.press(action);
    assert.strictEqual(h.note(), messageOf(h, UNCONFIRMED));
    return { journal, h };
  };
  assert.ok(!asked((await unsure('pause')).h), 'a setting is there at the next read');
  const { journal, h } = await unsure('rotate-key-confirm');
  assert.ok(asked(h));
  h.window.SolQuestion.yes = true;
  journal.away = true;
  await h.press('rotate-key-confirm');
  journal.away = false;
  assert.ok(asked(h), 'one that never went changes nothing about it');
  journal.refusal = [409, { error: 'in the journal\'s words' }];
  await h.press('rotate-key-confirm');
  assert.ok(!asked(h));
  assert.strictEqual(h.note(), 'in the journal\'s words');
  const left = (await unsure('rotate-key-confirm')).h;
  left.detach();
  assert.ok(!asked(left));
});

asyncCase('media turned on, found by a return and turned off elsewhere, is turned on again without a question', async () => {
  const { journal, h } = await openChoices(CHOICES[1], 'offload-enable');
  journal.mode = 'lost';
  await h.choose('offload-enable');
  journal.saved = media(true);
  await comeBack(h, journal);
  assert.ok(!h.offers('offload-enable'));
  journal.saved = media(false);
  h.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' });
  await settle(32);
  assert.ok(h.offers('offload-enable'));
  journal.mode = 'ok';
  await h.choose('offload-enable');
  assert.deepStrictEqual([journal.sent('offload/enable'), h.window.SolQuestion.asked], [2, 0]);
});

asyncCase('a day that is being brought back after all is shown, and not asked for twice', async () => {
  const journal = backupJournal(on());
  const { media: files } = journal;
  journal.media = () => ({ ...files(), days: [{ day: '20260101', backup_only_bytes: 5e9, backup_only_segments: 2 }] });
  const h = await openBackup(journal);
  journal.mode = 'lost';
  await h.press('offload-restore-day');
  journal.saved = on({ operation: running('offload_restore', 'restoring') });
  journal.mode = 'ok';
  await h.press('offload-restore-day');
  assert.strictEqual(journal.sent('offload/restore'), 1);
  assert.ok(shows('restoring')(h));
});

asyncCase('a refusal that comes late, once the owner has left, is said where they are', async () => {
  const journal = backupJournal(on());
  const h = await openBackup(journal);
  journal.mode = 'held';
  await h.press('pause');
  h.advance(61000);
  await settle();
  h.detach();
  h.window.beginViewGeneration();
  journal.reject({ error: 'in the journal\'s words' }, 409);
  await settle(40);
  assert.deepStrictEqual(h.notices, ['in the journal\'s words']);
});

asyncCase('settings found saved by a return are no longer typed, so the next ones from elsewhere are shown', async () => {
  const make = away((url, body, it) => {
    it.saved = { ...it.saved, ...(url.endsWith('/config') ? { offload: { ...it.saved.offload, ...body } } : { retention: { daily: Number(body.daily) } }) };
  });
  const journal = backupJournal(on(), make);
  const h = await openBackup(journal);
  const daily = add(h.retention, 'input', { 'data-retention-field': 'daily' });
  const budget = h.root.querySelector('[data-offload-budget-input]');
  await comeBack(h, journal);
  journal.mode = 'made-lost';
  for (const [field, typed, press, elsewhere, then] of [
    [daily, '14', () => submit(h.retention), { retention: { daily: 30 } }, '30'],
    [budget, '64', () => h.press('offload-save'), { offload: { ...journal.saved.offload, budget_bytes: 80e9 } }, '80'],
  ]) {
    field.value = typed;
    await press();
    await comeBack(h, journal);
    assert.strictEqual(field.value, typed);
    journal.saved = { ...journal.saved, ...elsewhere };
    await comeBack(h, journal);
    h.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' });
    await settle(32);
    assert.strictEqual(field.value, then);
  }
});

asyncCase('a pause looked for while its owner leaves is found all the same', async () => {
  const journal = backupJournal(on(), pauses);
  const respond = (call) => {
    const reply = journal.respond(call);
    const { signal } = call.request;
    return signal ? Promise.race([reply, new Promise((resolve, reject) => { signal.addEventListener('abort', () => reject(signal.reason)); })]) : reply;
  };
  const h = await openBackup(journal, { respond });
  journal.mode = 'made-lost';
  journal.slow = true;
  await h.press('pause');
  assert.ok(journal.answerRead);
  h.detach();
  h.window.beginViewGeneration();
  await settle();
  journal.answerRead();
  await settle(40);
  assert.deepStrictEqual(h.notices, []);
});

lockCase('a lock during the read before a change leaves nothing to ask about at the next press', async () => {
  const journal = backupJournal(on(), rotates);
  const h = await openBackup(journal);
  journal.slow = true;
  await h.press('rotate-key-confirm');
  assert.ok(journal.answerRead);
  await h.lock();
  journal.slow = false;
  await h.unlock();
  journal.answerRead();
  await settle(40);
  assert.strictEqual(h.note(), messageOf(h, NOT_SENT));
  assert.strictEqual(journal.sent('recovery-key/rotate'), 0);
  await h.press('rotate-key-confirm');
  assert.strictEqual(h.window.SolQuestion.asked, 0);
  assert.strictEqual(journal.sent('recovery-key/rotate'), 1);
});

lockCase('a key that nobody gives after the unlock leaves no empty panel', async () => {
  const journal = backupJournal(on());
  let silent = false;
  const h = await openBackup(journal, { respond: (call) => (silent && call.url.endsWith('/reveal')
    ? Promise.reject(new TypeError('Failed to fetch')) : journal.respond(call)) });
  await h.press('view-key');
  assert.ok(h.keyShown());
  await h.lock();
  silent = true;
  await h.unlock();
  assert.strictEqual(h.panelShown(), 'management');
});

asyncCase('no key and no password stays with a change that is told from the next one', async () => {
  for (const [name, secret] of [['a key confirmed', 'made up words'], ['a first destination', 'made-up-secret'], ['a destination moved', 'made-up-secret']]) {
    const { journal, h, press, path } = await openLocked(LOCKED[name]);
    const input = h.root.querySelector('[data-confirm-input]');
    if (path === 'confirm') input.value = secret;
    const intents = [];
    const { settle: sendOnce } = h.window.SolWrites;
    h.window.SolWrites.settle = (page, options) => { intents.push(options.intent); return sendOnce(page, options); };
    journal.mode = 'lost';
    await press(h);
    if (name === 'a destination moved') await submit(h.destinationForm);
    await press(h);
    if (path === 'confirm') input.value = 'other words';
    else h.destinationForm.elements.secret_access_key.value = 'another-secret';
    if (name === 'a destination moved') await submit(h.destinationForm);
    await press(h);
    assert.ok(JSON.stringify(journal.posts.find(([url]) => url.endsWith(path))).includes(secret), 'it is sent');
    assert.ok(!intents.some((intent) => intent.includes(secret) || intent.includes(JSON.stringify(secret).slice(1, -1))), 'and not kept');
    assert.strictEqual(intents.length, 3);
    assert.ok(intents[0] === intents[1] && intents[1] !== intents[2], 'and still told from another');
  }
});

for (const [name, leave, stays] of [
  ['while something else is typed', (h) => typeDestination(h, 's3:host/bucket/another'), 's3:host/bucket/another'],
  ['once its edit is closed and begun again', beginAnother, 's3:host/bucket/another'],
]) {
  asyncCase(`a destination saved ${name} is told by name, and what is typed stays`, async () => {
    const journal = backupJournal(on(), movesTo);
    const h = await openBackup(journal);
    await editTo(h, journal, 'held');
    leave(h);
    journal.answer();
    await settle(40);
    assert.strictEqual(h.noticed.length, 1);
    assert.ok(h.noticed[0].title && h.noticed[0].icon !== 'triangle-alert');
    assert.strictEqual(h.noticed[0].message, 's3:host/bucket/new');
    assert.strictEqual(h.panelShown(), 'destination');
    assert.strictEqual(h.destinationForm.elements.repository.value, stays);
    assert.strictEqual(h.destinationForm.elements.secret_access_key.value, 'made-up-secret');
    assert.ok(!busy(h));
  });
}

asyncCase('a key that nobody can say is still the one is taken off the page, with the way to the current one', async () => {
  const { journal, keys, h, blank, current, polls } = await openKeys();
  await h.press('rotate-key-confirm');
  journal.ends();
  await polls(800);
  assert.ok(current());
  journal.copy();
  journal.ends();
  keys.lost = true;
  await comeBack(h, journal);
  assert.ok(blank() && h.panelShown() === 'management' && waits(h));
  keys.lost = false;
  await h.press('view-key');
  assert.ok(current());
});

for (const [name, typedSecret] of [
  ['a key confirmed', (h) => h.root.querySelector('[data-confirm-input]')],
  ['a destination moved', (h) => h.destinationForm.elements.secret_access_key],
]) {
  asyncCase(`${name}: its key or password leaves the form once it is accepted, and not before`, async () => {
    for (const mode of ['ok', 'made-lost', 'lost']) {
      const { journal, h, press, done } = await openLocked(LOCKED[name]);
      const field = typedSecret(h);
      if (name === 'a key confirmed') field.value = 'made up words';
      const typed = field.value;
      assert.ok(typed);
      journal.mode = mode;
      await press(h);
      await settle(40);
      assert.strictEqual(field.value, mode === 'lost' ? typed : '', mode);
      if (mode !== 'lost') assert.ok(done(h), mode);
    }
  });
}

// Until backup is on, the journal wants both credentials with every save.
asyncCase('a first destination can be corrected without its credentials typed again, also after a refused turn-on', async () => {
  const journal = backupJournal(noPlace(), (url, body, it) => {
    if (url.endsWith('/destination')) movesTo(url, body, it);
    else it.saved = { ...it.saved, operation: running('enable', 'setting_up') };
  });
  const h = await openBackup(journal);
  const correct = async (repository) => {
    h.destinationForm.elements.repository.value = repository;
    h.destinationForm.dispatchEvent(event('input', { bubbles: true }));
    await submit(h.destinationForm);
    assert.strictEqual(journal.posts.at(-1)[1].repository, repository);
    assert.strictEqual(journal.posts.at(-1)[1].credentials.secret_access_key, 'made-up-secret');
    assert.ok(!h.enableBackup.disabled);
  };
  typeDestination(h, 's3:host/bucket/new');
  await submit(h.destinationForm);
  await correct('s3:host/bucket/corrected');
  await h.press('enable-backup');
  assert.strictEqual(h.panelShown(), 'management');
  journal.saved = { ...journal.saved, operation: running('enable', 'error') };
  await h.runTimer(800);
  await settle(40);
  assert.strictEqual(h.panelShown(), 'destination');
  await correct('s3:host/bucket/once-more');
});

for (const [name, leave] of [
  ['backup is on', async (h, journal) => {
    journal.saved = { ...journal.saved, enabled: true };
    h.emit({ event: 'stopped', service: 'backup', routine: 'backup:run' });
    await settle(40);
  }],
  ['the form is left', (h) => { add(h.destinationForm, 'button', { 'data-action': 'start' }); return h.press('start'); }],
  ['a lock covers it', (h) => h.lock()],
]) {
  asyncCase(`the accepted credentials of a first destination leave its form once ${name}, and others stay`, async () => {
    for (const other of [false, true]) {
      const { journal, h, press } = await openLocked(LOCKED['a first destination']);
      await press(h);
      const { secret_access_key: secret, repository } = h.destinationForm.elements;
      if (other) secret.value = 'another-made-up';
      await leave(h, journal);
      assert.strictEqual(secret.value, other ? 'another-made-up' : '');
      assert.strictEqual(repository.value, 's3:host/bucket/new');
    }
  });
}

asyncCase('a first destination saved while another is typed: only the line that names the saved one says so', async () => {
  const { journal, h, press } = await openLocked(LOCKED['a first destination']);
  journal.mode = 'held';
  await press(h);
  typeDestination(h, 's3:host/bucket/another');
  journal.answer();
  await settle(40);
  assert.strictEqual(h.destinationStatus.textContent, '');
  assert.strictEqual(line('[data-destination-in-use-repository]')(h), 's3:host/bucket/new');
  assert.ok(h.enableBackup.disabled, 'what is typed has to be saved first');
  assert.strictEqual(h.destinationForm.elements.secret_access_key.value, 'made-up-secret');
});

// The browser sent the first step twice, and the refusal of the second copy is
// checked against the status, which a lock can cut in two.
for (const [name, { from, path, next, make, start, says }] of [
  ['limits saved on the way to turning media on', {
    from: () => media(false), path: 'offload/config', next: 'offload/enable',
    make(url, body, it) { it.saved = { ...it.saved, offload: { ...it.saved.offload, ...body } }; },
    async start(h) {
      add(h.offloadForm, 'p', { 'data-offload-config-status': '' });
      h.root.querySelector('[data-offload-budget-input]').value = '64';
      return () => h.press('offload-enable');
    },
    says: (h) => line('[data-offload-config-status]')(h) === messageOf(h, NOT_SENT) && h.offers('offload-enable'),
  }],
  ['a key confirmed on the way to turning on', {
    from: () => ({ ...on({ recovery_key_confirmed: false }), enabled: false }), path: 'confirm', next: 'enable',
    make(url, body, it) { it.saved = { ...it.saved, recovery_key_confirmed: true }; },
    async start(h) { await toConfirm(h); return () => submit(h.confirmForm); },
    says: (h) => h.panelShown() === 'destination' && !h.enableBackup.disabled,
  }],
]) {
  lockCase(`${name}: after a lock the next step takes a press`, async () => {
    const journal = backupJournal(from(), make);
    const h = await openBackup(journal, { respond: (call) => {
      const answer = journal.respond(call);
      if (call.url !== `/app/backup/${path}`) return answer;
      journal.slow = true;
      return response({ error: 'x', reason_code: 'already_there' }, 409);
    } });
    h.offers = (action) => !h.button(action).disabled && !h.button(action).hidden;
    const press = await start(h);
    await press();
    assert.ok(journal.answerRead && journal.sent(path) === 1, 'the status is asked');
    journal.slow = false;
    await h.lock();
    await h.unlock();
    journal.answerRead();
    await settle(40);
    assert.strictEqual(journal.sent(next), 0);
    assert.ok(says(h) && !busy(h));
  });
}

const wayOut = (harness) => harness.root.querySelector('[data-backup-way-out]');
const failedTry = (extra = {}) => ({ ...status(), enabled: true, answer: 'try_failed', next: { reason: 'timeout', step: 'wait', guidance: null },
  last_backup: { status: 'error', time: nowSeconds() - 60, error_reason: 'timeout', error_text: 'said by the tool', ...extra } });
const badCheck = (extra = {}) => ({ status: 'error', time: nowSeconds() - 120, reason: 'integrity_failed', error_text: 'found by the check', ...extra });
// Each element of the block, by what it is, and what it says.
const blockParts = (block) => (block.hidden ? [] : block.children.map((child) => child.tagName === 'DETAILS'
  ? child.children.slice(1).map((line) => `${line.tagName} ${line.textContent}`)
  : child.children.length ? child.children.map((action) => action.tagName) : child.textContent));

asyncCase('the way out gives the reason and the step, then help, then the error', async () => {
  const harness = createHarness({ ids: true, statusQueue: [failedTry()] });
  await ready(harness);
  assert.deepStrictEqual(blockParts(wayOut(harness)), [
    'status.window.explanation.it.ran.out.of.time status.step.wait', ['A', 'A'],
    ['P status.fact.latest.attempt: timeout', 'PRE said by the tool'],
  ]);
  const said = wayOut(harness).querySelector('pre');
  assert.deepStrictEqual([said.getAttribute('dir'), said.getAttribute('lang')], ['ltr', 'en']);
  assert.ok(!wayOut(harness).querySelector('details').open);
});

asyncCase('the failing-backup guide link appears only on failed backup attempts and takeover', async () => {
  const guideUrl = 'https://support.solstone.app/kb/when-encrypted-backup-keeps-failing';
  const eligible = [
    ['needs_owner', { ...failedTry({ error_reason: 'auth_failed' }), answer: 'needs_owner', next: { reason: 'auth_failed', step: 'key_is_kept', guidance: null } }],
    ['failing_for_a_while', { ...failedTry(), answer: 'failing_for_a_while', next: { reason: 'timeout', step: 'stay_online', guidance: null } }],
    ['try_failed', failedTry()],
    ['try_failed_somewhere', { ...failedTry(), answer: 'try_failed_somewhere' }],
    ['partly_copied', { ...status(), enabled: true, answer: 'partly_copied', next: { reason: 'incomplete', step: 'wait', guidance: null },
      last_backup: { status: 'ok', time: nowSeconds() - 60, snapshot_id: 'copy-a', error_reason: 'incomplete' } }],
    ['taken_over', { ...status(), enabled: false, answer: 'taken_over', next: { reason: null, step: 'moved_computer', guidance: null },
      last_backup: { status: 'cleared_superseded', time: nowSeconds() - 60, error_reason: 'binding_superseded' } }],
  ];
  for (const [label, payload] of eligible) {
    for (const reporting of [true, false]) {
      const harness = createHarness({ ids: true, statusQueue: [payload] });
      if (reporting) harness.window.convey = { reportError() {} };
      else harness.window.CONVEY_SETTINGS = { reportingEnabled: false };
      await ready(harness);
      const article = wayOut(harness).querySelector('.backup-way-out-article');
      const help = wayOut(harness).querySelector('.backup-way-out-help');
      assert.ok(article && help, `${label} reporting=${reporting}`);
      assert.strictEqual(article.tagName, 'A', label);
      assert.strictEqual(article.href, guideUrl, label);
      assert.strictEqual(article.target, '_blank', label);
      assert.strictEqual(article.rel, 'noopener noreferrer', label);
      assert.strictEqual(article.hasAttribute('data-solstone-outside'), true, label);
      assert.strictEqual(article.textContent, 'status.link.failing.guide', label);
      assert.strictEqual(help.tagName, reporting ? 'BUTTON' : 'A', label);
      assert.deepStrictEqual([...article.parentElement.children], [article, help], label);
    }
  }

  const excluded = [
    ['check_failed damage with failed attempt', { ...failedTry(), answer: 'check_failed', last_verification: badCheck(),
      next: { reason: null, step: 'leave_damaged', guidance: null } }],
    ['check_failed unexplained', { ...finishedBackup(600), answer: 'check_failed', last_verification: badCheck({ proven: false }),
      next: { reason: null, step: 'check_not_explained', guidance: null } }],
    ['check_failed auth', { ...finishedBackup(600), answer: 'check_failed', last_verification: badCheck({ reason: 'auth_failed' }),
      next: { reason: 'auth_failed', step: 'key_is_kept', guidance: null } }],
    ['check_failed replaced', { ...finishedBackup(600), answer: 'check_failed', last_verification: badCheck(),
      next: { reason: null, step: 'leave_replaced_storage', guidance: null } }],
    ['check_overdue', { ...finishedBackup(600), answer: 'check_overdue', next: { reason: null, step: 'check_cannot_finish', guidance: null } }],
    ['cannot_tell', { ...status(), enabled: true, answer: 'cannot_tell', next: { reason: null, step: 'wait', guidance: null },
      last_backup: { status: 'later' } }],
    ['failed operation without next', { ...finishedBackup(600), next: null,
      operation: { kind: 'rotate', phase: 'error', reason_code: 'failed', standing: 'trouble' } }],
    ['off', { ...failedTry(), enabled: false, answer: 'off', next: null }],
    ['paused', { ...failedTry(), answer: 'paused', next: null, paused_at: nowSeconds() - 60 }],
    ['earlier_setup', { ...failedTry(), answer: 'earlier_setup', next: null }],
    ['never_ran', { ...status(), enabled: true, answer: 'never_ran', next: null }],
    ['working', finishedBackup(600)],
  ];
  for (const [label, payload] of excluded) {
    const harness = createHarness({ ids: true, statusQueue: [payload] });
    await ready(harness);
    assert.strictEqual(wayOut(harness).querySelector('.backup-way-out-article'), null, label);
  }
  const unreadable = createHarness({ respond: (call) => (call.url === '/app/backup/status' ? response({}, 500) : undefined) });
  await ready(unreadable);
  assert.strictEqual(wayOut(unreadable).querySelector('.backup-way-out-article'), null, 'HTTP 500');
  assert.ok(wayOut(unreadable).querySelector('.backup-way-out-help'));
});

asyncCase('focus on the failing-backup guide link persists across updates and falls back to summary on removal', async () => {
  const harness = createHarness({ realtime: true, statusQueue: [
    failedTry(),
    failedTry({ error_text: 'said later' }),
    { ...failedTry(), answer: 'check_failed', last_verification: badCheck(),
      next: { reason: null, step: 'leave_damaged', guidance: null } },
  ] });
  await ready(harness);
  const article = wayOut(harness).querySelector('.backup-way-out-article');
  article.focus();
  const read = async () => { harness.connection(false); harness.connection(true); await settle(32); };
  await read();
  const updated = wayOut(harness).querySelector('.backup-way-out-article');
  assert.ok(updated && updated !== article);
  assert.strictEqual(harness.document.activeElement, updated);
  await read();
  assert.strictEqual(wayOut(harness).querySelector('.backup-way-out-article'), null);
  assert.strictEqual(harness.document.activeElement, harness.root.querySelector('[data-backup-summary]'));
});

asyncCase('the way out is there only when something is wrong, and the error whenever something failed', async () => {
  const last = (failed) => failed.map((line) => line.replace(/^\w+ /, ''));
  const read = async (payload) => {
    const harness = createHarness({ ids: true, statusQueue: [payload] });
    await ready(harness);
    return blockParts(wayOut(harness));
  };
  assert.deepStrictEqual(await read(finishedBackup(600)), []);
  assert.deepStrictEqual(await read({ ...status(), enabled: true, answer: 'never_ran', next: null }), []);
  for (const answer of ['paused', 'off', 'earlier_setup']) {
    const [details, ...rest] = await read({ ...failedTry(), answer, next: null, enabled: answer !== 'off' });
    assert.deepStrictEqual([last(details), rest], [['status.fact.latest.attempt: timeout', 'said by the tool'], []], answer);
  }
  // Damage gives the step, and both errors are there.
  assert.deepStrictEqual(await read({ ...failedTry(), answer: 'check_failed', last_verification: badCheck(),
    next: { reason: null, step: 'leave_damaged', guidance: null } }), ['status.step.leave.damaged', ['A'], [
    'P status.fact.latest.attempt: timeout', 'PRE said by the tool', 'P status.fact.last.check: integrity_failed', 'PRE found by the check']]);
  // An older version called any failed check damage.
  assert.deepStrictEqual((await read({ ...finishedBackup(600), answer: 'check_failed',
    last_verification: badCheck({ proven: false, error_text: undefined }),
    next: { reason: null, step: 'check_not_explained', guidance: null } })).at(-1), ['P status.fact.last.check', 'P status.no.message']);
  // Our own words are all there is to say.
  assert.deepStrictEqual((await read({ ...failedTry({ error_reason: 'hosted_entitlement_inactive', error_text: undefined }),
    answer: 'needs_owner', next: { reason: 'hosted_entitlement_inactive', step: 'turn_on_in_portal', guidance: null } })).at(-1),
  ['P status.fact.latest.attempt: hosted_entitlement_inactive']);
  const stopped = async (operation) => (await read({ ...finishedBackup(600),
    operation: { kind: 'teardown', phase: 'error', standing: 'trouble', ...operation } })).at(-1);
  assert.deepStrictEqual(await stopped({ reason_code: 'backup_only_held' }), ['P status.fact.operation: backup_only_held']);
  // What changed since the look, and why it couldn't look.
  assert.deepStrictEqual(await stopped({ reason_code: 'backup_changed', error_text: 'backup: 2 copies' }),
    ['P status.fact.operation: backup_changed', 'PRE backup: 2 copies']);
  assert.deepStrictEqual(await stopped({ reason_code: 'backup_unread', detail: 'timeout' }),
    ['P status.fact.operation: backup_unread, timeout', 'P status.no.message']);
  // A partial copy is the latest attempt and the last copy, and is said once.
  const partial = { status: 'ok', time: nowSeconds() - 60, snapshot_id: 'copy-a', error_reason: 'incomplete', error_text: 'one file' };
  assert.deepStrictEqual((await read({ ...status(), enabled: true, answer: 'partly_copied', last_backup: { ...partial, last_success: partial },
    next: { reason: 'incomplete', step: 'wait', guidance: null } })).at(-1), ['P status.fact.latest.attempt: incomplete', 'PRE one file']);
  // A tool that is missing has its own sentence.
  assert.strictEqual((await read({ ...failedTry(), next: { reason: 'restic_unavailable', step: null, guidance: 'reinstall it' } }))[0],
    'status.window.explanation.encrypted.backup.can.t.run.on reinstall it');
});

asyncCase('the same result leaves the way out in place, and a new one keeps the details open', async () => {
  const again = failedTry();
  const harness = createHarness({ realtime: true, statusQueue: [again, again, failedTry({ error_text: 'said later' })] });
  await ready(harness);
  const drawn = [...wayOut(harness).children];
  drawn.at(-1).open = true;
  drawn.at(-1).querySelector('summary').focus();
  const read = async () => { harness.connection(false); harness.connection(true); await settle(32); };
  await read();
  assert.ok(wayOut(harness).children.every((child, index) => child === drawn[index]));
  await read();
  const details = wayOut(harness).querySelector('details');
  assert.ok(details !== drawn.at(-1) && details.open && details.querySelector('pre').textContent === 'said later');
  assert.strictEqual(harness.document.activeElement, details.querySelector('summary'));
});

asyncCase('a bring-back that passed over files says how many and what to do, while it is shown and after a restart', async () => {
  const said = '20260101/_default/110000_001/audio.flac: Fatal: unable to load the data\n(+3)';
  const six = "6 files couldn't be read from your backup.";
  const catalog = createHarness();
  const english = (id) => messageOf(catalog, id);
  const step = english('journal.window.backup.offload.restore.unreadable.step');
  const held = english('journal.window.backup.copy.offload.restore.reason.labels.restore.held');
  const older = english('journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed');
  const again = english('journal.window.backup.offload.restore.step.again');
  const shown = (block) => [...block.querySelector('details').children].slice(1).map((line) => line.textContent);
  const file = (name, reason) => ({ day: '20260101', stream: '_default', segment: '110000_001', name, reason,
    disposition: 'unattempted', files_restored: 0, bytes_restored: 0, evidence: { hold: {} } });
  const report = (reason, count) => ({ reason, files_unreadable: count, files_restored: 5, bytes_restored: 2000000,
    files: [file('a.flac', 'file_unreadable'), file('b.flac', 'restore_held')] });
  const bringBack = (reason, count) => ({ kind: 'offload_restore', phase: 'degraded', standing: 'trouble',
    reason_code: reason, error_text: said, report: report(reason, count) });
  const at = async (operation, last) => {
    const harness = createHarness({ respond(call) {
      if (call.url === '/app/backup/status') return response({ ...finishedBackup(600), next: null, operation });
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: { enabled: true }, days: [], last_restore: last });
    } });
    const errors = [];
    harness.window.logError = (error) => errors.push(error);
    await ready(harness);
    assert.deepStrictEqual(errors, []);
    return harness.root;
  };

  for (const [reason, count, heading, line] of [
    ['file_unreadable', 6, "couldn't restore everything", `${six} ${step}`],
    ['restore_held', 6, "couldn't restore everything", `${held} ${six} ${step}`],
    ['legacy_read_failed', 6, "couldn't restore everything", `${older} ${step}`],
    ['restore_held', 0, "couldn't restore everything", `${held} ${again}`],
  ]) {
    const root = await at(bringBack(reason, count), null);
    assert.deepStrictEqual([root.querySelector('[data-operation-phase]').textContent, root.querySelector('[data-operation-error]').textContent], [heading, line]);
    const way = root.querySelector('[data-backup-way-out]');
    assert.strictEqual(shown(way).at(-1), said);
    assert.ok(way.querySelector('.backup-way-out-help'));
    const rows = [...root.querySelector('[data-operation-restore-files]').children].map((row) => row.textContent);
    assert.strictEqual(rows[0], "20260101/_default/110000_001/a.flac · couldn't be read from your backup");
    assert.ok(rows[1].includes('files restored: 0'));
  }
  const running = await at({ ...bringBack(null, 6), phase: 'restoring', standing: 'running' }, null);
  assert.ok(!running.querySelector('[data-operation-error]').textContent.includes(step), 'still at it');

  let last = { status: 'degraded', time: 1770000000, reason: 'file_unreadable', error_text: said,
    files_unreadable: 6, files_restored: 5, bytes_restored: 2000000 };
  const line = (root) => root.querySelector('[data-offload-last-restore]').textContent;
  const why = (root) => root.querySelector('[data-offload-last-restore-why]');
  // Said once while the page still shows it at the top, and the next one isn't it.
  const top = await at(bringBack('file_unreadable', 6), last);
  const { render, cardinalQuantity } = createHarness().window.JournalI18n;
  const effects = render('journal.window.backup.offload.restore.effects',
    [['files', '5'], ['files_quantity', cardinalQuantity(5)], ['size', '2 MB']]);
  assert.ok(line(top).endsWith(`${effects} · ${six}`), line(top));
  assert.ok(why(top).hidden && why(top).children.length === 0);
  assert.ok(!why(await at({ ...bringBack('file_unreadable', 6), error_text: 'another one' }, last)).hidden);

  const payload = { ...finishedBackup(600), next: null };
  const later = createHarness({ realtime: true, respond(call) {
    if (call.url === '/app/backup/status') return response(payload);
    if (call.url === '/app/backup/offload/status') return response({ success: true, offload: { enabled: true }, days: [], last_restore: last });
  } });
  await ready(later);
  const block = why(later.root);
  const details = block.querySelector('details');
  assert.ok(!block.hidden && !details.open);
  assert.strictEqual(block.children[0].textContent, step);
  assert.ok(block.children[1].classList.contains('backup-way-out-help'));
  assert.strictEqual(block.children[2], details);
  assert.deepStrictEqual(shown(block), ['file_unreadable', said]);
  const read = async () => { later.emit({ event: 'stopped', service: 'backup', routine: 'backup:offload' }); await settle(32); };
  await read();
  assert.strictEqual(block.querySelector('details'), details, 'the same result is not drawn again');
  last = { ...last, error_text: null };
  await read();
  assert.ok(!block.hidden && block.children[0].textContent === step, 'the step stands without a message');
  last = { ...last, reason: 'restore_held', error_text: said, files_unreadable: undefined };
  await read();
  assert.ok(line(later.root).endsWith(held) && block.children[0].textContent === again, 'nothing was passed over');
  last = { ...last, reason: 'nothing_to_restore', status: 'no_op', error_text: null };
  await read();
  assert.ok(block.hidden, 'nothing went wrong');
  last = { status: 'ok', time: 1770000600, reason: null };
  await read();
  assert.ok(block.hidden && block.children.length === 0);
});

asyncCase('each reason a restore of media stops for has words, and a step that fits it', async () => {
  const labels = 'journal.window.backup.copy.offload.restore.reason.labels.';
  const steps = {
    again: ['failed', 'file_unreadable', 'restore_held', 'stream_marker_failed', 'something_new'],
    conflict: ['restore_conflict'],
    keep: ['archive_unbound', 'auth_failed', 'ledger_degraded', 'legacy_read_failed', 'legacy_review_held',
      'legacy_verification_failed', 'missing_file_after_restore', 'repo_missing', 'segment_identity', 'segment_missing', 'verification_failed'],
    online: ['destination_admission_failed', 'timeout'],
    help: ['backup_not_ready', 'rclone_unavailable', 'restic_unavailable'],
    none: ['locked', 'restore_not_published'],
    portal: ['hosted_entitlement_inactive'],
    space: ['insufficient_free_space'],
  };
  for (const [step, reasons] of Object.entries(steps)) {
    for (const reason of reasons) {
      const said = `what the tool said about ${reason}`;
      const harness = createHarness({ respond(call) {
        if (call.url === '/app/backup/status') return response({ ...finishedBackup(600), next: null });
        if (call.url === '/app/backup/offload/status') return response({ success: true, offload: { enabled: true }, days: [],
          last_restore: { status: 'error', time: 1770000000, reason, error_text: said, files_restored: 0, bytes_restored: 0 } });
      } });
      await ready(harness);
      const line = harness.root.querySelector('[data-offload-last-restore]').textContent;
      const block = harness.root.querySelector('[data-offload-last-restore-why]');
      const label = ['something_new', 'stream_marker_failed'].includes(reason) ? 'failed' : reason.replaceAll('_', '.');
      if (!['file_unreadable', 'rclone_unavailable', 'restic_unavailable'].includes(reason)) {
        assert.ok(line.endsWith(messageOf(harness, labels + label)), `${reason}: ${line}`);
      }
      assert.ok(!line.includes(reason), 'a code is never what the owner reads');
      const wanted = { none: '', help: messageOf(harness, 'journal.window.backup.status.step.get.help') }[step]
        ?? messageOf(harness, `journal.window.backup.offload.restore.step.${step}`);
      assert.strictEqual(block.children[0].textContent, wanted, reason);
      assert.strictEqual(block.children[0].hidden, wanted === '');
      assert.strictEqual(block.querySelector('pre').textContent, said);
    }
  }
});

asyncCase('a restore of media asks for a restart only while the journal is still held', async () => {
  const shown = async (operation) => {
    const harness = createHarness({ respond(call) {
      if (call.url === '/app/backup/status') return response({ ...finishedBackup(600), next: null, operation: { kind: 'offload_restore', ...operation } });
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: { enabled: true }, days: [], last_restore: null });
    } });
    await ready(harness);
    const step = (name) => messageOf(harness, `journal.window.backup.offload.restore.step.${name}`);
    return [harness.root.querySelector('[data-operation-error]').textContent, step];
  };
  const ended = { phase: 'error', standing: 'trouble', reason_code: 'failed' };
  const running = { phase: 'restoring', standing: 'running', reason_code: 'failed' };
  for (const [operation, wanted] of [
    [ended, 'again'],
    [{ ...ended, reason_code: 'insufficient_free_space' }, 'space'],
    [{ ...ended, journal_held: true }, 'restart'],
    [{ ...running, journal_held: true }, 'restart'],
    [{ ...running, reason_code: 'timeout', journal_held: true }, 'restart'],
    // These don't end in trying again.
    [{ ...ended, reason_code: 'verification_failed', journal_held: true }, 'keep'],
    [{ ...ended, reason_code: 'restore_conflict', journal_held: true }, 'conflict'],
  ]) {
    const [line, step] = await shown(operation);
    assert.ok(line.endsWith(step(wanted)), `${JSON.stringify(operation)}: ${line}`);
  }
});

asyncCase('a restore of the whole journal never gets the words of bringing media back', async () => {
  const at = async (last) => {
    const harness = createHarness({ respond(call) {
      if (call.url === '/app/backup/status') return response({ ...finishedBackup(600), next: null });
      if (call.url === '/app/backup/offload/status') return response({ success: true, offload: { enabled: true }, days: [],
        last_restore: { scope: 'journal', time: 1770000000, ...last } });
    } });
    await ready(harness);
    return [harness, harness.root.querySelector('[data-offload-last-restore]').textContent,
      harness.root.querySelector('[data-offload-last-restore-why]')];
  };
  // These end after the journal came back. Media can have the same code for another thing.
  for (const reason of ['notice_history_not_rebound', 'restore_summary_missing', 'failed', 'insufficient_free_space']) {
    const [harness, line, block] = await at({ status: 'degraded', reason });
    const media = ['failed', 'insufficient.free.space'].map((name) => messageOf(harness, `journal.window.backup.copy.offload.restore.reason.labels.${name}`));
    assert.ok(!media.some((words) => line.includes(words)), `${reason}: ${line}`);
    assert.strictEqual(block.children[0].textContent, messageOf(harness, 'journal.window.backup.status.step.get.help'));
    assert.ok(allText(block).includes(reason), 'the details have the code');
  }
  const [, , fine] = await at({ status: 'ok', reason: null });
  assert.ok(fine.hidden);
});

asyncCase('what a restore of the journal left open is told until it changes or the owner hides it', async () => {
  const paths = ['health/offload/20260101__default__110000_001.tmp-offload-0a.wedged-1/audio.flac', 'health/offload/b/two.webm'];
  const why = '20260101: 3 (no record says)';
  let payload = { ...finishedBackup(600), next: null, set_aside: { count: 2, files: paths },
    last_restore: { status: 'ok', files_untold: { time: 1770000000, files: 3, error_text: why } } };
  const kept = new Map();
  const localStorage = { getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => kept.set(key, String(value)) };
  const reports = [];
  const at = async (hash = '') => {
    const harness = createHarness({ realtime: true, hash, respond(call) {
      if (call.url === '/app/backup/status') return response(payload);
    }, localStorage });
    harness.window.convey = { reportError: (context) => reports.push(context) };
    await ready(harness);
    return harness;
  };
  const harness = await at();
  const block = harness.root.querySelector('[data-backup-restored]');
  const said = (name, count) => harness.window.JournalI18n.render(`journal.window.backup.restored.${name}`,
    [['files_quantity', harness.window.JournalI18n.cardinalQuantity(count)], ['files', String(count)]].slice(0, name.includes('.') ? 1 : 2));
  const lines = () => block.children.filter((child) => child.tagName === 'P').map((child) => child.textContent);
  assert.ok(!block.hidden);
  assert.deepStrictEqual(lines(), [`${said('aside', 2)} ${said('aside.stored', 2)} ${said('aside.step', 2)}`, said('untold', 3)]);
  assert.deepStrictEqual([...block.querySelectorAll('pre')].map((pre) => pre.textContent), [paths.join('\n'), why]);
  click(block.querySelector('.backup-way-out-help'));
  assert.strictEqual(reports.length, 1);
  assert.ok(!paths.some((name) => JSON.stringify(reports).includes(name)), 'no path leaves with the report');

  const details = block.querySelector('details');
  const read = async () => { harness.connection(false); harness.connection(true); await settle(32); };
  await read();
  assert.strictEqual(block.querySelector('details'), details, 'the same news is not drawn again');
  const hide = () => click(block.querySelector('[data-restored-hide]'));
  hide();
  assert.ok(block.hidden && block.children.length === 0);
  assert.ok(!paths.some((name) => [...kept.values()].join().includes(name)), 'no path stays in the browser');
  await read();
  assert.ok(block.hidden, 'hidden stays hidden');
  assert.ok((await at()).root.querySelector('[data-backup-restored]').hidden, 'and after the page is opened again');
  assert.ok(!(await at('#restored')).root.querySelector('[data-backup-restored]').hidden, 'a link to them shows them');

  payload = { ...payload, set_aside: { count: 0, files: [] },
    last_restore: { status: 'ok', files_untold: { time: 1770000900, files: 0, error_text: 'no list' } } };
  await read();
  assert.deepStrictEqual(lines(), [messageOf(harness, 'journal.window.backup.restored.untold.unknown')], 'a later restore is news again');
  payload = { ...payload, set_aside: { count: 1, files: [paths[0]] }, last_restore: { status: 'ok' }, enabled: false, mode: null, last_backup: {}, answer: undefined };
  await read();
  assert.deepStrictEqual(lines(), [`${said('aside', 1)} ${said('aside.step', 1)}`], 'without a backup there is no storage to name');
  payload = { ...payload, set_aside: null };
  await read();
  assert.ok(block.hidden);
});

asyncCase('get help opens the report with the error the summary is about, or the support site', async () => {
  const markup = '<img src=x onerror=evil()>';
  const harness = createHarness({ statusQueue: [failedTry({ error_text: markup })] });
  const reports = [];
  harness.window.convey = { reportError: (context) => reports.push(context) };
  await ready(harness);
  assert.strictEqual(wayOut(harness).querySelector('pre').textContent, markup);
  assert.strictEqual(wayOut(harness).querySelectorAll('img').length, 0);
  const help = wayOut(harness).querySelector('.backup-way-out-help');
  assert.strictEqual(help.tagName, 'BUTTON');
  click(help);
  assert.deepStrictEqual(reports.map(({ app, apiError }) => [app, apiError.reasonCode, apiError.message]), [['backup', 'timeout', markup]]);

  const unsent = createHarness({ statusQueue: [failedTry()] });
  unsent.window.convey = harness.window.convey;
  unsent.window.CONVEY_SETTINGS = { reportingEnabled: false };
  await ready(unsent);
  const link = wayOut(unsent).querySelector('.backup-way-out-help');
  assert.deepStrictEqual([link.tagName, link.href], ['A', 'https://support.solstone.app/']);
});

asyncCase('an action that failed has the way out under its own line, unless a backup is in trouble too', async () => {
  const action = { kind: 'rotate', phase: 'error', reason_code: 'failed', standing: 'trouble' };
  const place = async (payload) => {
    const harness = createHarness({ statusQueue: [payload] });
    await ready(harness);
    const siblings = harness.root.children;
    return siblings[siblings.indexOf(wayOut(harness)) - 1];
  };
  assert.ok((await place({ ...finishedBackup(600), next: null, operation: action })).hasAttribute('data-operation-banner'));
  assert.ok((await place({ ...failedTry(), operation: action })).hasAttribute('data-backup-summary'));
});

asyncCase('a status that cannot be read says how it failed and never what came back', async () => {
  const garbled = (code) => ({ ...response({}, code), text: () => Promise.resolve('SECRET at /made-up/journal.json') });
  for (const [answer, says] of [
    [() => Promise.reject(new TypeError('refused')), 'no answer'],
    [() => garbled(500), 'HTTP 500'],
    [() => garbled(200), 'HTTP 200, not a backup status'],
    [() => response({ success: true, enabled: true }), 'HTTP 200, not a backup status'],
  ]) {
    const harness = createHarness({ respond: (call) => (call.url === '/app/backup/status' ? answer() : undefined) });
    const reports = [];
    harness.window.convey = { reportError: (context) => reports.push(context) };
    await ready(harness);
    assert.strictEqual(wayOut(harness).querySelector('pre').textContent, `/app/backup/status: ${says}`);
    click(wayOut(harness).querySelector('.backup-way-out-help'));
    assert.strictEqual(reports[0].apiError.message, `/app/backup/status: ${says}`);
    assert.ok(!allText(wayOut(harness)).includes('SECRET') && !JSON.stringify(reports).includes('SECRET'));
  }
});

// The help and details under a line that says what went wrong, or null.
const refusalUnder = (line) => {
  const block = line?.nextElementSibling;
  return block?.hasAttribute('data-refusal') ? blockParts(block) : null;
};

asyncCase('storage that refused its credentials has help and the error under the form, until it works', async () => {
  const answers = [
    [200, { ...setUp(), destination_status: { saved: false, reason_code: 'credentials_refused', error_text: 'said by storage' } }],
    [400, { reason_code: 'repository_unsupported', error: 'the server\'s sentence' }],
    [400, { reason_code: 'access', error_text: 'Access Denied' }],
    [200, { ...setUp(), destination_status: { saved: true, reason_code: 'repo_missing' } }],
  ];
  const harness = createHarness({ ids: true, respond(call) {
    if (call.url === '/app/backup/status') return response(setUp());
    if (call.url !== '/app/backup/destination') return undefined;
    const [code, body] = answers.shift();
    return response(body, code);
  } });
  await ready(harness);
  const line = harness.root.querySelector('[data-destination-status]');
  const seen = [];
  for (const place of ['one', 'two', 'three', 'four']) {
    typeDestination(harness, `s3:host/bucket/${place}`);
    await submit(harness.destinationForm);
    seen.push([line.textContent.replace('copy.destination.', ''), refusalUnder(line)?.at(-1) ?? null]);
  }
  assert.deepStrictEqual(seen, [
    ['edit.refusals.auth.failed', ['PRE said by storage']],
    ['copy.operation.reason.labels.repository.unsupported', null],
    ['reason.labels.access', ['PRE Access Denied']],
    ['reason.labels.repo.missing', null],
  ]);
  assert.strictEqual(harness.root.querySelectorAll('[data-refusal]').length, 0);
});

asyncCase('a key change that failed says which key the owner needs', async () => {
  const words = async (reason, changing, { left = 'recovery_key_unchanged', confirmed = true, mode = 'byo' } = {}) => {
    const harness = createHarness({ ids: true, statusQueue: [{ ...finishedBackup(600), next: null, mode, recovery_key_revocation_unresolved: changing,
      recovery_key_confirmed: confirmed,
      operation: { kind: 'rotate', phase: 'error', reason_code: reason, detail: left, standing: 'trouble', error_text: 'the step that failed' } }] });
    await ready(harness);
    assert.ok(JSON.stringify(blockParts(wayOut(harness))).includes('PRE the step that failed'));
    return harness.root.querySelector('[data-operation-error]').textContent
      .replaceAll('copy.management.rotate.failed.', '').replaceAll('copy.operation.reason.labels.', '');
  };
  assert.strictEqual(await words('failed', false), 'unchanged');
  assert.strictEqual(await words('failed', true), 'changing');
  assert.strictEqual(await words('timeout', false), 'timeout unchanged');
  assert.strictEqual(await words('timeout', true), 'timeout changing');
  // The old key is out of the backup, or the change was finished in the terminal
  // since. Nobody may be told to keep the old one.
  for (const left of ['recovery_key_replaced', 'recovery_key_changing', 'recovery_key_unchanged']) {
    assert.strictEqual(await words('failed', false, { left, confirmed: false }), 'replaced', left);
  }
  for (const left of ['recovery_key_replaced', 'recovery_key_changing', null]) {
    assert.strictEqual(await words('timeout', false, { left }), 'timeout', left);
    assert.strictEqual(await words('failed', false, { left }), 'copy.error.intro', left);
  }
  // The saved key is the one that was refused, so nobody is told to keep it.
  assert.strictEqual(await words('recovery_key_refused', false), 'recovery.key.refused');
  assert.strictEqual(await words('recovery_key_refused', false, { confirmed: false }), 'recovery.key.refused');
  assert.strictEqual(await words('recovery_key_refused', true), 'recovery.key.refused changing');
  assert.strictEqual(await words('auth_failed', false),
    'status.window.explanation.the.backup.key.couldn.t.open status.step.key.is.kept unchanged');
  assert.strictEqual(await words('journal_busy', true), 'journal.busy');
  assert.strictEqual(await words('pds_recovery_bound', false), 'pds.recovery.bound');
  // Trying again can't finish this one, so the page doesn't say to.
  assert.strictEqual(await words('backup_setup_changed', true), 'backup.setup.changed');
  // There are no credentials or bucket to check where the storage isn't the owner's.
  for (const reason of ['credentials_refused', 'access', 'bucket_not_found']) {
    assert.strictEqual(await words(reason, false, { mode: 'operated' }), 'unchanged', reason);
    assert.notStrictEqual(await words(reason, false), 'unchanged', reason);
  }
});

asyncCase('the block goes with its line, and a failure that is all in its line has none', async () => {
  let refused = true;
  const saved = () => ({ ...finishedBackup(600), next: null, retention: { daily: refused ? 14 : 7 } });
  const harness = createHarness({ ids: true, respond(call) {
    if (call.url === '/app/backup/status') return response(saved());
    if (!call.url.endsWith('/retention')) return undefined;
    return refused ? response({ reason_code: 'internal_error', error: 'x', error_text: 'the settings weren\'t saved' }, 500) : response(saved());
  } });
  const input = add(harness.retention, 'input', { 'data-retention-field': 'daily' });
  const line = add(harness.retention, 'p', { 'data-retention-status': '' });
  await ready(harness);
  input.value = '7';
  await submit(harness.retention); await settle(32);
  assert.deepStrictEqual(refusalUnder(line)?.at(-1), ['PRE the settings weren\'t saved']);
  refused = false;
  await submit(harness.retention); await settle(32);
  assert.strictEqual(refusalUnder(line), null, line.textContent);

  const keys = await keyHarness();
  click(keys.root.querySelector('[data-action="copy-key"]'));
  await settle();
  const said = keys.root.querySelector('[data-recovery-error]');
  assert.ok(said.textContent && !said.hidden);
  assert.strictEqual(refusalUnder(said), null);
  keys.detach();
});

asyncCase('the error under a failed cleanup stays open while its time moves on', async () => {
  let ago = 60;
  const harness = createHarness({ ids: true, realtime: true, respond(call) {
    return call.url === '/app/backup/status' ? response({ ...finishedBackup(600), next: null,
      last_prune: { time: nowSeconds() - ago, status: 'error', error_reason: 'timeout', error_text: 'said by the tool' } }) : undefined;
  } });
  await ready(harness);
  const line = harness.root.querySelector('[data-last-prune]');
  const before = line.textContent;
  line.nextElementSibling.querySelector('details').open = true;
  ago = 7200;
  harness.connection(false); harness.connection(true); await settle(32);
  assert.notStrictEqual(line.textContent, before);
  assert.ok(line.nextElementSibling.querySelector('details').open);
});

asyncCase('every reason a backup action can end with has words, and only a restore blames the recovery key', async () => {
  const codes = ['access', 'auth_failed', 'backup_setup_changed', 'backup_unavailable', 'binding_invalid', 'binding_superseded', 'broker_error',
    'broker_unreachable', 'bucket_not_found', 'credentials_refused', 'destination_changed', 'failed', 'hosted_entitlement_inactive',
    'journal_busy', 'locked', 'pds_recovery_bound', 'rclone_unavailable', 'recovery_key_refused', 'repo_missing',
    'repository_key_refused', 'repository_unsupported', 'restic_unavailable', 'setup_cut_short', 'timeout', 'unreachable'];
  const plain = 'copy.error.intro';
  for (const kind of ['enable', 'rotate', 'restore']) {
    for (const reason_code of codes) {
      const harness = createHarness({ ids: true, statusQueue: [{ ...finishedBackup(600), next: null,
        recovery_key_revocation_unresolved: false, recovery_key_confirmed: true, operation: { kind, phase: 'error', reason_code, detail: 'recovery_key_unchanged', standing: 'trouble' } }] });
      await ready(harness);
      const words = harness.root.querySelector('[data-operation-error]').textContent;
      assert.ok(words && words !== plain, `${kind} ${reason_code}: ${words}`);
      if (reason_code === 'auth_failed') assert.strictEqual(words.includes('operation.reason.labels.auth.failed'), kind === 'restore', words);
    }
  }
});

asyncCase('a refused button has help and the error under its line, and keeps them open while the page reads', async () => {
  let refused = true;
  const harness = createHarness({ ids: true, realtime: true, respond(call) {
    if (call.url === '/app/backup/status') return response({ ...finishedBackup(600), next: null });
    if (!call.url.endsWith('/pause')) return undefined;
    return refused ? response({ reason_code: 'internal_error', error: 'the server\'s sentence', error_text: 'the settings file wasn\'t saved: permission denied' }, 500)
      : response({ ...finishedBackup(600), next: null, paused_at: nowSeconds() });
  } });
  await ready(harness);
  const press = async () => { click(harness.root.querySelector('[data-action="pause"]')); await settle(32); };
  await press();
  const line = () => harness.root.querySelector('[data-action-error]');
  // A 500 doesn't say what was saved, so the sentence stays the careful one.
  assert.strictEqual(line().textContent, 'journal.window.shared.write.unconfirmed');
  assert.deepStrictEqual(refusalUnder(line()).at(-1), ['PRE the settings file wasn\'t saved: permission denied']);
  line().nextElementSibling.querySelector('details').open = true;
  harness.connection(false); harness.connection(true); await settle(32);
  assert.ok(line().nextElementSibling.querySelector('details').open);
  refused = false;
  await press();
  assert.strictEqual(harness.root.querySelectorAll('[data-refusal]').length, 0);
});

asyncCase('a cleanup that failed says it didn\'t finish and why, and one that worked only when', async () => {
  const read = async (last_prune) => {
    const harness = createHarness({ ids: true, statusQueue: [{ ...finishedBackup(600), next: null, last_prune }] });
    await ready(harness);
    const line = harness.root.querySelector('[data-last-prune]');
    return [line.textContent.startsWith('copy.management.status.labels.last.prune.failed'), refusalUnder(line)?.at(-1) ?? null];
  };
  const time = nowSeconds() - 60;
  assert.deepStrictEqual(await read({ time, status: 'ok', error_reason: null }), [false, null]);
  assert.deepStrictEqual(await read(null), [false, null]);
  assert.deepStrictEqual(await read({ time, status: 'error', error_reason: 'timeout', error_text: 'said by the tool' }), [true, ['PRE said by the tool']]);
  assert.deepStrictEqual(await read({ time, status: 'error', error_reason: 'failed' }), [true, ['P status.no.message']]);
  const unpaid = createHarness({ ids: true, statusQueue: [{ ...finishedBackup(600), next: null,
    last_prune: { time, status: 'error', error_reason: 'hosted_entitlement_inactive' } }] });
  await ready(unpaid);
  assert.match(unpaid.root.querySelector('[data-last-prune]').textContent, /labels\.hosted\.entitlement\.inactive$/);
});

asyncCase('a move that stopped has what to do and the error under it, and keeps them open while its time moves on', async () => {
  let offload = { enabled: true };
  let paused;
  let last;
  const harness = createHarness({ ids: true, realtime: true, respond(call) {
    if (call.url === '/app/backup/status') return response({ ...finishedBackup(600), next: null, recovery_key_confirmed: true, paused_at: paused });
    if (call.url !== '/app/backup/offload/status') return undefined;
    return response({ success: true, offload, days: [], last_offload: last });
  } });
  const read = async (next) => {
    last = next;
    harness.connection(false); harness.connection(true); await settle(32);
  };
  await ready(harness);
  const block = harness.root.querySelector('[data-offload-last-run-why]');
  const line = harness.root.querySelector('[data-offload-last-run]');
  const parts = () => [block.children[0].textContent.replace('offload.stopped.', ''), blockParts(block).at(-1).at(-1)];
  assert.ok(block.hidden, 'nothing ran yet');
  const words = new Set();
  for (const reason of ['archive_failed', 'confirm_failed', 'confirm_tool_failed', 'unexpected_error', 'segment_identity']) {
    await read({ status: 'stalled', time: nowSeconds() - 60, reason, error_text: 'said by the tool' });
    assert.ok(!block.hidden, reason);
    assert.deepStrictEqual(parts(), ['step.daily', 'PRE said by the tool'], reason);
    assert.ok(line.textContent.includes('stall.reason.labels.'), line.textContent);
    words.add(line.textContent.split(' · ').at(-1));
  }
  assert.strictEqual(words.size, 4);
  // These say what it waits for, and it passes.
  for (const reason of ['backup_failing', 'backup_not_ready', 'locked', 'verification_failed', 'verification_missing', 'verification_overdue']) {
    await read({ status: 'stalled', time: nowSeconds() - 60, reason });
    assert.ok(block.hidden && !block.children.length, reason);
    assert.ok(line.textContent.includes('stall.reason.labels.'), line.textContent);
  }
  // One saved by an earlier version.
  const older = { status: 'stalled', time: nowSeconds() - 60, reason: 'archive_failed' };
  await read(older);
  assert.deepStrictEqual(parts(), ['step.daily', 'P status.no.message']);
  const details = block.querySelector('details');
  details.open = true;
  harness.advance(2 * 3600 * 1000);
  await read(older);
  assert.ok(block.querySelector('details') === details && details.open);
  // Nothing runs by itself now, so nobody is told that it does.
  paused = nowSeconds();
  await read({ ...older, error_text: 'said' });
  assert.deepStrictEqual(parts(), ['step.once', 'PRE said']);
  paused = undefined;
  offload = { enabled: false };
  await read({ ...older, error_text: 'said', time: older.time + 1 });
  if (!harness.root.querySelector('[data-offload-proof]').hidden) assert.deepStrictEqual(parts(), ['step.once', 'PRE said']);
  await read({ status: 'ok', time: nowSeconds() });
  assert.ok(block.hidden);
});

asyncCase('a state of older originals that can\'t be read, and limits that weren\'t saved, have the error', async () => {
  let failed = true;
  const state = () => ({ success: true, offload: { enabled: true, budget_bytes: 5e9, floor_bytes: 5e9 }, days: [] });
  const harness = createHarness({ ids: true, realtime: true, respond(call) {
    if (call.url === '/app/backup/status') return response({ ...finishedBackup(600), next: null, recovery_key_confirmed: true });
    if (call.url === '/app/backup/offload/status') {
      return failed ? response({ reason_code: 'internal_error', error: 'x', error_text: 'the records weren\'t read' }, 500) : response(state());
    }
    if (call.url.includes('/offload/')) return response({ reason_code: 'internal_error', error: 'x', error_text: 'the settings file wasn\'t saved' }, 500);
  } });
  add(harness.root.querySelector('[data-offload-section]'), 'p', { 'data-offload-unavailable': '', hidden: '' });
  add(harness.root.querySelector('[data-offload-enable-form]'), 'p', { 'data-offload-config-status': '' });
  await ready(harness); await settle(32);
  const unavailable = harness.root.querySelector('[data-offload-unavailable]');
  assert.ok(!unavailable.hidden);
  assert.deepStrictEqual(refusalUnder(unavailable)?.at(-1), ['PRE the records weren\'t read']);
  failed = false;
  harness.connection(false); harness.connection(true); await settle(32);
  assert.ok(unavailable.hidden);
  assert.strictEqual(refusalUnder(unavailable), null);
  harness.root.querySelector('[data-offload-budget-input]').value = '7';
  click(harness.root.querySelector('[data-action="offload-save"]')); await settle(32);
  assert.deepStrictEqual(refusalUnder(harness.root.querySelector('[data-offload-config-status]'))?.at(-1), ['PRE the settings file wasn\'t saved']);
});

asyncCase('the services-portal English notice renders only in locales whose catalog carries it', async () => {
  const { shown, omitted } = portalEnglishNoticeLocales();
  for (const [lang, expected] of [[shown[0], true], [omitted[0], false], ['en', false]]) {
    const harness = createHarness({ lang });
    await ready(harness);
    const notices = harness.root.querySelectorAll('[data-portal-english-notice]');
    if (expected) {
      assert.ok(notices.length > 0, `${lang} renders the portal notice`);
      assert.strictEqual(notices[0].textContent, harness.window.JournalI18n.portalEnglishNotice(), `${lang} notice matches JournalI18n`);
    } else {
      assert.strictEqual(notices.length, 0, `${lang} omits the portal notice`);
    }
  }
});

testCase('every operation the journal can send is one the summary knows', () => {
  const { select } = createHarness().window.BackupStatus;
  for (const { phase, reason_code, standing, tone } of standings) {
    const operation = { kind: 'restore', phase, reason_code, standing };
    const view = select(served({ ...status(), enabled: true, last_backup: { status: 'ok', time: 1770000600 }, operation }));
    assert.strictEqual(view.tone, tone, `${phase} ${reason_code}`);
  }
});

async function runAsyncCases() {
  for (const runCase of asyncCases) await runCase();
  console.log('DOM CASES: ' + cases + ' passed');
}

const recordedStatuses = process.env.BACKUP_RECORDED_STATUSES;
const run = recordedStatuses
  ? pageAnswers(JSON.parse(fs.readFileSync(recordedStatuses, 'utf8'))).then((answers) => console.log(JSON.stringify(answers)))
  : runAsyncCases();
run.catch((error) => {
  console.error(error.stack || error);
  process.exitCode = 1;
});
