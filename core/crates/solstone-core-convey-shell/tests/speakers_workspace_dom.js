// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

const assert = require('assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');
const { webcrypto } = require('crypto');
const { journalContext, readCopyTable, runWithJournalCatalog } = require('./journal_catalog_dom.js');

let cases = 0;
function check(condition, message) {
  cases += 1;
  assert.ok(condition, message);
}

class ClassList {
  constructor() {
    this.values = new Set();
  }
  add(...names) { names.forEach((n) => this.values.add(n)); }
  remove(...names) { names.forEach((n) => this.values.delete(n)); }
  contains(name) { return this.values.has(name); }
}

class Style {
  constructor() {
    this.values = new Map();
    this.display = '';
  }
  setProperty(name, value) { this.values.set(name, value); }
  removeProperty(name) { this.values.delete(name); }
  getPropertyValue(name) { return this.values.get(name) || ''; }
}

class Element {
  constructor(document, id = '', tagName = 'div') {
    this.ownerDocument = document;
    this.id = id;
    this.tagName = tagName.toUpperCase();
    this.children = [];
    this.parentElement = null;
    this.listeners = {};
    this.attributes = {};
    this.dataset = {};
    this.classList = new ClassList();
    this.style = new Style();
    this.disabled = false;
    this.src = '';
    this.currentTime = 0;
    this._innerHTML = '';
  }

  get innerHTML() {
    return this._innerHTML;
  }

  set innerHTML(html) {
    this._innerHTML = html;
    this.children = parseHtmlToTree(this.ownerDocument, html, this);
  }

  appendChild(child) {
    child.parentElement = this;
    this.children.push(child);
    return child;
  }

  remove() {
    if (!this.parentElement) return;
    this.parentElement.children = this.parentElement.children.filter((c) => c !== this);
    this.parentElement = null;
  }

  setAttribute(name, value) {
    this.attributes[name] = String(value);
    if (name.startsWith('data-')) {
      const key = name.slice(5).replace(/-([a-z])/g, (_, g) => g.toUpperCase());
      this.dataset[key] = String(value);
    }
    if (name === 'id') this.id = String(value);
    if (name === 'src') this.src = String(value);
    if (name === 'disabled') this.disabled = true;
  }

  getAttribute(name) {
    return Object.hasOwn(this.attributes, name) ? this.attributes[name] : null;
  }

  addEventListener(name, listener) {
    (this.listeners[name] ||= []).push(listener);
  }

  emit(name, event = {}) {
    (this.listeners[name] || []).forEach((l) => l(event));
  }

  play() {
    this._playing = true;
  }

  insertAdjacentHTML(position, html) {
    const nodes = parseHtmlToTree(this.ownerDocument, html, this.parentElement || this);
    if (position === 'beforeend') {
      nodes.forEach((n) => this.appendChild(n));
    }
  }

  querySelector(selector) {
    return querySelectorInternal(this, selector);
  }

  querySelectorAll(selector) {
    const results = [];
    querySelectorAllInternal(this, selector, results);
    return results;
  }
}

function parseHtmlToTree(document, html, parent) {
  const elements = [];
  const tagRegex = /<([a-zA-Z0-9\-]+)([^>]*)>([\s\S]*?)<\/\1>|<([a-zA-Z0-9\-]+)([^>]*)\/?>/g;
  let match;
  while ((match = tagRegex.exec(html)) !== null) {
    const tagName = match[1] || match[4];
    const attrsStr = match[2] || match[5] || '';
    const inner = match[3] || '';
    const el = new Element(document, '', tagName);
    el.parentElement = parent;

    const attrRegex = /([a-zA-Z0-9\-]+)(?:=(?:"([^"]*)"|'([^']*)'|([^\s>]+)))?/g;
    let attrMatch;
    while ((attrMatch = attrRegex.exec(attrsStr)) !== null) {
      const attrName = attrMatch[1];
      const attrVal = attrMatch[2] ?? attrMatch[3] ?? attrMatch[4] ?? '';
      el.setAttribute(attrName, attrVal);
    }

    if (inner) {
      el.children = parseHtmlToTree(document, inner, el);
      el._innerHTML = inner;
    }
    elements.push(el);
  }
  return elements;
}

function querySelectorInternal(root, selector) {
  const all = [];
  querySelectorAllInternal(root, selector, all);
  return all[0] || null;
}

function querySelectorAllInternal(node, selector, results) {
  for (const child of node.children) {
    if (matchesSelector(child, selector)) {
      results.push(child);
    }
    querySelectorAllInternal(child, selector, results);
  }
}

function matchesSelector(el, selector) {
  if (selector.startsWith('#')) {
    return el.id === selector.slice(1);
  }
  if (selector.startsWith('.')) {
    const className = selector.slice(1);
    const classes = (el.getAttribute('class') || '').split(/\s+/);
    return classes.includes(className);
  }
  if (selector.startsWith('[') && selector.endsWith(']')) {
    const attrMatch = selector.slice(1, -1).match(/([a-zA-Z0-9\-]+)(?:="([^"]*)")?/);
    if (attrMatch) {
      const attrName = attrMatch[1];
      const attrVal = attrMatch[2];
      if (attrVal !== undefined) {
        return el.getAttribute(attrName) === attrVal;
      }
      return el.getAttribute(attrName) !== null;
    }
  }
  return el.tagName.toLowerCase() === selector.toLowerCase();
}

function findById(root, id) {
  if (!root) return null;
  if (root.id === id) return root;
  for (const child of root.children) {
    const found = findById(child, id);
    if (found) return found;
  }
  return null;
}

// The source of one named function from the workspace, for exercising it alone.
function functionSource(workspace, name) {
  const match = new RegExp(`(?:async )?function ${name}\\(`).exec(workspace);
  if (!match) throw new Error(`function ${name} not found`);
  let depth = 0;
  for (let index = workspace.indexOf('{', match.index); index < workspace.length; index += 1) {
    if (workspace[index] === '{') depth += 1;
    if (workspace[index] === '}') {
      depth -= 1;
      if (depth === 0) return workspace.slice(match.index, index + 1);
    }
  }
  throw new Error(`function ${name} is not closed`);
}

// Teaching draws on recent days, so a quiet today still finds the owner's
// statements from earlier in the week.
async function teachingReachesPastDays(workspace) {
  const context = {
    day: '20261011',
    OWNER_TEACH_RECENT_DAYS: 14,
    OWNER_TEACH_TARGET_STATEMENTS: 40,
    window: { crypto: webcrypto, logError() {} },
    todayDayKey: () => '20261011',
    asked: [],
  };
  context.ensureOwnerTeachSegments = async (dayKey) => {
    context.asked.push(dayKey);
    return dayKey === '20261008' ? [{ key: '090000_300', sources: ['audio'] }] : [];
  };
  context.loadOwnerTeachReviews = async (dayKey, segments) => segments.map(() => ({
    items: Array.from({ length: 40 }, (_, id) => ({ day: dayKey, id })),
    failed_count: 0,
  }));
  journalContext(context);
  for (const name of ['recentDayKeys', 'ownerTeachPoolCounts', 'collectOwnerTeachReviews']) {
    vm.runInContext(functionSource(workspace, name), context);
  }
  check(
    JSON.stringify(vm.runInContext('recentDayKeys(3)', context)) === JSON.stringify(['20261011', '20261010', '20261009']),
    'recent days count back from today'
  );
  const results = await vm.runInContext('collectOwnerTeachReviews(() => true)', context);
  const items = results.flatMap((result) => result.items);
  check(items.length === 40 && items.every((item) => item.day === '20261008'), 'statements from a past day are offered');
  check(JSON.stringify(context.asked) === JSON.stringify(['20261011', '20261010', '20261009', '20261008']), 'teaching stops once it has enough');
}

async function overviewFailuresStayUnavailable(workspace) {
  const calls = [];
  const failed = new Error('read failed');
  const context = {
    apiJson: async () => { throw failed; },
    window: { crypto: webcrypto, SurfaceState: {
      error: () => 'unavailable', serverMessageFrom: () => '',
    }, CONVEY_COPY: { RELOAD_HINT: 'reload' }, readOutcome: () => 'transient' },
    ctx: { began() {} },
    overviewOwnerState: null,
    ownerRequestSeq: 0,
    qualityDrawn: '',
    qualityRequestSeq: 0,
    qualityPanel: { innerHTML: '' },
    COPY: { SPK_OVERVIEW_QUALITY_ERROR_HEADING: '' },
    ownerStatusError: error => calls.push(['error', error]),
    drawOwner: () => calls.push(['drawn']),
    pollRelabel: () => calls.push(['poll']),
    renderQuality: () => calls.push(['quality']),
    syncOverviewSpeakersPinOffer: () => {},
  };
  journalContext(context);
  for (const name of ['loadOwner', 'loadQuality']) {
    vm.runInContext(functionSource(workspace, name), context);
  }
  await vm.runInContext('loadOwner()', context);
  check(calls.length === 1 && calls[0][0] === 'error' && calls[0][1] === failed,
    'a failed owner read never becomes an unconfirmed owner or starts polling');
  const result = await vm.runInContext('loadQuality()', context);
  check(result === false && context.qualityPanel.innerHTML === 'unavailable' && calls.length === 1,
    'a failed quality read never becomes zero progress');
}

// The overview resolves a statement handoff from what the mount reads off its
// own address alone: the layout decoder it calls is the script's own, shared
// by both modes, not a name on the page.
async function statementHandoffResolvesFromThePageContext(workspace) {
  const requested = [];
  const page = {
    apiJson: async (url) => { requested.push(url); return { status: 'miss' }; },
    URLSearchParams,
  };
  journalContext(page);
  for (const name of ['decodeSegmentLayout', 'speakersContext', 'resolveStatementHandoff']) {
    vm.runInContext(functionSource(workspace, name), page);
  }
  page.route = { pathname: '/app/speakers/', search: '?voice_day=20261022&voice_stream=mic&voice_segment_key=100000_300&voice_source=audio&voice_sentence_id=2', day: null };
  vm.runInContext('var context = speakersContext(route);', page);
  await vm.runInContext('resolveStatementHandoff(context.statementHandoff)', page);
  const resolves = requested.filter((url) => url.startsWith('/app/speakers/api/discovery/resolve-statement?'));
  const params = new URLSearchParams(resolves[0]?.split('?')[1] || '');
  check(resolves.length === 1, 'a complete handoff asks which voice holds its statement');
  check(params.get('voice_stream_layout') === 'named' && params.get('voice_sentence_id') === '2',
    'the handoff carries its line and a named layout when the link names none');
  vm.runInContext("context.statementHandoff.streamLayout = 'sideways';", page);
  assert.throws(() => vm.runInContext('resolveStatementHandoff(context.statementHandoff)', page),
    /invalid segment layout/);
  check(true, 'a handoff with an unknown layout is refused before it is asked');
}

// Where a voice appears reads each stream's provenance label once, joined,
// with the stream names behind each label kept in its title.
async function voiceStreamsReadAsLabels(workspace) {
  const format = {};
  runWithJournalCatalog(
    fs.readFileSync(path.join(__dirname, '../assets/static/date_format.js'), 'utf8'),
    { window: format },
  );
  format.JournalFormat.installStreamLabels({
    status: 'complete',
    labels: { macos_screen: 'LABEL-ONE', macos_audio: 'LABEL-ONE', ios_audio: 'LABEL-TWO' },
  });
  const ownerPanel = { innerHTML: '' };
  const context = {
    window: format,
    COPY: {},
    TODAY: '20261016',
    ownerPanel,
    document: { getElementById: () => null },
    escapeHtml: (value) => String(value ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;'),
    relabelHtml: () => '',
    ownerSamplesText: () => '',
    cohesion: () => '',
    absoluteDate: () => '',
    ownerUndoAsk: () => {},
  };
  journalContext(context);
  vm.runInContext(functionSource(workspace, 'ownerConfirmed'), context);
  vm.runInContext(`ownerConfirmed(${JSON.stringify({ centroid_metadata: { streams: ['macos_screen', 'macos_audio', 'ios_audio'] } })})`, context);
  const spans = [...ownerPanel.innerHTML.matchAll(/<span title="([^"]*)">([^<]*)<\/span>/g)];
  check(spans.length === 2, 'repeated labels are shown once');
  check(spans[0][2] === 'LABEL-ONE' && spans[0][1] === 'macos_screen, macos_audio', 'a label keeps every stream name behind it');
  check(spans[1][2] === 'LABEL-TWO' && spans[1][1] === 'ios_audio', 'each label keeps its own stream name');
  check(!ownerPanel.innerHTML.replace(/title="[^"]*"/g, '').includes('macos_'), 'no stream name is shown as text');

  // Non-English (ja) joins stream label spans with JournalI18n.list (、), not ", ",
  // while keeping raw stream keys in the title attribute.
  const jaFormat = {};
  const jaDoc = { documentElement: { lang: 'ja' }, getElementById: () => null };
  runWithJournalCatalog(
    fs.readFileSync(path.join(__dirname, '../assets/static/date_format.js'), 'utf8'),
    { window: jaFormat, document: jaDoc },
  );
  jaFormat.JournalFormat.installStreamLabels({
    status: 'complete',
    labels: { macos_screen: 'LABEL-ONE', macos_audio: 'LABEL-ONE', ios_audio: 'LABEL-TWO' },
  });
  const jaPanel = { innerHTML: '' };
  const jaContext = {
    window: jaFormat,
    COPY: {},
    TODAY: '20261016',
    ownerPanel: jaPanel,
    document: jaDoc,
    escapeHtml: (value) => String(value ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;'),
    relabelHtml: () => '',
    ownerSamplesText: () => '',
    cohesion: () => '',
    absoluteDate: () => '',
    ownerUndoAsk: () => {},
  };
  journalContext(jaContext);
  vm.runInContext(functionSource(workspace, 'ownerConfirmed'), jaContext);
  vm.runInContext(`ownerConfirmed(${JSON.stringify({ centroid_metadata: { streams: ['macos_screen', 'macos_audio', 'ios_audio'] } })})`, jaContext);
  const expectedJaStreams = jaContext.window.JournalI18n.list([
    '<span title="macos_screen, macos_audio">LABEL-ONE</span>',
    '<span title="ios_audio">LABEL-TWO</span>',
  ]);
  check(jaPanel.innerHTML.includes(expectedJaStreams), 'ja overview joins stream spans with JournalI18n.list');
  check(!jaPanel.innerHTML.includes('</span>, <span'), 'ja overview does not join stream spans with English comma');
}

// Slice 1 behaviors: undo-relabel holds teach button disabled, confirm fold renders,
// this-is-me preserves owner controls, redo refusal branches by reason, and propagation
// renders live counts with dismiss control.
async function ownerVoiceAndPropagationBehaviors(workspace, manifestDir) {
  const copy = readCopyTable(path.join(manifestDir, 'assets/speakers/copy.json'));
  const docNodes = new Map();
  const ownerPanel = new Element(null, 'spkOverviewOwner', 'div');
  const context = {
    COPY: copy,
    TODAY: '20261129',
    OWNER_MIN: 30,
    ownerPanel,
    document: {
      createElement: (tag) => new Element(null, '', tag),
      getElementById: (id) => docNodes.get(id) || findById(ownerPanel, id),
    },
    escapeHtml: (v) => String(v ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;'),
    ownerNotReadyLine: () => copy.SPK_OWNER_NOT_READY_NEEDS_MORE,
    loadOwner: () => {},
    loadQuality: () => {},
    fetch: () => Promise.resolve({ ok: true }),
    window: { crypto: webcrypto },
  };
  journalContext(context);
  for (const name of ['speakerCountArgs', 'relabelHtml', 'relabelLines', 'ownerUndoClearing', 'ownerNotReady', 'ownerUndoAsk', 'renderOverviewThisIsMeGuidance']) {
    vm.runInContext(functionSource(workspace, name), context);
  }
  // 1. Undo clearing holds teach button disabled (keeping its label) and omits build-from-tags.
  vm.runInContext(`ownerNotReady(${JSON.stringify({
    status: 'not_ready',
    can_build_from_tags: true,
    relabel: { kind: 'undo', state: 'running', completed: 42, total: 100 },
  })})`, context);
  const held = findById(ownerPanel, 'spkOwnerTeachHeld');
  check(held && held.disabled === true, 'undo clearing holds the teach button disabled');
  check(!findById(ownerPanel, 'spkBuildOwner'), 'undo clearing hides build-from-tags while clearing runs');
  check(ownerPanel.innerHTML.includes(context.escapeHtml(copy.SPK_OWNER_UNDO_HOLD_NOTE)), 'undo clearing renders the hold reassurance note');

  // 2. renderOverviewThisIsMeGuidance keeps existing ownerPanel content instead of wiping it.
  const beforeLen = ownerPanel.children.length;
  ownerPanel.prepend = (node) => { node.parentElement = ownerPanel; ownerPanel.children.unshift(node); };
  vm.runInContext('renderOverviewThisIsMeGuidance()', context);
  check(ownerPanel.children.length === beforeLen + 1 && findById(ownerPanel, 'spkOwnerTeachHeld'),
    'this-is-me guidance prepends a notice without destroying ownerPanel controls');

  // 3. ownerUndoAsk renders the 3-beat confirm with a details fold.
  ownerPanel.innerHTML = '<div id="spkOwnerConfirmedActions"></div>';
  vm.runInContext('ownerUndoAsk()', context);
  check(Boolean(ownerPanel.querySelector('details')), 'remove saved voice confirmation includes a details fold');
  check(Boolean(findById(ownerPanel, 'spkOwnerUndoConfirm')) && Boolean(findById(ownerPanel, 'spkOwnerUndoCancel')),
    'remove saved voice confirmation exposes both confirm and cancel controls');

  // 4. submitOwnerRedo branches on result.reason ('centroid_agreement_too_low' vs quality regression).
  const dayBanner = new Element(null, 'spkOwnerBanner', 'div');
  let redoResult = { status: 'rejected_regression', reason: 'centroid_agreement_too_low' };
  const redoCtx = {
    SPK_COPY: copy,
    OWNER_MIN: 30,
    ownerBanner: dayBanner,
    ownerTeachState: { active: true, redo: true, loading: false, items: [], index: 0, statusData: {} },
    ownerTeachStartRequested: true,
    ownerRevealShown: false,
    ownerRevealPendingSource: null,
    ownerTeachRequestId: 1,
    changeVoice: async (_action, _payload, done) => done({ state: 'saved', value: redoResult }),
    ownerStatusAfter: async () => {},
    renderOwnerTeachSession: () => {},
    window: { crypto: webcrypto, logError() {} },
  };
  journalContext(redoCtx);
  vm.runInContext(functionSource(workspace, 'submitOwnerRedo'), redoCtx);
  await vm.runInContext('submitOwnerRedo()', redoCtx);
  check(redoCtx.ownerTeachState.redoRefusal?.kind === 'mismatch',
    'centroid_agreement_too_low routes to the mismatch refusal branch');
  redoResult = { status: 'rejected_regression', reason: 'cohesion_regression' };
  await vm.runInContext('submitOwnerRedo()', redoCtx);
  check(redoCtx.ownerTeachState.redoRefusal?.kind === 'quality',
    'cohesion_regression routes to the sample-quality refusal branch');

  // The card names only the evidence words it has copy for.
  const revealCtx = { JournalI18n: { render: (id) => id, cardinalQuantity: Number } };
  revealCtx.window = revealCtx;
  vm.createContext(revealCtx);
  for (const name of ['speakerCountArgs', 'ownerRevealFactTexts']) vm.runInContext(functionSource(workspace, name), revealCtx);
  const facts = (tier) => [...revealCtx.ownerRevealFactTexts({ centroid_metadata: { streams: ['a'], evidence_tier: tier } })].slice(1);
  for (const tier of ['standard', 'strong']) {
    check(facts(tier).join() === `journal.window.speakers.owner.reveal.evidence.${tier}`, `${tier} evidence has its own sentence`);
  }
  for (const tier of ['direct', 'glow', '', null]) check(facts(tier).length === 0, `${tier} evidence is not shown as a raw word`);

  // 5. Correcting a line says what it fixed, and offers nothing more.
  const statusEl = new Element(null, 'status-7', 'div');
  const sent = [];
  const correctCtx = {
    SPK_COPY: copy,
    statusTimers: {},
    currentSentences: [{ id: 7, candidate: { entity_id: 'e1' }, review_revision: 'r1' }],
    document: { getElementById: (id) => (id === 'status-7' ? statusEl : null) },
    escapeHtml: (v) => String(v ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/"/g, '&quot;'),
    segmentLayout: (segment) => segment.stream_layout,
    triggerOwnerStatusIfPrincipal: () => {},
    clearTimeout: () => {},
    setTimeout: () => 1,
    window: { crypto: webcrypto },
    changeLine: async (sentence, url, { payload, done }) => {
      sent.push([url, payload({ day: '20260102', seg: { key: '090000_300', stream: 'mic', stream_layout: 'named' }, source: 'audio', id: sentence.id })]);
      done();
    },
  };
  journalContext(correctCtx);
  vm.runInContext(functionSource(workspace, 'showStatusBySentence'), correctCtx);
  vm.runInContext(functionSource(workspace, 'linePayload'), correctCtx);
  vm.runInContext(functionSource(workspace, 'correctAttribution'), correctCtx);
  await vm.runInContext("correctAttribution(7, 'e2')", correctCtx);
  check(statusEl.innerHTML === `<div class="spk-status spk-status-success">${copy.SPK_CORRECT_SCOPE}</div>`,
    'a correction says it fixed this one statement and offers nothing');
  check(sent.length === 1 && sent[0][0] === '/app/speakers/api/correct-attribution',
    'a correction sends one request');
  check(sent[0][1].new_speaker === 'e2' && sent[0][1].expected_candidate === 'e1'
    && sent[0][1].expected_revision === 'r1' && !('teach_voice' in sent[0][1]),
    'a correction names the line it reviewed and does not ask to teach a voice');
}

// A suggested name still waits for a yes, so it isn't a named line.
function onlyNamedLinesCountAsNamed(workspace) {
  const ctx = { window: { crypto: webcrypto } };
  journalContext(ctx);
  const ids = [];
  ctx.window.JournalI18n = { ...ctx.window.JournalI18n, renderHtml: (id, args) => { ids.push([id, Object.fromEntries(args)]); return ''; } };
  vm.runInContext(functionSource(workspace, 'speakerCountArgs'), ctx);
  vm.runInContext(functionSource(workspace, 'detailSummaryHtml'), ctx);
  ctx.seg = { speaker_count: 0, attribution_total: 30, attribution_matched: 4, attribution_maybe: 6, attribution_null: 20 };
  vm.runInContext('detailSummaryHtml(seg)', ctx);
  check(ids.length === 1 && ids[0][1].named === '4', 'only lines with a name count as named');
}

// Voice quality is one sentence: the lines with a name, and the suggested
// names to look at. Zeros have no line, and what the owner opened stays open.
function voiceQualityIsOneSentence(workspace) {
  const said = [];
  const ctx = {
    window: { crypto: webcrypto }, COPY: {}, escapeHtml: String,
    qualityPanel: { innerHTML: '', querySelector() { return this.innerHTML.includes('<details') ? { open: this.open } : null; } },
  };
  journalContext(ctx);
  const say = (id, args) => { said.push({ id, ...Object.fromEntries(args || []) }); return id; };
  ctx.window.JournalI18n = { ...ctx.window.JournalI18n, render: say, renderHtml: say };
  for (const name of ['speakerCountArgs', 'qualityCount', 'qualityShare', 'qualityLine', 'qualityNumber', 'qualityLines', 'qualitySentence', 'qualityDetailLines', 'qualityWarning', 'renderQualityReady']) {
    vm.runInContext(functionSource(workspace, name), ctx);
  }
  const draw = (tiers, rest = {}) => {
    said.length = 0;
    ctx.data = { quality_window_days: 30, tier_histogram: tiers, ...rest };
    vm.runInContext('renderQualityReady(data)', ctx);
    return { html: ctx.qualityPanel.innerHTML, sentence: said[0], ids: said.map((entry) => entry.id) };
  };
  const both = draw({ high_statements: 6, medium_statements: 2, unlabeled_sentence_statements: 3, margin_declined_statements: 1 });
  check(both.sentence.named === '6' && both.sentence.review === '2' && both.sentence.total === '12',
    'the sentence counts named lines, suggested names and every line');
  check((both.html.match(/spk-card-line/g) || []).length === 3, 'the details list each kind of line and no zero');
  check(!/<details[^>]* open/.test(both.html), 'the details start closed');
  ctx.qualityPanel.open = true;
  check(/<details[^>]* open/.test(draw({ high_statements: 6 }).html), 'open details stay open when the counts are read again');
  check(!('review' in draw({ high_statements: 6 }).sentence), 'nothing to look at is its own sentence');
  const none = draw({}, { unreadable_files: { total_window_count: 2 } });
  check(!none.html.includes('<details') && none.html.includes('spk-status'), 'no counts, no details; unreadable files still say so');
}

// Refreshing the list after a change on the open recording keeps its panel,
// so a notice shown on one of its lines stays up.
async function aListRefreshKeepsTheOpenRecordingsPanel(workspace) {
  const open = { key: '120000_300', stream: 'mic', stream_layout: 'named', sources: ['audio'], attribution_total: 4, attribution_needs_review: 1 };
  const run = async (selected, hash) => {
    const selections = [];
    const refreshed = [];
    const ctx = {
      day: '20261201',
      segmentsRequestSeq: 0,
      SEGMENT_PAGE: 20,
      segments: [open],
      speakerFilter: null,
      selectedSegment: selected,
      OWNER_TEACH_HASH: '#teach',
      updateSpeakerFilterIndicator() {},
      segmentsApiUrl: () => '/segments',
      apiJson: async () => ({ segments: [{ ...open, attribution_needs_review: 0 }], total: 1 }),
      setSegmentsStatus() {},
      validatedSegments: (value) => value,
      renderSegmentList() {},
      updateLoadMore() {},
      reportSpeakersReady() {},
      document: { getElementById: () => null },
      ownHash: () => hash,
      selectSegmentByHash: (value) => { selections.push(value); return true; },
      refreshOpenDetail: (seg) => { refreshed.push(seg); },
      loadUntilFound() {},
      ctx: { began() {} },
      // Nothing is due from a visit before this one.
      page: { due: {}, take() {} },
      picked: new Map(),
      window: { crypto: webcrypto },
    };
    journalContext(ctx);
    for (const name of ['decodeSegmentLayout', 'segmentLayout', 'segmentIdentity', 'sameSegment', 'segmentForHash', 'segmentsRead', 'loadSegments']) {
      vm.runInContext(functionSource(workspace, name), ctx);
    }
    const address = vm.runInContext('segmentIdentity', ctx)(open);
    ctx.ownHash = () => (hash === undefined ? address : hash);
    await vm.runInContext('loadSegments()', ctx);
    return { selections, refreshed, ctx };
  };
  const kept = await run({ ...open });
  check(kept.selections.length === 0 && kept.ctx.selectedSegment === kept.ctx.segments[0],
    'a list refresh with the open recording in the address keeps its panel');
  check(kept.refreshed.length === 1 && kept.refreshed[0].attribution_needs_review === 0,
    'a kept panel takes the recording\'s fresh counts');
  const first = await run(null);
  check(first.selections.length === 1 && first.refreshed.length === 0,
    'a list load with a recording in the address opens it');
}

// A recording with lines to review opens on them; one with none stays folded,
// and a line named while it's open doesn't fold it.
function linesToReviewOpenAtOnce(workspace) {
  const ctx = {
    day: '20261201', selectedSegment: null, selectedSource: null, currentFilter: 'all', detailExpanded: false,
    renderSegmentList() {}, renderDetail() {}, page: { take() {} }, left: null, askedLine: null,
  };
  journalContext(ctx);
  for (const name of ['decodeSegmentLayout', 'segmentLayout', 'segmentIdentity', 'sameSegment', 'selectSegment']) {
    vm.runInContext(functionSource(workspace, name), ctx);
  }
  const seg = (key, waiting) => ({ key, stream: 'mic', stream_layout: 'named', sources: ['audio'], attribution_total: 4, attribution_needs_review: waiting });
  const open = (value) => { ctx.next = value; vm.runInContext('selectSegment(next)', ctx); return ctx.detailExpanded; };
  check(open(seg('120000_300', 2)) === true, 'lines to review show at once');
  check(open(seg('120000_300', 0)) === true, 'the open recording stays open as its last line is named');
  check(open(seg('130000_300', 0)) === false, 'a recording with nothing to review stays folded');
}

// Unnamed voices come a few at a time, and "show more" keeps the ones shown.
function unnamedVoicesShowAFewAtATime(workspace) {
  const buttons = {};
  const ctx = {
    DAY_DISCOVERY_STEP: 8, dayDiscoveryShown: 8, dayDiscoveryOpen: true, dayDiscoveryNotice: null, dayDiscoveryPlayback: null,
    dayDiscoveryClusters: Array.from({ length: 19 }, (_, id) => ({ cluster_id: id, size: 4, segment_count: 2, samples: [] })),
    SPK_COPY: {}, escapeHtml: String, dayDiscoveryOverviewLinkHtml: () => '', renderDayDiscoveryNotice: () => '',
    document: { getElementById: () => null },
    discoveryBanner: {
      style: {}, innerHTML: '',
      querySelectorAll: () => [],
      querySelector(selector) {
        if (selector !== '[data-day-discovery-more]' || !this.innerHTML.includes('data-day-discovery-more')) return null;
        return { addEventListener: (_, run) => { buttons.more = run; } };
      },
    },
    typedNames: [], typedNamesHtml: () => '',
    window: { crypto: webcrypto, SpeakersWhoIsThis: { linesOf: () => [] } },
  };
  journalContext(ctx);
  for (const name of ['speakerCountArgs', 'stopDayDiscoveryPlayback', 'voicePlace', 'renderDayDiscoveryBanner']) {
    vm.runInContext(functionSource(workspace, name), ctx);
  }
  vm.runInContext('renderDayDiscoveryBanner()', ctx);
  const shown = () => (ctx.discoveryBanner.innerHTML.match(/data-cluster-id=/g) || []).length;
  const counts = [shown()];
  buttons.more();
  counts.push(shown());
  buttons.more();
  counts.push(shown());
  check(counts.join() === '8,16,19', `voices show eight at a time: ${counts}`);
  check(!ctx.discoveryBanner.innerHTML.includes('data-day-discovery-more'), 'nothing more to show, so no button');
}

// One quote plays at a time, from its own start to its own end, and leaving
// or pressing again stops it.
function dayDiscoveryPlaysOneQuoteAtATime(workspace) {
  const made = [];
  const ctx = {
    dayDiscoveryPlayback: null,
    Audio: class {
      constructor(url) { this.url = url; this.currentTime = 0; this.playing = false; made.push(this); }
      play() { this.playing = true; return Promise.resolve(); }
      pause() { this.playing = false; }
    },
    window: { crypto: webcrypto },
  };
  journalContext(ctx);
  for (const name of ['setDayDiscoveryButton', 'stopDayDiscoveryPlayback', 'playDayDiscoverySample']) {
    vm.runInContext(functionSource(workspace, name), ctx);
  }
  const button = () => {
    const note = { hidden: true };
    return { note, on: false, classList: { toggle(_, on) { this.owner.on = on; } }, setAttribute() {}, closest: () => ({ querySelector: () => note }) };
  };
  const [first, second] = [button(), button()];
  for (const item of [first, second]) item.classList.owner = item;
  const press = (sample, target) => { ctx.sample = sample; ctx.target = target; vm.runInContext('playDayDiscoverySample(sample, target)', ctx); };
  press({ audio_url: 'a.flac', offset_s: 12, end_s: 15 }, first);
  made[0].onloadedmetadata();
  check(made[0].playing && made[0].currentTime === 12 && first.on, 'a quote plays from its own start');
  made[0].currentTime = 15.3;
  made[0].ontimeupdate();
  check(!made[0].playing && !first.on, 'and stops at its own end');
  press({ audio_url: 'a.flac', offset_s: 12, end_s: 15 }, first);
  press({ audio_url: 'b.flac', offset_s: 0, end_s: null }, second);
  check(!made[1].playing && !first.on && made[2].playing && second.on, 'a second quote stops the first');
  press({ audio_url: 'b.flac', offset_s: 0, end_s: null }, second);
  check(!made[2].playing && !second.on && made.length === 3, 'pressing again stops it');
  press({ audio_url: 'c.flac' }, first);
  made[3].onerror();
  check(!first.on && first.note.hidden === false, 'audio that can\'t play says so beside its quote');
}

// A voice sample with no setting is named by its stream's label, not its id.
function sampleFallsBackToTheLabel() {
  const source = fs.readFileSync(path.join(__dirname, '../assets/speakers/who_is_this.js'), 'utf8');
  const method = functionSource(source.replace('    sampleLabel(sample) {', '    function sampleLabel(sample) {'), 'sampleLabel');
  const format = {};
  runWithJournalCatalog(
    fs.readFileSync(path.join(__dirname, '../assets/static/date_format.js'), 'utf8'),
    { window: format },
  );
  format.JournalFormat.installStreamLabels({ status: 'complete', labels: { device_9e92ab54: 'LABEL-ONE' } });
  const context = { window: format };
  journalContext(context);
  vm.runInContext(method, context);
  const self = { formatDateShort: () => 'DAY' };
  const label = (sample) => vm.runInContext('sampleLabel', context).call(self, sample);
  check(label({ day: '20261016', stream: 'device_9e92ab54' }) === 'DAY · LABEL-ONE', 'a sample with no setting reads its label');
  check(label({ day: '20261016', stream: 'device_9e92ab54', setting: 'kitchen' }) === 'DAY · kitchen', 'a setting still wins');
}

// A sample plays its own words from a recording that holds more, one at a time.
function sheetSamplePlaysItsLine() {
  const source = fs.readFileSync(path.join(__dirname, '../assets/speakers/who_is_this.js'), 'utf8');
  const bodies = ['playSample(sample, button, row)', 'stopSample()'].map((head) => {
    const name = head.slice(0, head.indexOf('('));
    return functionSource(source.replace(`    ${head} {`, `    function ${head} {`), name);
  });
  const made = [];
  class Audio {
    constructor(url) { Object.assign(this, { url, playing: false, currentTime: 0 }); made.push(this); }
    play() { this.playing = true; return Promise.resolve(); }
    pause() { this.playing = false; }
  }
  const context = { Audio, drawPlay: (button, on) => { button.on = on; } };
  journalContext(context);
  vm.runInContext(bodies.join('\n'), context);
  const self = { playback: null, markSampleUnavailable: (row) => { row.failed = true; } };
  self.stopSample = () => vm.runInContext('stopSample', context).call(self);
  const row = () => ({ failed: false, querySelector: () => null });
  const press = (sample, button, at = row()) => vm.runInContext('playSample', context).call(self, sample, button, at);
  const [first, second] = [{}, {}];
  press({ audio_url: 'a.flac', offset_s: 190, end_s: 194 }, first);
  made[0].onloadedmetadata();
  check(made[0].playing && first.on && made[0].currentTime === 190, 'it starts at its words, not at the start of the recording');
  made[0].currentTime = 193;
  made[0].ontimeupdate();
  check(made[0].playing, 'it plays them to the end');
  made[0].currentTime = 194.3;
  made[0].ontimeupdate();
  check(!made[0].playing && !first.on, 'and stops there');
  press({ audio_url: 'a.flac', offset_s: 190, end_s: 194 }, first);
  press({ audio_url: 'b.flac', offset_s: 0, end_s: null }, second);
  check(!made[1].playing && !first.on && made[2].playing && second.on, 'a second sample stops the first');
  press({ audio_url: 'b.flac', offset_s: 0, end_s: null }, second);
  check(!made[2].playing && !second.on && made.length === 3, 'pressing again stops it');
  const broken = row();
  press({ audio_url: 'c.flac' }, first, broken);
  made[3].onerror();
  check(!first.on && broken.failed, 'one that can\'t play says so on its own row');
}

// ---- a pick from a select, on a phone that blurs it late

// The contract cases' page (a document with focus and events, a clock the
// cases move, the view contract and its read store), loaded apart from them.
function contractPage() {
  const file = path.join(__dirname, 'speakers_contract_dom.js');
  const body = `${fs.readFileSync(file, 'utf8')}\nreturn { makePage, settle, journal, review, DAY, ORIGIN, Element };`;
  const kit = new Function('require', 'module', 'exports', '__dirname', '__filename', body)(require, { exports: {} }, {}, __dirname, file);
  if (!Object.getOwnPropertyDescriptor(kit.Element.prototype, 'nextElementSibling')) {
    Object.defineProperty(kit.Element.prototype, 'nextElementSibling', {
      get() {
        const kids = this.parentNode ? this.parentNode.children : [];
        const at = kids.indexOf(this);
        return at >= 0 ? kids[at + 1] || null : null;
      },
    });
  }
  return kit;
}

async function pickCase(name, fn) {
  try {
    await fn();
  } catch (error) {
    error.message = `${name}: ${error.message}`;
    throw error;
  }
  cases += 1;
}

// iOS, after a pick: the change with the select still focused...
function pick(p, select, value) {
  select.focus();
  assert.ok(p.doc.activeElement === select, 'the select has focus before the pick');
  select.value = value;
  p.doc.dispatch(select, { type: 'change' });
}

// ...then, as its menu closes, a blur with nothing pressed in the page.
function lateBlur(p, select, { moveFocus = true } = {}) {
  if (moveFocus) p.doc.activeElement = p.doc.body;
  select.fire({ type: 'blur', target: select, bubbles: false, preventDefault() {}, stopPropagation() {} });
  p.doc.dispatch(select, { type: 'focusout' });
}

// The document's capture listeners of the kinds a wait listens for.
function captureListeners(p) {
  let n = 0;
  for (const type of ['pointerdown', 'touchstart', 'mousedown', 'keydown']) {
    n += (p.doc.listeners.get(type) || []).filter((l) => l.capture).length;
  }
  return n;
}

async function selectLandingCases(manifestDir) {
  const kit = contractPage();
  const workspace = fs.readFileSync(path.join(manifestDir, 'assets/speakers/workspace.html'), 'utf8');
  const script = workspace.slice(workspace.lastIndexOf('<script>') + '<script>'.length, workspace.lastIndexOf('</script>'));
  const markup = workspace.slice(0, workspace.indexOf('<script src="/app/speakers/static/who_is_this.js">'))
    .replace(/<style>[\s\S]*?<\/style>/g, '')
    .replace(/<script[^>]*><\/script>/g, '')
    .replace(/<link[^>]*>/g, '');
  const whoIsThis = fs.readFileSync(path.join(manifestDir, 'assets/speakers/who_is_this.js'), 'utf8');
  const copy = readCopyTable(path.join(manifestDir, 'assets/speakers/copy.json'));
  const focusJs = fs.readFileSync(path.join(manifestDir, 'assets/static/focus.js'), 'utf8');
  const env = { manifestDir, script, markup, whoIsThis, copy };
  const sorts = copy.SPK_OVERVIEW_KNOWN_VOICES_SORTS;
  assert.ok(sorts.length >= 2, 'there are sorts to pick between');

  // Known voices to sort, so the sort stays shown.
  const known = { speakers: [{ entity_id: 'ada', name: 'Ada', embedding_count: 2, segment_count: 2, intra_cosine_p25: 0.9, usable: true }] };
  const answers = (url, opts) => (new URL(url, kit.ORIGIN).pathname === '/app/speakers/api/speakers/known' ? structuredClone(known) : kit.journal(copy)(url, opts));

  // The page as it ships: the shell's focus helpers, on the page's clock, before the view.
  async function boot(address) {
    const p = kit.makePage(env, address, { answers });
    vm.runInContext(focusJs, p.context, { filename: 'focus.js' });
    p.loadScripts();
    p.place();
    await p.mount();
    p.startRouter();
    await kit.settle();
    return p;
  }
  async function dayWithSentences() {
    const p = await boot(`/app/speakers/${kit.DAY}`);
    p.byId('spkSegmentList').querySelectorAll('.spk-segment')[0].click();
    await kit.settle();
    return p;
  }
  const line = (p, id) => p.q(`.spk-sentence[data-id="${id}"]`);
  const search = (p, id) => line(p, id).querySelector('.spk-line-search');
  const people = (p, id) => line(p, id).querySelectorAll('.spk-line-option').map((option) => option.dataset.entityId);
  const press = (p, target, key) => p.doc.dispatch(target, { type: 'keydown', key });

  await pickCase('a day: a line\'s search takes focus, narrows as it is typed in, and is worked from the keyboard', async () => {
    const p = await dayWithSentences();
    const who = line(p, 1).querySelector('.spk-line-who');
    who.click();
    assert.strictEqual(who.getAttribute('aria-expanded'), 'true');
    assert.ok(p.doc.activeElement === search(p, 1), 'focus is in the search');
    assert.deepStrictEqual(people(p, 1).sort(), ['ada', 'owner'], 'a short list is shown whole');
    search(p, 1).value = 'AD';
    p.doc.dispatch(search(p, 1), { type: 'input' });
    assert.deepStrictEqual(people(p, 1), ['ada']);
    press(p, search(p, 1), 'ArrowDown');
    assert.strictEqual(p.doc.activeElement.dataset.entityId, 'ada');
    press(p, p.doc.activeElement, 'ArrowUp');
    assert.ok(p.doc.activeElement === search(p, 1), 'and back up to the search');
    press(p, search(p, 1), 'Enter');
    assert.strictEqual(search(p, 1), null, 'a pick closes the search');
    assert.strictEqual(who.dataset.value, 'ada');
    assert.strictEqual(who.getAttribute('aria-expanded'), 'false');
    assert.ok(p.doc.activeElement === line(p, 1).querySelector('.spk-apply-btn'), 'focus is on the button that applies it');
  });

  await pickCase('a day: escape closes a line\'s search with nothing picked, and one search is open at a time', async () => {
    const p = await dayWithSentences();
    const who = line(p, 1).querySelector('.spk-line-who');
    who.click();
    line(p, 2).querySelector('.spk-line-who').click();
    assert.strictEqual(search(p, 1), null, 'the other line\'s search closed');
    who.click();
    press(p, search(p, 1), 'Escape');
    assert.strictEqual(search(p, 1), null);
    assert.ok(!who.dataset.value);
    assert.ok(p.doc.activeElement === who, 'focus is back on its button');
  });

  await pickCase('a day: a search half typed stays open, with its words and focus, when the lines are drawn again', async () => {
    const p = await dayWithSentences();
    line(p, 1).querySelector('.spk-line-who').click();
    const typed = search(p, 1);
    typed.value = 'ad';
    p.doc.dispatch(typed, { type: 'input' });
    const before = line(p, 1);
    p.q('.spk-filter-btn[data-filter="needs_review"]').click();
    await kit.settle();
    assert.ok(line(p, 1) !== before, 'the lines were drawn again');
    assert.strictEqual(search(p, 1)?.value, 'ad');
    assert.deepStrictEqual(people(p, 1), ['ada']);
    assert.strictEqual(line(p, 1).querySelector('.spk-line-who').getAttribute('aria-expanded'), 'true');
    assert.ok(p.doc.activeElement === search(p, 1), 'focus is still in it');
  });

  const sortReads = (p, sort) => p.reads(`/app/speakers/api/speakers/known?sort=${encodeURIComponent(sort)}`).length;

  await pickCase('the overview: a sort picked on a phone keeps focus through the menu\'s late blur', async () => {
    const p = await boot('/app/speakers/');
    const sortSelect = p.byId('spkKnownSort');
    assert.ok(sortSelect && !sortSelect.hidden, 'the sort is shown');
    pick(p, sortSelect, sorts[1]);
    p.clock.advance(865);
    lateBlur(p, sortSelect);
    p.clock.advance(0);
    assert.ok(p.doc.activeElement === sortSelect, 'focus is back on the sort');
  });

  await pickCase('the overview: a sort picked where the select keeps focus leaves nothing behind', async () => {
    const p = await boot('/app/speakers/');
    const sortSelect = p.byId('spkKnownSort');
    const held = JSON.stringify(p.view.ctx.held());
    const capture = captureListeners(p);
    pick(p, sortSelect, sorts[1]);
    p.clock.advance(2000);
    await kit.settle();
    assert.ok(p.doc.activeElement === sortSelect, 'focus is untouched');
    assert.ok(JSON.stringify(p.view.ctx.held()) === held, 'the view holds what it held before the pick');
    assert.ok(captureListeners(p) === capture, 'no capture listener is left on the document');
  });

  // The reads are counted before the landing is asserted, so a page that
  // doesn't land still shows how many it sent.
  await pickCase('the overview: the list drawn again before the late blur, the landing finds the same sort, and one read per pick', async () => {
    const p = await boot('/app/speakers/');
    const sortSelect = p.byId('spkKnownSort');
    const landed = [];
    for (const sort of [sorts[1], sorts[0]]) {
      const before = sortReads(p, sort);
      const card = p.q('.spk-known-card');
      pick(p, sortSelect, sort);
      await kit.settle();
      assert.ok(sortReads(p, sort) === before + 1, 'the pick reads its sort once');
      assert.ok(card && p.q('.spk-known-card') && p.q('.spk-known-card') !== card, 'the list is drawn again');
      p.clock.advance(865);
      lateBlur(p, sortSelect);
      p.clock.advance(0);
      landed.push(p.doc.activeElement === sortSelect);
      p.clock.advance(2000);
      await kit.settle();
      assert.ok(sortReads(p, sort) === before + 1, 'the landing reads nothing');
    }
    assert.ok(landed[0] && landed[1], 'each landing finds the same sort');
  });

  await pickCase('the overview: the list drawn again after the late blur keeps focus on the same sort, and one read per pick', async () => {
    const p = await boot('/app/speakers/');
    const sortSelect = p.byId('spkKnownSort');
    const before = sortReads(p, sorts[1]);
    p.holds.push((call) => call.url.startsWith('/app/speakers/api/speakers/known'));
    pick(p, sortSelect, sorts[1]);
    await kit.settle();
    const out = p.calls.find((call) => call.url.startsWith('/app/speakers/api/speakers/known') && !call.settled);
    assert.ok(out, 'the sort\'s read is out');
    p.clock.advance(865);
    lateBlur(p, sortSelect);
    p.clock.advance(0);
    const landed = p.doc.activeElement === sortSelect;
    const card = p.q('.spk-known-card');
    p.holds.length = 0;
    out.answer(known);
    await kit.settle();
    assert.ok(card && p.q('.spk-known-card') !== card, 'the list is drawn again');
    p.clock.advance(2000);
    await kit.settle();
    assert.ok(sortReads(p, sorts[1]) === before + 1, 'one read for the pick, none from the landing');
    assert.ok(landed, 'focus is back on the sort');
    assert.ok(p.doc.activeElement === sortSelect, 'the list drawn again leaves focus on the same sort');
  });

  async function removeSecondSample(refresh) {
    const p = await boot('/app/speakers/');
    assert.strictEqual(
      p.calls.filter((c) => c.url.includes('/voice-samples')).length,
      0,
      'known voices overview fetches zero voice samples up front'
    );
    const firstCard = p.q('.spk-known-card');
    assert.ok(firstCard, 'known voice card renders');
    const entityId = firstCard.getAttribute('data-spk-entity-id');
    const samplesLink = firstCard.querySelector('.spk-samples-link');
    assert.ok(
      samplesLink && samplesLink.getAttribute('href').includes('/app/entities?tab=voice#'),
      'all samples link routes directly to entity voice tab'
    );

    const listenBtn = firstCard.querySelector('[data-spk-listen]');
    assert.ok(listenBtn, 'listen toggle renders on known voice card');
    let sampleList = [
      { key: 'k1', day: '20261120', stream: 'watch', stream_layout: 'named', segment_key: '085000_120', source: 'audio', sentence_id: 1, removed: false, audio_url: '/app/speakers/api/serve_audio/20261120/watch/085000_120/audio.flac', text: 'first clip quote', offset_s: 1.0, end_s: 3.5, duration_s: 2.5 },
      { key: 'k2', day: '20261121', stream: 'mac', stream_layout: 'named', segment_key: '101500_120', source: 'audio', sentence_id: 2, removed: false, audio_url: '/app/speakers/api/serve_audio/20261121/mac/101500_120/audio.flac', text: 'second clip quote', offset_s: 2.0, end_s: 4.0, duration_s: 2.0 },
    ];
    p.holds.push((call) => call.url.includes('/voice-samples'));
    listenBtn.click();
    await kit.settle();
    const fetchCall = p.calls.find((c) => c.url.includes('/voice-samples') && !c.settled);
    assert.ok(fetchCall && fetchCall.url.includes('hydrate=1'), 'clicking listen fetches hydrated samples lazily');
    fetchCall.answer({ total: sampleList.length, cursor: null, items: sampleList });
    await kit.settle();

    const expanded = p.q('.spk-known-card--expanded');
    assert.ok(expanded, 'card expands inline');
    assert.ok(expanded.textContent.includes('first clip quote'), 'first spoken quote renders');
    expanded.querySelector('[data-spk-step][data-dir="1"]').click();
    await kit.settle();
    assert.ok(p.q('.spk-known-card--expanded').textContent.includes('second clip quote'), 'stepping advances to next sample');

    // Removing opens inline confirm before posting
    p.q('.spk-known-card--expanded [data-spk-ask-remove]').click();
    await kit.settle();
    assert.strictEqual(p.calls.filter((c) => c.url.endsWith('/voice-samples/remove')).length, 0, 'remove asks inline first');
    p.q('.spk-known-card--expanded [data-spk-confirm-remove]').click();
    await kit.settle();
    const removeCall = p.calls.find((c) => c.url.endsWith('/voice-samples/remove') && !c.settled);
    assert.ok(removeCall, 'confirming posts sample removal');
    const removePayload = typeof removeCall.body === 'string' ? JSON.parse(removeCall.body) : removeCall.body;
    assert.strictEqual(removePayload?.key, 'k2', 'posts the currently viewed sample key');
    assert.ok(expanded.querySelector('.spk-dots'));
    const isKnown = (call) => call.url.startsWith('/app/speakers/api/speakers/known?');
    assert.strictEqual(p.calls.filter(isKnown).length, 1);
    p.holds.push(isKnown);
    removeCall.answer({ removed: 1 });
    await kit.settle();
    const reads = p.calls.filter(isKnown);
    assert.strictEqual(reads.length, 2, 'removal refreshes matching even with a sample left');
    reads[1].answer(refresh || { error: 'read failed' }, refresh ? 200 : 500);
    await kit.settle();
    return p;
  }

  await pickCase('known voices: removing the only matching sample leaves the remaining sample playable', async () => {
    const p = await removeSecondSample({ speakers: [{ ...known.speakers[0], usable: false, embedding_count: 1 }] });
    assert.ok(!p.q('.spk-known-card .spk-dots'));
    assert.ok(p.q('.spk-known-card').textContent.includes('not used for voice matching'));
    assert.ok(p.q('.spk-known-card--expanded').textContent.includes('first clip quote'), 'remaining sample stays visible after removal');
  });

  await pickCase('known voices: removing a sample keeps the refreshed similarity when matching remains available', async () => {
    const p = await removeSecondSample({ speakers: [{ ...known.speakers[0], embedding_count: 1, intra_cosine_p25: null }] });
    assert.ok(p.q('.spk-known-card--expanded').textContent.includes(copy.SPK_OVERVIEW_COHESION_UNMEASURED));
  });

  await pickCase('known voices: a failed refresh after removal stays visible through filtering', async () => {
    const p = await removeSecondSample(null);
    const container = p.byId('spkKnownVoices');
    assert.ok(container.querySelector('.surface-state--error'));
    const filter = p.byId('spkKnownFilter');
    filter.value = 'ada';
    p.doc.dispatch(filter, { type: 'input' });
    await kit.settle();
    assert.ok(container.querySelector('.surface-state--error'));
    assert.ok(!p.q('.spk-known-card'));
  });
}

// Empty-state headings in renderSegmentList render the day-neutral keys for
// both today and a past calendar day, with and without a speaker filter.
function emptySegmentHeadingsHoldForPastAndCurrentDays(workspace, manifestDir) {
  const copy = readCopyTable(path.join(manifestDir, 'assets/speakers/copy.json'));
  const today = (() => {
    const d = new Date();
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}${m}${day}`;
  })();
  const pastDay = '20260401';
  const expectedNoSpeakers = (() => {
    const probe = {};
    journalContext(probe);
    return probe.window.JournalI18n.render('journal.window.speakers.window.explanation.no.speakers.discovered.today');
  })();
  const expectedNoSegmentsDesc = (() => {
    const probe = {};
    journalContext(probe);
    return probe.window.JournalI18n.render('journal.window.speakers.window.explanation.no.speaker.segments.found.for.this');
  })();

  for (const [label, dayKey] of [['past day', pastDay], ['today', today]]) {
    for (const [filterLabel, filterValue] of [['unfiltered', null], ['filtered', 'speaker-1']]) {
      let captured = null;
      const header = { textContent: '' };
      const detailPanel = { hidden: false };
      const segmentList = { innerHTML: '' };
      const ctx = {
        segments: [],
        currentDay: dayKey,
        speakerFilter: filterValue,
        SPK_COPY: copy,
        detailPanel,
        segmentList,
        document: { querySelector: (sel) => (sel === '.spk-segments-header' ? header : null) },
        segmentHeaderLabel: () => `segments (${dayKey})`,
        window: {
          ConveyIcons: { svg: (name) => `<svg data-icon="${name}"></svg>` },
          SurfaceState: {
            empty(opts) {
              captured = opts;
              return `<div class="surface-state--empty">${opts.heading}</div>`;
            },
          },
        },
      };
      journalContext(ctx);
      vm.runInContext(functionSource(workspace, 'renderSegmentList'), ctx);
      vm.runInContext('renderSegmentList()', ctx);
      check(detailPanel.hidden === true, `${label} (${filterLabel}): empty list hides detail panel`);
      check(captured !== null, `${label} (${filterLabel}): renders empty state`);
      if (filterValue) {
        check(
          captured.heading === copy.SPK_FILTER_NO_SEGMENTS_TODAY,
          `${label} (${filterLabel}): filtered empty heading uses SPK_FILTER_NO_SEGMENTS_TODAY`,
        );
        check(captured.desc === '', `${label} (${filterLabel}): filtered empty state omits unfiltered description`);
      } else {
        check(
          captured.heading === expectedNoSpeakers,
          `${label} (${filterLabel}): unfiltered empty heading uses no.speakers.discovered.today`,
        );
        check(
          captured.desc === expectedNoSegmentsDesc,
          `${label} (${filterLabel}): unfiltered empty state keeps its day description`,
        );
      }
      check(header.textContent === `segments (${dayKey})`, `${label} (${filterLabel}): updates segment list header`);
    }
  }
}

async function main() {
  const manifestDir = process.argv[2];
  if (!manifestDir) throw new Error('manifest directory required');
  const workspacePath = path.join(manifestDir, 'assets/speakers/workspace.html');
  const workspace = fs.readFileSync(workspacePath, 'utf8');

  check(workspace.length > 0, 'workspace.html exists and is readable');

  const scriptStart = workspace.lastIndexOf('<script>') + '<script>'.length;
  const scriptEnd = workspace.lastIndexOf('</script>');
  check(scriptStart >= '<script>'.length && scriptEnd > scriptStart, 'workspace contains script tags');

  const scriptContent = workspace.slice(scriptStart, scriptEnd);
  new vm.Script(scriptContent, { filename: 'speakers-workspace.js' });
  check(true, 'the complete Speakers workspace script parses without syntax error');

  // Verify key contract behaviors in the script source:
  check(workspace.includes('SPK_ACTION_SET_ASIDE'), 'workspace references SPK_ACTION_SET_ASIDE');
  check(workspace.includes('SPK_PLAY_FROM_HERE_LABEL'), 'workspace references SPK_PLAY_FROM_HERE_LABEL');
  check(workspace.includes('/app/speakers/api/owner/set-aside'), 'workspace references set-aside endpoint');
  check(workspace.includes('/app/speakers/api/owner/confirm'), 'workspace references confirm endpoint');
  check(workspace.includes('/app/speakers/api/owner/reject'), 'workspace references reject endpoint');
  check(workspace.includes('revokeObjectURL'), 'workspace handles audio error cleanup with revokeObjectURL');
  check(workspace.includes('/app/speakers/api/owner/undo'), 'workspace references undo endpoint');
  check(workspace.includes('/app/speakers/api/owner/rebuild'), 'workspace references rebuild endpoint for redo');

  const dayScript = functionSource(workspace, 'runDay');
  check(dayScript.includes('function recentDayKeys'), 'the day script holds the owner-voice flow');
  new vm.Script(dayScript, { filename: 'speakers-day.js' });
  check(true, 'the Speakers day script parses without syntax error');
  await teachingReachesPastDays(workspace);
  await overviewFailuresStayUnavailable(workspace);
  await voiceStreamsReadAsLabels(workspace);
  await ownerVoiceAndPropagationBehaviors(workspace, manifestDir);
  await aListRefreshKeepsTheOpenRecordingsPanel(workspace);
  emptySegmentHeadingsHoldForPastAndCurrentDays(workspace, manifestDir);
  linesToReviewOpenAtOnce(workspace);
  dayDiscoveryPlaysOneQuoteAtATime(workspace);
  onlyNamedLinesCountAsNamed(workspace);
  voiceQualityIsOneSentence(workspace);
  unnamedVoicesShowAFewAtATime(workspace);
  await statementHandoffResolvesFromThePageContext(workspace);
  sampleFallsBackToTheLabel();
  sheetSamplePlaysItsLine();
  await selectLandingCases(manifestDir);
  cases += await require('./speakers_contract_dom.js')(manifestDir);
  cases += await require('./speakers_writes_dom.js')(manifestDir);

  console.log(`DOM CASES: ${cases} passed`);
}

main().catch((error) => {
  console.error(error);
  process.exit(1);
});
