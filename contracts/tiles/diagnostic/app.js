// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Tile diagnostics client application.
// Uses bundled ./lib/solstone-tile.js verbatim, strict textContent rendering,
// zero browser storage, zero console dumps, and owner-initiated journal diagnostics.

import { connect } from './lib/solstone-tile.js';
import {
  ALL_EXPECTED_OPS,
  JOURNAL_READ_OPS,
  TEMP_PREF_KEY,
  TEMP_PREF_PREFIX,
  buildReadParams,
  buildThumbnailPlan,
  classifyConnectionOutcome,
  classifyCoverage,
  createTrackedLoader,
  describeErrorCode,
  formatDurationSeconds,
  formatOptionalNumber,
  inspectCapabilities,
  localTodayIso,
  shiftIsoDate,
  validateDateRange
} from './lib/diagnostics.js';

const TABS = ['overview', 'reads', 'store', 'thumbnails', 'probes'];

const PROBE_DEFS = [
  {
    id: 'invalid-dates',
    label: 'invalid date range',
    description: 'sends activities with from date after to date; expects error code invalid.',
    expectedCodes: ['invalid']
  },
  {
    id: 'stale-handle',
    label: 'stale record handle',
    description: 'calls host.openRecord with an invalid handle; expects error code not_available.',
    expectedCodes: ['not_available']
  },
  {
    id: 'bad-cursor',
    label: 'invalid or expired cursor',
    description: 'sends facets with a bogus cursor; expects expired_continuation or invalid.',
    expectedCodes: ['expired_continuation', 'invalid']
  },
  {
    id: 'full-media',
    label: 'unsupported full media variant',
    description: 'requests media with variant full; expects state unsupported, unavailable, or error not_available / invalid.',
    expectedStates: ['unsupported', 'unavailable'],
    expectedCodes: ['not_available', 'invalid']
  },
  {
    id: 'oversized-store-key',
    label: 'oversized store key',
    description: 'sends store.put with a 140-character key (limit 128); expects invalid or quota.',
    expectedCodes: ['invalid', 'quota']
  },
  {
    id: 'empty-search',
    label: 'empty search query',
    description: 'sends search with an empty query string; expects error code invalid.',
    expectedCodes: ['invalid']
  }
];

const state = {
  api: null,
  tracker: null,
  connection: {
    state: 'connecting',
    code: null,
    unexpectedFallback: false
  },
  activeTab: 'overview',
  datesSetFromJournal: false,
  facets: [],
  entities: [],
  selectedEntityRef: null,
  mediaRefs: [],
  selectedMediaRef: null,
  liveHandles: new Map(),
  reads: new Map(),
  storeSeq: 0,
  store: {
    status: 'idle',
    steps: [],
    usedKeys: null,
    usedBytes: null,
    lastValue: null,
    lastKeys: null
  },
  thumbs: {
    status: 'idle',
    running: false,
    completed: 0,
    total: 24,
    loaded: 0,
    unavailable: 0,
    errors: 0,
    peak: 0,
    inFlight: 0,
    dispatched: 0,
    planMode: null,
    uniqueRefs: 0,
    navPings: 0,
    lastNavPingMs: null,
    slots: []
  },
  probes: new Map(),
  openRecord: {
    status: 'idle',
    message: 'no live handles loaded yet. run journal reads to gather handles.',
    lastCode: null
  },
  suiteRunning: false
};

for (const def of JOURNAL_READ_OPS) {
  state.reads.set(def.name, createEmptyReadState());
}
for (const def of PROBE_DEFS) {
  state.probes.set(def.id, {
    status: 'idle',
    summary: 'not run yet.',
    detail: null,
    durationMs: null
  });
}

function createEmptyReadState() {
  return {
    status: 'idle',
    coverage: null,
    returned: null,
    pageNumber: 0,
    hasMore: false,
    nextCursor: null,
    lastParams: null,
    durationMs: null,
    result: null,
    errorCode: null,
    summary: 'not run yet.',
    samples: [],
    truncatedCount: 0,
    mediaPreview: null
  };
}

function el(tag, attrs = {}, children = []) {
  const node = document.createElement(tag);
  for (const [key, val] of Object.entries(attrs)) {
    if (val == null || val === false) continue;
    if (key === 'className') {
      node.className = val;
    } else if (key === 'text') {
      node.textContent = val;
    } else if (key === 'dataset' && typeof val === 'object') {
      for (const [dk, dv] of Object.entries(val)) {
        if (dv != null) node.dataset[dk] = String(dv);
      }
    } else if (key.startsWith('on') && typeof val === 'function') {
      node.addEventListener(key.slice(2).toLowerCase(), val);
    } else {
      node.setAttribute(key, val === true ? '' : String(val));
    }
  }
  const list = Array.isArray(children) ? children : [children];
  for (const child of list) {
    if (child == null || child === false) continue;
    if (typeof child === 'string' || typeof child === 'number') {
      node.appendChild(document.createTextNode(String(child)));
    } else {
      node.appendChild(child);
    }
  }
  return node;
}

function clearChildren(node) {
  while (node.firstChild) {
    node.removeChild(node.firstChild);
  }
}

function $(id) {
  return document.getElementById(id);
}

function nowMs() {
  return typeof performance !== 'undefined' && typeof performance.now === 'function'
    ? performance.now()
    : Date.now();
}

function countWord(n, singular, plural = `${singular}s`) {
  return `${n} ${n === 1 ? singular : plural}`;
}

function getInputs() {
  return {
    from: $('date-from').value.trim(),
    to: $('date-to').value.trim(),
    facet: $('facet-select').value,
    limit: Number($('limit-select').value || '50'),
    group_by: $('groupby-select').value || 'day',
    q: $('search-query').value.trim()
  };
}

function showFeedback(text) {
  const node = $('action-feedback');
  if (!text) {
    node.classList.add('hidden');
    node.textContent = '';
    return;
  }
  node.textContent = text;
  node.classList.remove('hidden');
}

function updateControlsValidation() {
  const inputs = getInputs();
  const today = state.api?.ready?.context?.today || null;
  const check = validateDateRange(inputs.from, inputs.to, today);
  const errNode = $('controls-error');
  if (!check.ok) {
    errNode.textContent = check.message;
    errNode.classList.remove('hidden');
    return check;
  }
  if (check.warning) {
    errNode.textContent = check.warning;
    errNode.classList.remove('hidden');
  } else {
    errNode.textContent = '';
    errNode.classList.add('hidden');
  }
  return check;
}

function setDates(from, to) {
  if (from) $('date-from').value = from;
  if (to) $('date-to').value = to;
  updateControlsValidation();
}

function applyRangePreset(daysBack) {
  const anchor = state.api?.ready?.context?.today || localTodayIso();
  const start = daysBack === 0 ? anchor : shiftIsoDate(anchor, -daysBack);
  setDates(start || anchor, anchor);
  showFeedback(`dates set to ${start || anchor} through ${anchor}.`);
}

function isConnected() {
  return state.connection.state === 'connected' && Boolean(state.api);
}

function requireConnected(actionName) {
  if (isConnected()) return true;
  if (state.connection.state === 'fallback') {
    showFeedback(`cannot run ${actionName}: unexpected fallback occurred when connecting. click retry connection first.`);
  } else if (state.connection.state === 'error') {
    showFeedback(`cannot run ${actionName}: journal connection failed. click retry connection first.`);
  } else {
    showFeedback(`cannot run ${actionName} in standalone view. open this tile in the solstone app to connect to your journal.`);
  }
  renderSuiteSummary();
  return false;
}

function chipClassForTone(tone) {
  switch (tone) {
    case 'ok':
      return 'state-chip state-ok';
    case 'warn':
      return 'state-chip state-warn';
    case 'error':
      return 'state-chip state-error';
    case 'action':
      return 'state-chip state-action';
    default:
      return 'state-chip state-neutral';
  }
}

function markClassForTone(tone) {
  switch (tone) {
    case 'ok':
      return 'state-mark mark-ok';
    case 'warn':
      return 'state-mark mark-warn';
    case 'error':
      return 'state-mark mark-error';
    default:
      return 'state-mark mark-idle';
  }
}

function registerHandle(handle, op, kind, title, day) {
  if (typeof handle !== 'string' || !handle) return;
  if (!state.liveHandles.has(handle)) {
    state.liveHandles.set(handle, {
      handle,
      op,
      kind,
      title: title || kind,
      day: day || ''
    });
  }
}

function registerMediaRef(ref, label, source, priority) {
  if (typeof ref !== 'string' || !ref) return;
  const existing = state.mediaRefs.find(item => item.ref === ref);
  if (existing) {
    if (priority < existing.priority) {
      existing.priority = priority;
      existing.source = source;
      existing.label = label || existing.label;
    }
  } else {
    state.mediaRefs.push({ ref, label: label || source, source, priority });
  }
  state.mediaRefs.sort((a, b) => a.priority - b.priority);
  if (!state.selectedMediaRef && state.mediaRefs.length > 0) {
    state.selectedMediaRef = state.mediaRefs[0].ref;
  }
}

let generation = 0;

function showSessionNotice(message) {
  const banner = $('session-notice');
  if (!message) {
    banner.classList.add('hidden');
    $('session-notice-text').textContent = '';
    return;
  }
  $('session-notice-text').textContent = message;
  banner.classList.remove('hidden');
}

function renderConnection() {
  const banner = $('connection-banner');
  const mark = $('connection-mark');
  const title = $('connection-title');
  const detail = $('connection-detail');
  const meta = $('connection-meta');
  const standalonePanel = $('standalone-panel');
  const discoverChip = $('discover-chip');

  const conn = state.connection;
  banner.dataset.connectionState = conn.state;

  if (conn.state === 'connecting') {
    banner.className = 'verdict-card verdict-neutral';
    mark.className = markClassForTone('neutral');
    title.textContent = 'checking journal connection...';
    detail.textContent = 'asking this view whether a journal connection is available.';
    meta.textContent = '';
    standalonePanel.classList.add('hidden');
    discoverChip.className = chipClassForTone('neutral');
    discoverChip.textContent = 'checking';
  } else if (conn.state === 'connected' && state.api?.ready) {
    const ready = state.api.ready;
    const caps = inspectCapabilities(ready);
    const transportLabel =
      state.tracker?.probe?.transport === 'solstone.js'
        ? 'direct app module'
        : 'tile data bridge';
    const ctx = ready.context || {};

    if (caps.complete) {
      banner.className = 'verdict-card verdict-connected';
      mark.className = markClassForTone('ok');
      title.textContent = 'connected to your journal';
      detail.textContent = `all ${caps.totalExpected} expected protocol operations are available in this session.`;
      discoverChip.className = chipClassForTone('ok');
      discoverChip.textContent = `${caps.presentCount}/${caps.totalExpected} ops`;
    } else {
      banner.className = 'verdict-card verdict-warn';
      mark.className = markClassForTone('warn');
      title.textContent = 'connected with limited operations';
      detail.textContent = `${caps.presentCount} of ${caps.totalExpected} expected operations are advertised. missing: ${caps.missing.join(', ')}.`;
      discoverChip.className = chipClassForTone('warn');
      discoverChip.textContent = `${caps.presentCount}/${caps.totalExpected} ops`;
    }

    const parts = [
      `today: ${ctx.today || 'unknown'}`,
      `timezone: ${ctx.timezone || 'unknown'}`,
      `transport: ${transportLabel}`
    ];
    meta.textContent = parts.join(' · ');
    standalonePanel.classList.add('hidden');
  } else if (conn.state === 'standalone') {
    banner.className = 'verdict-card verdict-neutral';
    mark.className = markClassForTone('neutral');
    title.textContent = 'not connected (standalone view)';
    detail.textContent = 'no journal bridge is available here. open this tile in the solstone app to run checks against your journal.';
    meta.textContent = 'bridge module: absent · checks cannot pass while disconnected';
    standalonePanel.classList.remove('hidden');
    discoverChip.className = chipClassForTone('neutral');
    discoverChip.textContent = 'disconnected';
  } else if (conn.state === 'fallback') {
    const errInfo = describeErrorCode(conn.code);
    banner.className = 'verdict-card verdict-warn';
    mark.className = markClassForTone('warn');
    title.textContent = 'unexpected fallback: journal bridge did not connect';
    detail.textContent = `the tile bridge loaded (${state.tracker?.probe?.transport || 'present'}), so this view expected a live journal, but discovery failed (${errInfo.label}).`;
    meta.textContent = `error code: ${conn.code || 'unknown'} · ${errInfo.recovery}`;
    standalonePanel.classList.add('hidden');
    discoverChip.className = chipClassForTone('warn');
    discoverChip.textContent = 'fallback';
  } else {
    const errInfo = describeErrorCode(conn.code);
    banner.className = 'verdict-card verdict-danger';
    mark.className = markClassForTone('error');
    title.textContent = `connection failed (${errInfo.label})`;
    detail.textContent = errInfo.recovery;
    meta.textContent = `error code: ${conn.code || 'unknown'}`;
    standalonePanel.classList.add('hidden');
    discoverChip.className = chipClassForTone('error');
    discoverChip.textContent = 'failed';
  }

  renderDiscoveryDetails();
  renderSuiteSummary();
}

function renderDiscoveryDetails() {
  const facts = $('discover-facts');
  const opsList = $('ops-list');
  const summary = $('discover-summary');
  const foldSummary = $('ops-fold-summary');
  clearChildren(facts);
  clearChildren(opsList);

  const ready = state.api?.ready;
  if (!ready) {
    summary.textContent =
      state.connection.state === 'standalone'
        ? 'standalone view: no discovery payload.'
        : state.connection.state === 'fallback'
          ? 'discovery did not return a live session even though a tile bridge loaded.'
          : 'no active discovery payload yet.';
    foldSummary.textContent = 'available operations (0)';
    return;
  }

  const caps = inspectCapabilities(ready);
  const storeCaps = ready.capabilities?.store || {};
  const ctx = ready.context || {};
  summary.textContent = 'session capabilities and byte limits returned by sys.discover.';

  const factPairs = [
    ['protocol', `${ready.proto} v${ready.v}`],
    ['journal today', ctx.today || 'not set'],
    ['timezone', ctx.timezone || 'not set'],
    ['transport', state.tracker?.probe?.transport || 'unknown'],
    ['operations', `${caps.presentCount}/${caps.totalExpected} expected (${caps.ops.length} total)`],
    ['max message', formatOptionalNumber(ready.capabilities?.max_message_bytes, 'B')],
    ['max page', formatOptionalNumber(ready.capabilities?.max_page_bytes, 'B')],
    ['max thumbnail', formatOptionalNumber(ready.capabilities?.max_thumbnail_raw_bytes, 'B')],
    ['store limits', `${formatOptionalNumber(storeCaps.max_keys)} keys · ${formatOptionalNumber(storeCaps.max_total_bytes, 'B')}`]
  ];

  for (const [label, value] of factPairs) {
    facts.appendChild(
      el('div', { className: 'fact-item' }, [
        el('dt', { text: label }),
        el('dd', { text: value })
      ])
    );
  }

  foldSummary.textContent = `available operations (${caps.ops.length} advertised)`;
  const allToShow = Array.from(new Set([...ALL_EXPECTED_OPS, ...caps.ops]));
  for (const opName of allToShow) {
    const present = caps.opSet.has(opName);
    const featureState = caps.features[opName];
    let chipTone = present ? 'ok' : 'error';
    let chipText = present ? (featureState || 'available') : 'missing';
    if (present && featureState && featureState !== 'available') {
      chipTone = 'warn';
    }
    opsList.appendChild(
      el('li', { className: 'ops-item' }, [
        el('span', { className: 'ops-name', text: opName }),
        el('span', { className: chipClassForTone(chipTone), text: chipText })
      ])
    );
  }
}

function renderSuiteSummary() {
  const container = $('suite-summary');
  const badge = $('suite-badge');
  const text = $('suite-text');

  if (!isConnected()) {
    const isFallback = state.connection.state === 'fallback' || state.connection.state === 'error';
    container.dataset.suiteState = isFallback ? 'failed' : 'disconnected';
    badge.className = chipClassForTone(isFallback ? 'warn' : 'neutral');
    badge.textContent = isFallback ? 'unexpected fallback' : 'disconnected';
    text.textContent = isFallback
      ? 'not a live pass. the tile bridge loaded without a working journal session.'
      : 'not a live pass. checks run only when connected inside the solstone app.';
    return;
  }

  if (state.suiteRunning) {
    container.dataset.suiteState = 'running';
    badge.className = chipClassForTone('action');
    badge.textContent = 'running checks...';
    text.textContent = 'running discovery, temporary preference store, and all 13 journal reads.';
    return;
  }

  let ran = 0;
  let okCount = 0;
  let noDataCount = 0;
  let partialCount = 0;
  let unavailableCount = 0;
  let errorCount = 0;

  for (const def of JOURNAL_READ_OPS) {
    const r = state.reads.get(def.name);
    if (r.status === 'idle') continue;
    ran += 1;
    if (r.status === 'ok') okCount += 1;
    else if (r.status === 'no_data') noDataCount += 1;
    else if (r.status === 'partial') partialCount += 1;
    else if (r.status === 'unavailable') unavailableCount += 1;
    else if (r.status === 'error') errorCount += 1;
  }

  $('tab-count-reads').textContent = `${ran}/${JOURNAL_READ_OPS.length}`;

  const storeRan = state.store.status !== 'idle';
  const storeFailed = state.store.status === 'error';
  const totalFailed = errorCount + (storeFailed ? 1 : 0);

  if (ran === 0 && !storeRan) {
    container.dataset.suiteState = 'idle';
    badge.className = chipClassForTone('neutral');
    badge.textContent = 'connected · not run yet';
    text.textContent = 'choose run all checks or any single check below. nothing reads your journal until you ask.';
    return;
  }

  const parts = [];
  if (storeRan) parts.push(`settings store: ${state.store.status === 'ok' ? 'passed' : state.store.status}`);
  parts.push(`${okCount} with data`);
  if (noDataCount > 0) parts.push(`${noDataCount} no data`);
  if (partialCount > 0) parts.push(`${partialCount} partial`);
  if (unavailableCount > 0) parts.push(`${unavailableCount} unavailable`);
  if (errorCount > 0) parts.push(`${errorCount} failed`);
  parts.push(`open record: ${state.openRecord.status === 'opened' ? 'opened' : 'not tried'}`);

  if (totalFailed > 0) {
    container.dataset.suiteState = 'failed';
    badge.className = chipClassForTone('error');
    badge.textContent = 'checks need attention';
  } else if (partialCount > 0 || unavailableCount > 0 || ran < JOURNAL_READ_OPS.length) {
    container.dataset.suiteState = 'attention';
    badge.className = chipClassForTone('warn');
    badge.textContent = ran < JOURNAL_READ_OPS.length ? 'partial run' : 'live checks complete (notes)';
  } else {
    container.dataset.suiteState = 'pass';
    badge.className = chipClassForTone('ok');
    badge.textContent = 'live checks passed';
  }

  text.textContent = parts.join(' · ');
}

function renderOpenRecordPanel() {
  const chip = $('open-record-chip');
  const result = $('open-record-result');
  const list = $('handle-list');
  const sampleBtn = $('btn-open-sample');

  chip.dataset.openRecordState = state.openRecord.status;
  if (state.openRecord.status === 'opened') {
    chip.className = chipClassForTone('ok');
    chip.textContent = 'opened';
  } else if (state.openRecord.status === 'error') {
    chip.className = chipClassForTone('error');
    chip.textContent = state.openRecord.lastCode || 'failed';
  } else if (state.openRecord.status === 'running') {
    chip.className = chipClassForTone('action');
    chip.textContent = 'opening...';
  } else {
    chip.className = chipClassForTone('neutral');
    chip.textContent = 'not tried';
  }

  result.textContent = state.openRecord.message;

  const handles = Array.from(state.liveHandles.values());
  result.classList.toggle('hidden', handles.length > 0 && state.openRecord.status === 'idle');
  sampleBtn.textContent =
    handles.length > 0
      ? `open ${handles[0].kind} in journal`
      : 'open first live record';

  clearChildren(list);
  for (const item of handles.slice(0, 8)) {
    const labelParts = [item.kind, item.title];
    if (item.day) labelParts.push(item.day);
    list.appendChild(
      el('li', { className: 'handle-item' }, [
        el('span', { text: labelParts.join(' · ') }),
        el('button', {
          type: 'button',
          className: 'btn btn-quiet btn-compact',
          text: 'open in journal',
          dataset: { control: 'open-handle', openKind: item.kind, openOp: item.op },
          onClick: () => runOpenRecord(item.handle, `${item.kind} (${item.title})`)
        })
      ])
    );
  }
}

function renderFacetSelect() {
  const select = $('facet-select');
  const current = select.value;
  clearChildren(select);
  select.appendChild(el('option', { value: '', text: 'all facets' }));
  for (const f of state.facets) {
    select.appendChild(el('option', { value: f.id, text: f.name || f.id }));
  }
  if (current && state.facets.some(f => f.id === current)) {
    select.value = current;
  }
}

function statusMetaForRead(r) {
  switch (r.status) {
    case 'running':
      return { tone: 'action', label: 'running...' };
    case 'ok':
      return { tone: 'ok', label: 'ok' };
    case 'no_data':
      return { tone: 'neutral', label: 'no data' };
    case 'partial':
      return { tone: 'warn', label: r.coverage === 'lower_bound' ? 'lower bound' : 'partial' };
    case 'unavailable':
      return { tone: 'warn', label: 'unavailable' };
    case 'error':
      return { tone: 'error', label: r.errorCode || 'error' };
    default:
      return { tone: 'neutral', label: 'not run' };
  }
}

function renderReadCards() {
  const container = $('reads-list');
  clearChildren(container);

  for (const def of JOURNAL_READ_OPS) {
    const r = state.reads.get(def.name);
    const meta = statusMetaForRead(r);

    const actionButtons = [
      el('button', {
        type: 'button',
        id: `btn-op-${def.name}`,
        className: 'btn btn-quiet btn-compact',
        text: r.status === 'idle' ? 'run' : 'run again',
        dataset: { control: `run-op-${def.name}`, op: def.op },
        onClick: () => runSingleRead(def.name, { cursor: null })
      })
    ];

    if (r.hasMore && r.nextCursor) {
      actionButtons.push(
        el('button', {
          type: 'button',
          id: `btn-next-${def.name}`,
          className: 'btn btn-primary btn-compact',
          text: 'next page',
          dataset: { control: `next-page-${def.name}`, op: def.op },
          onClick: () => runSingleRead(def.name, { cursor: r.nextCursor })
        })
      );
    }

    if (r.errorCode === 'expired_continuation') {
      actionButtons.push(
        el('button', {
          type: 'button',
          className: 'btn btn-primary btn-compact',
          text: 'start page 1',
          onClick: () => runSingleRead(def.name, { cursor: null })
        })
      );
    }

    const metaBadges = [];
    if (r.coverage) {
      const cov = classifyCoverage(r.coverage);
      metaBadges.push(
        el('span', {
          className: chipClassForTone(cov.tone),
          text: `coverage: ${cov.badge}`
        })
      );
    }
    if (r.returned != null) {
      metaBadges.push(el('span', { text: `page ${r.pageNumber} · ${r.returned} returned` }));
    }
    if (r.hasMore) {
      metaBadges.push(el('span', { text: 'more pages available' }));
    }
    if (r.truncatedCount > 0) {
      metaBadges.push(
        el('span', {
          className: chipClassForTone('warn'),
          text: `${r.truncatedCount} trimmed`
        })
      );
    }
    if (r.durationMs != null) {
      metaBadges.push(el('span', { text: `${Math.round(r.durationMs)} ms` }));
    }

    const cardChildren = [
      el('div', { className: 'op-head' }, [
        el('div', { className: 'op-title-group' }, [
          el('span', { className: markClassForTone(meta.tone), 'aria-hidden': 'true' }),
          el('h3', { text: def.label }),
          el('code', { text: def.op }),
          el('span', { className: chipClassForTone(meta.tone), text: meta.label })
        ]),
        el('div', { className: 'inline-actions' }, actionButtons)
      ]),
      el('p', { className: 'section-note', text: def.description }),
      el('p', { className: 'op-summary', text: r.summary })
    ];

    if (metaBadges.length > 0) {
      cardChildren.push(el('div', { className: 'op-meta-row' }, metaBadges));
    }

    if (r.errorCode) {
      const errInfo = describeErrorCode(r.errorCode);
      cardChildren.push(
        el('p', {
          className: 'op-recovery',
          text: `${errInfo.label}: ${errInfo.recovery}`
        })
      );
    } else if (r.coverage === 'partial' || r.coverage === 'lower_bound') {
      const cov = classifyCoverage(r.coverage);
      cardChildren.push(
        el('p', {
          className: 'op-recovery',
          text: `${cov.text}. narrow the date range or page through results rather than treating this as complete.`
        })
      );
    }

    if (r.mediaPreview) {
      const previewChildren = [];
      if (r.mediaPreview.src) {
        previewChildren.push(
          el('img', {
            src: r.mediaPreview.src,
            alt: `thumbnail preview for ${r.mediaPreview.label || 'media item'}`
          })
        );
      }
      previewChildren.push(
        el('div', { className: 'sample-text' }, [
          el('span', { className: 'sample-primary', text: r.mediaPreview.headline }),
          el('span', { className: 'sample-secondary', text: r.mediaPreview.meta })
        ])
      );
      cardChildren.push(el('div', { className: 'media-preview' }, previewChildren));
    }

    if (r.samples.length > 0) {
      const sampleList = el('ul', { className: 'sample-list' });
      for (const sample of r.samples) {
        const rowActions = [];
        if (sample.selectEntityRef) {
          rowActions.push(
            el('button', {
              type: 'button',
              className: 'btn btn-quiet btn-compact',
              text: 'inspect detail',
              onClick: () => {
                state.selectedEntityRef = sample.selectEntityRef;
                runSingleRead('entity', { cursor: null });
              }
            })
          );
        }
        if (sample.thumbRef) {
          rowActions.push(
            el('button', {
              type: 'button',
              className: 'btn btn-quiet btn-compact',
              text: 'load thumbnail',
              onClick: () => {
                state.selectedMediaRef = sample.thumbRef;
                runSingleRead('media', { cursor: null });
              }
            })
          );
        }
        if (sample.openHandle) {
          rowActions.push(
            el('button', {
              type: 'button',
              className: 'btn btn-quiet btn-compact',
              text: 'open in journal',
              onClick: () => runOpenRecord(sample.openHandle, sample.primary)
            })
          );
        }

        const primaryParts = [sample.primary];
        if (sample.truncated) primaryParts.push('[trimmed]');

        sampleList.appendChild(
          el('li', { className: 'sample-row' }, [
            el('div', { className: 'sample-text' }, [
              el('span', { className: 'sample-primary', text: primaryParts.join(' ') }),
              sample.secondary
                ? el('span', { className: 'sample-secondary', text: sample.secondary })
                : null
            ]),
            rowActions.length > 0 ? el('div', { className: 'inline-actions' }, rowActions) : null
          ])
        );
      }
      cardChildren.push(sampleList);
    }

    if (r.lastParams) {
      const summaryObj = {
        op: def.op,
        params: sanitizeParamsForDisplay(r.lastParams),
        status: r.status,
        coverage: r.coverage,
        returned: r.returned,
        has_more: r.hasMore,
        has_next_cursor: Boolean(r.nextCursor),
        error_code: r.errorCode
      };
      cardChildren.push(
        el('details', { className: 'fold' }, [
          el('summary', { text: 'technical summary' }),
          el('pre', { className: 'detail-pre', text: JSON.stringify(summaryObj, null, 2) })
        ])
      );
    }

    container.appendChild(
      el(
        'article',
        {
          className: 'op-card',
          id: `op-card-${def.name}`,
          dataset: { op: def.op, status: r.status, coverage: r.coverage || '' }
        },
        cardChildren
      )
    );
  }
}

function sanitizeParamsForDisplay(params) {
  const out = {};
  for (const [key, val] of Object.entries(params || {})) {
    if (key === 'ref' || key === 'cursor' || key === 'handle') {
      out[key] = typeof val === 'string' && val.length > 0 ? `<opaque:${val.length} chars>` : val;
    } else {
      out[key] = val;
    }
  }
  return out;
}

function renderStorePanel() {
  const chip = $('store-chip');
  const facts = $('store-facts');
  const steps = $('store-steps');

  chip.dataset.storeState = state.store.status;
  if (state.store.status === 'ok') {
    chip.className = chipClassForTone('ok');
    chip.textContent = 'passed';
  } else if (state.store.status === 'running') {
    chip.className = chipClassForTone('action');
    chip.textContent = 'running...';
  } else if (state.store.status === 'error') {
    chip.className = chipClassForTone('error');
    chip.textContent = 'failed';
  } else {
    chip.className = chipClassForTone('neutral');
    chip.textContent = 'not run';
  }

  clearChildren(facts);
  const limits = state.api?.ready?.capabilities?.store || {};
  const pairs = [
    ['temporary key', TEMP_PREF_KEY],
    ['used keys', state.store.usedKeys != null ? `${state.store.usedKeys} / ${formatOptionalNumber(limits.max_keys)}` : 'not read yet'],
    ['used bytes', state.store.usedBytes != null ? `${state.store.usedBytes} / ${formatOptionalNumber(limits.max_total_bytes, 'B')}` : 'not read yet'],
    ['last get value', state.store.lastValue === undefined ? 'not read yet' : state.store.lastValue === null ? 'null (removed)' : state.store.lastValue],
    ['matching keys', Array.isArray(state.store.lastKeys) ? (state.store.lastKeys.length ? state.store.lastKeys.join(', ') : 'none') : 'not listed yet']
  ];
  for (const [k, v] of pairs) {
    facts.appendChild(
      el('div', { className: 'fact-item' }, [
        el('dt', { text: k }),
        el('dd', { text: String(v) })
      ])
    );
  }

  clearChildren(steps);
  if (state.store.steps.length === 0) {
    steps.appendChild(
      el('li', {
        className: 'step-item',
        text: 'no store operations run yet. click run full settings check or any individual operation above.'
      })
    );
  } else {
    for (const step of state.store.steps) {
      steps.appendChild(
        el('li', { className: 'step-item' }, [
          el('span', { text: `${step.op}: ${step.detail}` }),
          el('span', { className: chipClassForTone(step.tone), text: step.badge })
        ])
      );
    }
  }
}

function renderThumbsMetrics() {
  const t = state.thumbs;
  const chip = $('thumbs-chip');
  const facts = $('thumbs-facts');

  chip.dataset.thumbsState = t.status;
  $('tab-count-thumbs').textContent = `${t.completed}/${t.total}`;

  const peakLabel = t.peak == null ? 'app-managed' : `${t.peak}/3`;
  if (t.running) {
    chip.className = chipClassForTone('action');
    chip.textContent = `loading ${t.completed}/${t.total}`;
  } else if (t.status === 'ok') {
    chip.className = chipClassForTone('ok');
    chip.textContent = `passed · peak ${peakLabel}`;
  } else if (t.status === 'warn') {
    chip.className = chipClassForTone('warn');
    chip.textContent = `done with notes · peak ${peakLabel}`;
  } else if (t.status === 'error') {
    chip.className = chipClassForTone('error');
    chip.textContent = t.peak != null && t.peak > 3 ? `cap exceeded (${t.peak})` : 'failed';
  } else {
    chip.className = chipClassForTone('neutral');
    chip.textContent = 'not run';
  }

  clearChildren(facts);
  const pairs = [
    ['completed', `${t.completed} / ${t.total}`],
    ['in flight now', t.inFlight == null ? 'app-managed' : String(t.inFlight)],
    ['peak concurrent', t.peak == null ? 'app-managed' : `${t.peak} (cap 3)`],
    ['loaded images', String(t.loaded)],
    ['unavailable', String(t.unavailable)],
    ['errors', String(t.errors)],
    ['responsiveness checks', t.navPings > 0 ? `${t.navPings} (last ${Math.round(t.lastNavPingMs)} ms)` : '0']
  ];
  for (const [k, v] of pairs) {
    facts.appendChild(
      el('div', { className: 'fact-item' }, [
        el('dt', { text: k }),
        el('dd', { text: v })
      ])
    );
  }
}

function renderThumbsGrid() {
  const grid = $('thumbs-grid');
  clearChildren(grid);

  if (state.thumbs.slots.length === 0) {
    for (let i = 1; i <= 24; i += 1) {
      grid.appendChild(
        el('div', { className: 'thumb-cell', dataset: { slot: String(i), state: 'idle' } }, [
          el('div', { className: 'thumb-frame', text: 'idle' }),
          el('div', { className: 'thumb-caption' }, [
            el('span', { text: `#${String(i).padStart(2, '0')}` }),
            el('span', { text: 'ready' })
          ])
        ])
      );
    }
    return;
  }

  for (const slot of state.thumbs.slots) {
    let frameChild;
    if (slot.state === 'loaded' && slot.src) {
      frameChild = el('img', {
        src: slot.src,
        alt: `thumbnail slot ${slot.slot} (${slot.label})`
      });
    } else if (slot.state === 'loading') {
      frameChild = 'loading...';
    } else if (slot.state === 'unavailable') {
      frameChild = 'no thumbnail';
    } else if (slot.state === 'error') {
      frameChild = slot.errorCode || 'error';
    } else {
      frameChild = 'queued';
    }

    grid.appendChild(
      el('div', { className: 'thumb-cell', dataset: { slot: String(slot.slot), state: slot.state } }, [
        el('div', { className: 'thumb-frame' }, [frameChild]),
        el('div', { className: 'thumb-caption' }, [
          el('span', { text: `#${String(slot.slot).padStart(2, '0')}` }),
          el('span', { text: slot.state })
        ])
      ])
    );
  }
}

function renderProbesPanel() {
  const container = $('probes-list');
  clearChildren(container);

  for (const def of PROBE_DEFS) {
    const p = state.probes.get(def.id);
    let tone = 'neutral';
    let badge = 'not run';
    if (p.status === 'running') {
      tone = 'action';
      badge = 'running...';
    } else if (p.status === 'pass') {
      tone = 'ok';
      badge = 'expected refusal';
    } else if (p.status === 'unexpected') {
      tone = 'error';
      badge = 'unexpected result';
    }

    const cardChildren = [
      el('div', { className: 'op-head' }, [
        el('div', { className: 'op-title-group' }, [
          el('span', { className: markClassForTone(tone), 'aria-hidden': 'true' }),
          el('h3', { text: def.label }),
          el('span', { className: chipClassForTone(tone), text: badge })
        ]),
        el('button', {
          type: 'button',
          id: `btn-probe-${def.id}`,
          className: 'btn btn-quiet btn-compact',
          text: 'run check',
          dataset: { control: `probe-${def.id}` },
          onClick: () => runProbe(def.id)
        })
      ]),
      el('p', { className: 'section-note', text: def.description }),
      el('p', { className: 'op-summary', text: p.summary })
    ];

    if (p.detail) {
      cardChildren.push(el('p', { className: 'verdict-meta', text: p.detail }));
    }

    container.appendChild(
      el('article', { className: 'op-card', id: `probe-card-${def.id}`, dataset: { probe: def.id, status: p.status } }, cardChildren)
    );
  }
}

function selectTab(tabName, updateHash = true) {
  if (!TABS.includes(tabName)) tabName = 'overview';
  state.activeTab = tabName;

  for (const name of TABS) {
    const btn = $(`tab-${name}`);
    const panel = $(`panel-${name}`);
    const active = name === tabName;
    if (btn) btn.setAttribute('aria-selected', active ? 'true' : 'false');
    if (panel) panel.classList.toggle('hidden', !active);
  }

  if (updateHash && location.hash !== `#/${tabName}`) {
    history.replaceState(null, '', `#/${tabName}`);
  }
}

async function connectJournal() {
  if (state.api) {
    try {
      state.api.close();
    } catch {
      // Ignore close errors while reconnecting.
    }
    state.api = null;
  }

  clearResults();
  showSessionNotice('');
  showFeedback('');
  state.connection = { state: 'connecting', code: null, unexpectedFallback: false };
  renderConnection();
  renderOpenRecordPanel();

  const epoch = generation;
  const tracker = createTrackedLoader(
    path => import(path),
    (inFlight, peak) => {
      state.thumbs.inFlight = inFlight;
      if (peak > state.thumbs.peak) state.thumbs.peak = peak;
      renderThumbsMetrics();
    }
  );
  state.tracker = tracker;

  let api = null;
  let thrown = null;
  try {
    api = await connect(tracker.load);
  } catch (err) {
    thrown = err;
  }

  if (epoch !== generation) { api?.close(); return; }
  const outcome = classifyConnectionOutcome(api, tracker.probe, thrown);
  state.api = outcome.state === 'connected' ? api : null;
  state.connection = outcome;

  if (state.api) {
    state.api.onError = err => {
      const code = err?.code || 'temporary_failure';
      showSessionNotice(`background discovery refresh failed (${code}). ${describeErrorCode(code).recovery}`);
    };
  }

  if (outcome.state === 'connected' && api?.ready?.context?.today) {
    if (!state.datesSetFromJournal) {
      setDates(api.ready.context.today, api.ready.context.today);
      state.datesSetFromJournal = true;
    } else {
      updateControlsValidation();
    }
  } else if (!$('date-from').value || !$('date-to').value) {
    const today = localTodayIso();
    setDates(today, today);
  }

  renderConnection();
  renderStorePanel();
  renderThumbsMetrics();
}

async function refreshDiscovery() {
  const epoch = generation;
  showFeedback('');
  if (!state.api) {
    await connectJournal();
    if (epoch !== generation) return;
    return;
  }
  try {
    const ready = await state.api.discover();
    if (epoch !== generation) return;
    if (ready?.context?.today && !state.datesSetFromJournal) {
      setDates(ready.context.today, ready.context.today);
      state.datesSetFromJournal = true;
    }
    state.connection = { state: 'connected', code: null, unexpectedFallback: false };
    showSessionNotice('');
    showFeedback(`discovery refreshed: ${ready.capabilities?.ops?.length || 0} operations available.`);
  } catch (err) {
    if (epoch !== generation) return;
    const code = err?.code || 'temporary_failure';
    showFeedback(`discovery refresh failed (${code}). ${describeErrorCode(code).recovery}`);
  }
  renderConnection();
  renderStorePanel();
}

function summarizeRead(name, result) {
  const samples = [];
  let truncatedCount = 0;

  if (name === 'facets') {
    const items = Array.isArray(result.items) ? result.items : [];
    state.facets = items.map(item => ({ id: item.id, name: item.name }));
    renderFacetSelect();
    for (const item of items.slice(0, 6)) {
      if (item.truncated) truncatedCount += 1;
      samples.push({
        primary: item.name || item.id,
        secondary: item.description ? `${item.description} · id ${item.id}` : `id ${item.id}`,
        truncated: Boolean(item.truncated)
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: items.length === 0 ? 'no facets returned.' : `${countWord(items.length, 'facet')} returned on this page.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'entities') {
    const items = Array.isArray(result.items) ? result.items : [];
    state.entities = items;
    if (!state.selectedEntityRef && items.length > 0) {
      state.selectedEntityRef = items[0].ref;
    }
    for (const item of items) {
      registerHandle(item.open_handle, 'journal.v1.entities', item.type || 'entity', item.name, '');
      if (item.ref) {
        registerMediaRef(item.ref, item.name, item.has_photo ? 'entity photo' : 'entity', item.has_photo ? 3 : 5);
      }
    }
    for (const item of items.slice(0, 6)) {
      if (item.truncated) truncatedCount += 1;
      const metaParts = [];
      if (item.type) metaParts.push(item.type);
      metaParts.push(countWord(Array.isArray(item.facets) ? item.facets.length : 0, 'facet'));
      metaParts.push(item.has_photo ? 'has photo' : 'no photo');
      samples.push({
        primary: item.name || item.id,
        secondary: metaParts.join(' · '),
        openHandle: item.open_handle,
        selectEntityRef: item.ref,
        thumbRef: item.has_photo ? item.ref : null,
        truncated: Boolean(item.truncated)
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: items.length === 0 ? 'no entities returned.' : `${countWord(items.length, 'entity', 'entities')} on this page.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'entity') {
    const notesPage = result.notes_page || { items: [], returned: 0, has_more: false, coverage: 'no_data' };
    const notes = Array.isArray(notesPage.items) ? notesPage.items : [];
    registerHandle(result.open_handle, 'journal.v1.entity', result.type || 'entity', result.name, '');
    if (result.ref) {
      registerMediaRef(result.ref, result.name, result.has_photo ? 'entity photo' : 'entity', result.has_photo ? 3 : 5);
    }
    if (result.truncated) truncatedCount += 1;
    samples.push({
      primary: result.name || result.id,
      secondary: [
        result.type || 'entity',
        result.description || 'no description',
        result.has_photo ? 'has photo' : 'no photo'
      ].join(' · '),
      openHandle: result.open_handle,
      thumbRef: result.ref,
      truncated: Boolean(result.truncated)
    });
    for (const note of notes.slice(0, 5)) {
      if (note.truncated) truncatedCount += 1;
      samples.push({
        primary: note.text,
        secondary: [note.day || 'undated', note.facet ? `facet ${note.facet}` : null].filter(Boolean).join(' · '),
        truncated: Boolean(note.truncated)
      });
    }
    return {
      coverage: notesPage.coverage,
      returned: notesPage.returned,
      hasMore: Boolean(notesPage.has_more),
      nextCursor: notesPage.next_cursor || null,
      summary: `${result.name || result.id}: ${countWord(notes.length, 'note')} on this notes page.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'speakers') {
    const items = Array.isArray(result.items) ? result.items : [];
    for (const item of items) {
      if (item.latest_open_handle) {
        registerHandle(item.latest_open_handle, 'journal.v1.speakers', 'speaker', item.name, '');
      }
    }
    for (const item of items.slice(0, 6)) {
      if (item.truncated) truncatedCount += 1;
      samples.push({
        primary: item.name || item.id,
        secondary: `${countWord(item.lines, 'spoken line')} · id ${item.id}`,
        openHandle: item.latest_open_handle || null,
        truncated: Boolean(item.truncated)
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: items.length === 0 ? 'no speakers in this date range.' : `${countWord(items.length, 'speaker')} returned.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'transcriptLines') {
    const items = Array.isArray(result.items) ? result.items : [];
    for (const item of items) {
      registerHandle(item.open_handle, 'journal.v1.transcriptLines', 'transcript', item.speaker || item.day, item.day);
      if (item.screen_ref) {
        registerMediaRef(item.screen_ref, `screen ${item.day} ${item.time || ''}`.trim(), 'transcript screen', 4);
      }
    }
    for (const item of items.slice(0, 6)) {
      if (item.truncated) truncatedCount += 1;
      const speakerBits = [];
      if (item.speaker) speakerBits.push(item.speaker);
      else if (item.speaker_id) speakerBits.push(item.speaker_id);
      if (item.speaker_candidate) speakerBits.push(`suggested speaker: ${item.speaker_candidate} (suggestion only)`);
      const timeLabel = item.untimed ? 'untimed' : item.time || 'time not set';
      samples.push({
        primary: item.text,
        secondary: [item.day, timeLabel, ...speakerBits].join(' · '),
        openHandle: item.open_handle,
        thumbRef: item.screen_ref || null,
        truncated: Boolean(item.truncated)
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: items.length === 0 ? 'no transcript lines in this date range.' : `${countWord(items.length, 'transcript line')} on this page.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'bodyDays') {
    const items = Array.isArray(result.items) ? result.items : [];
    for (const item of items) {
      registerHandle(item.open_handle, 'journal.v1.bodyDays', 'body day', item.day, item.day);
    }
    for (const item of items.slice(0, 5)) {
      if (item.truncated) truncatedCount += 1;
      const move = Array.isArray(item.movement) ? item.movement : [];
      const readings = Array.isArray(item.readings) ? item.readings : [];
      const nights = Array.isArray(item.nights) ? item.nights : [];
      const details = [];
      for (const m of move.slice(0, 2)) {
        if (m.truncated) truncatedCount += 1;
        details.push(
          `${m.source}${m.recorded_by ? ` (${m.recorded_by})` : ''}: steps ${formatOptionalNumber(m.steps)}, distance ${formatOptionalNumber(m.distance_m, 'm')}`
        );
      }
      for (const rd of readings.slice(0, 2)) {
        if (rd.truncated) truncatedCount += 1;
        const hr = rd.heart_rate_bpm ? `hr ${rd.heart_rate_bpm.min}-${rd.heart_rate_bpm.max} bpm (${rd.heart_rate_bpm.count})` : 'hr not recorded';
        const rhr = rd.resting_heart_rate_bpm ? `resting ${rd.resting_heart_rate_bpm.min}-${rd.resting_heart_rate_bpm.max} bpm` : null;
        const hrv = rd.hrv_sdnn_ms ? `hrv ${rd.hrv_sdnn_ms.min}-${rd.hrv_sdnn_ms.max} ms` : null;
        details.push(
          `${rd.source}${rd.recorded_by ? ` (${rd.recorded_by})` : ''}: ${[hr, rhr, hrv].filter(Boolean).join(', ')}`
        );
      }
      for (const n of nights.slice(0, 2)) {
        if (n.truncated) truncatedCount += 1;
        details.push(
          `sleep (${n.source}, wake morning ${item.day}): ${formatDurationSeconds(n.asleep_seconds)}`
        );
      }
      samples.push({
        primary: item.day,
        secondary: details.length > 0 ? details.join(' · ') : 'no movement, readings, or sleep entries for this day.',
        openHandle: item.open_handle,
        truncated: Boolean(item.truncated)
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: items.length === 0 ? 'no body records in this date range.' : `${countWord(items.length, 'body day')} returned (missing values shown as not recorded, distinct from 0).`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'places') {
    const items = Array.isArray(result.items) ? result.items : [];
    const ranked = Array.isArray(result.places) ? result.places : [];
    for (const item of items) {
      registerHandle(item.open_handle, 'journal.v1.places', 'place stay', item.name || item.area || item.day, item.day);
    }
    for (const item of items.slice(0, 4)) {
      if (item.truncated) truncatedCount += 1;
      const span = [item.start, item.end].filter(Boolean).join(' to ');
      samples.push({
        primary: item.name || item.area || 'unnamed place',
        secondary: [item.day, item.area && item.name ? item.area : null, span || null].filter(Boolean).join(' · '),
        openHandle: item.open_handle,
        truncated: Boolean(item.truncated)
      });
    }
    for (const p of ranked.slice(0, 3)) {
      samples.push({
        primary: `ranked place: ${p.name}`,
        secondary: countWord(p.visits, 'visit')
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: items.length === 0 && ranked.length === 0 ? 'no places in this date range.' : `${countWord(items.length, 'stay')} and ${countWord(ranked.length, 'ranked place')}.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'photos') {
    const items = Array.isArray(result.items) ? result.items : [];
    for (const item of items) {
      registerHandle(item.open_handle, 'journal.v1.photos', 'photo', item.title, item.day);
      if (item.ref) {
        registerMediaRef(item.ref, item.title || item.day, item.has_thumb ? 'photo thumb' : 'photo', item.has_thumb ? 1 : 2);
      }
    }
    for (const item of items.slice(0, 6)) {
      if (item.truncated) truncatedCount += 1;
      samples.push({
        primary: item.title || 'photo',
        secondary: [
          item.day,
          item.time || null,
          item.has_thumb ? 'thumbnail available' : 'no thumbnail'
        ].filter(Boolean).join(' · '),
        openHandle: item.open_handle,
        thumbRef: item.ref,
        truncated: Boolean(item.truncated)
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: items.length === 0 ? 'no photos in this date range.' : `${countWord(items.length, 'photo')} returned (${items.filter(p => p.has_thumb).length} with thumbnail).`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'activities') {
    const items = Array.isArray(result.items) ? result.items : [];
    for (const item of items) {
      registerHandle(item.open_handle, 'journal.v1.activities', 'activity', item.title, item.day);
    }
    for (const item of items.slice(0, 6)) {
      if (item.truncated) truncatedCount += 1;
      const span = [item.start, item.end].filter(Boolean).join(' to ');
      const people = Array.isArray(item.participants) && item.participants.length > 0
        ? `with ${item.participants.join(', ')}`
        : null;
      samples.push({
        primary: item.title || item.id,
        secondary: [
          item.day,
          span || null,
          item.duration_sec != null ? formatDurationSeconds(item.duration_sec) : null,
          item.kind || null,
          people
        ].filter(Boolean).join(' · '),
        openHandle: item.open_handle,
        truncated: Boolean(item.truncated)
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: items.length === 0 ? 'no activities in this date range.' : `${countWord(items.length, 'activity', 'activities')} on this page.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'activityRollup') {
    const groups = Array.isArray(result.groups) ? result.groups : [];
    for (const g of groups.slice(0, 6)) {
      samples.push({
        primary: g.key,
        secondary: countWord(g.count, 'activity', 'activities')
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: groups.length === 0 ? 'no rollup groups in this date range.' : `${countWord(groups.length, 'group')}, total ${result.total ?? 0}.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'coPresence') {
    const people = Array.isArray(result.people) ? result.people : [];
    const edges = Array.isArray(result.edges) ? result.edges : [];
    for (const person of people.slice(0, 4)) {
      samples.push({
        primary: person.name || person.id,
        secondary: `${countWord(person.activities, 'activity', 'activities')} across ${countWord(person.days, 'day')}`
      });
    }
    for (const edge of edges.slice(0, 4)) {
      samples.push({
        primary: `${edge.a} + ${edge.b}`,
        secondary: `${countWord(edge.activities, 'shared activity', 'shared activities')} across ${countWord(edge.days, 'day')}`
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: people.length === 0 && edges.length === 0 ? 'no co-presence entries in this date range.' : `${countWord(people.length, 'person', 'people')} and ${countWord(edges.length, 'edge')}.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'search') {
    const items = Array.isArray(result.items) ? result.items : [];
    for (const item of items) {
      registerHandle(item.open_handle, 'journal.v1.search', item.kind || 'match', item.snippet?.slice(0, 48) || item.day, item.day);
    }
    for (const item of items.slice(0, 6)) {
      if (item.truncated) truncatedCount += 1;
      samples.push({
        primary: item.snippet || '(empty snippet)',
        secondary: `${item.kind || 'record'} · ${item.day}`,
        openHandle: item.open_handle,
        truncated: Boolean(item.truncated)
      });
    }
    return {
      coverage: result.coverage,
      returned: result.returned,
      hasMore: Boolean(result.has_more),
      nextCursor: result.next_cursor || null,
      summary: items.length === 0 ? 'no search matches in this date range.' : `${countWord(items.length, 'search match', 'search matches')} on this page.`,
      samples,
      truncatedCount,
      mediaPreview: null
    };
  }

  if (name === 'media') {
    if (result?.state === 'ok' && result.eof && result.mime === 'image/jpeg' && result.bytes_b64) {
      return {
        coverage: null,
        returned: 1,
        hasMore: false,
        nextCursor: null,
        summary: `JPEG thumbnail loaded (${result.width}x${result.height}, ${result.total_bytes} B).`,
        samples: [],
        truncatedCount: 0,
        mediaPreview: {
          src: `data:image/jpeg;base64,${result.bytes_b64}`,
          label: 'selected journal item',
          headline: `thumbnail ok · ${result.width}x${result.height}`,
          meta: `${result.mime} · ${result.total_bytes} B · served ${result.served} · eof ${String(result.eof)}`
        },
        explicitStatus: 'ok'
      };
    }
    const stateName = result?.state || 'unavailable';
    return {
      coverage: null,
      returned: 0,
      hasMore: false,
      nextCursor: null,
      summary: `media returned state "${stateName}" (eof: ${String(Boolean(result?.eof))}).`,
      samples: [],
      truncatedCount: 0,
      mediaPreview: {
        src: null,
        label: null,
        headline: `thumbnail ${stateName}`,
        meta: 'no JPEG bytes returned for this reference.'
      },
      explicitStatus: 'unavailable'
    };
  }

  return {
    coverage: result?.coverage || null,
    returned: result?.returned ?? null,
    hasMore: Boolean(result?.has_more),
    nextCursor: result?.next_cursor || null,
    summary: 'read completed.',
    samples: [],
    truncatedCount: 0,
    mediaPreview: null
  };
}

async function runSingleRead(name, options = {}) {
  const epoch = generation;
  showFeedback('');
  const def = JOURNAL_READ_OPS.find(item => item.name === name);
  if (!def) return;
  if (!requireConnected(def.label)) return;

  const inputs = getInputs();
  if (def.usesDates) {
    const check = updateControlsValidation();
    if (!check.ok) {
      showFeedback(check.message);
      return;
    }
  }
  if (def.usesQuery && !inputs.q) {
    showFeedback('enter search text above before running search.');
    return;
  }

  const r = state.reads.get(name);
  Object.assign(r, { samples: [], mediaPreview: null, result: null, lastParams: null });
  const isNextPage = Boolean(options.cursor);
  const nextPageNum = isNextPage ? r.pageNumber + 1 : 1;

  // Check capability advertisement first, while still letting explicit run report missing cleanly.
  const advertised = Array.isArray(state.api.ready?.capabilities?.ops)
    ? state.api.ready.capabilities.ops.includes(def.op)
    : true;
  if (!advertised) {
    r.status = 'unavailable';
    r.errorCode = 'not_available';
    r.summary = `${def.op} is not listed in sys.discover capabilities.ops.`;
    renderReadCards();
    renderSuiteSummary();
    return;
  }

  const extras = { cursor: options.cursor || null };
  if (def.usesEntityRef) {
    if (!state.selectedEntityRef) {
      r.status = 'unavailable';
      r.errorCode = null;
      r.summary = 'no entity reference loaded yet. run entities first, or your journal has no entities.';
      r.samples = [];
      renderReadCards();
      renderSuiteSummary();
      return;
    }
    extras.ref = state.selectedEntityRef;
  }

  if (def.usesMediaRef) {
    const chosen = state.selectedMediaRef || state.mediaRefs[0]?.ref || null;
    if (!chosen) {
      r.status = 'unavailable';
      r.errorCode = null;
      r.summary = 'no photo, entity, or screen reference loaded yet. run photos, entities, or transcript lines first.';
      r.mediaPreview = null;
      renderReadCards();
      renderSuiteSummary();
      return;
    }
    extras.ref = chosen;
    extras.variant = 'thumb';
  }

  const params = buildReadParams(name, inputs, extras);
  r.status = 'running';
  r.errorCode = null;
  r.lastParams = params;
  r.summary = isNextPage ? `loading page ${nextPageNum}...` : 'reading from your journal...';
  renderReadCards();

  const started = nowMs();
  try {
    const res = await state.api.read(name, params);
    if (epoch !== generation) return;
    const elapsed = nowMs() - started;
    const summarized = summarizeRead(name, res);

    r.durationMs = elapsed;
    r.result = res;
    r.coverage = summarized.coverage;
    r.returned = summarized.returned;
    r.pageNumber = nextPageNum;
    r.hasMore = summarized.hasMore;
    r.nextCursor = summarized.nextCursor;
    r.summary = summarized.summary;
    r.samples = summarized.samples;
    r.truncatedCount = summarized.truncatedCount;
    r.mediaPreview = summarized.mediaPreview;
    r.errorCode = null;

    const isEntityFound = name === 'entity' && Boolean(res?.id);
    if (summarized.explicitStatus) {
      r.status = summarized.explicitStatus;
    } else if (summarized.coverage === 'partial' || summarized.coverage === 'lower_bound') {
      r.status = 'partial';
    } else if (summarized.coverage === 'no_data' && !isEntityFound) {
      r.status = 'no_data';
    } else {
      r.status = 'ok';
    }
  } catch (err) {
    if (epoch !== generation) return;
    const code = err?.code || 'temporary_failure';
    r.durationMs = nowMs() - started;
    r.status = code === 'not_available' ? 'unavailable' : 'error';
    r.errorCode = code;
    r.hasMore = false;
    r.nextCursor = null;
    r.summary = `${def.op} failed with code "${code}".`;
  }

  renderReadCards();
  renderOpenRecordPanel();
  renderSuiteSummary();
}

async function runAllReads() {
  const epoch = generation;
  if (!requireConnected('journal reads')) return;
  const check = updateControlsValidation();
  if (!check.ok) {
    showFeedback(check.message);
    return;
  }
  for (const def of JOURNAL_READ_OPS) {
    await runSingleRead(def.name, { cursor: null });
    if (epoch !== generation) return;
  }
}

async function runStoreOp(opName) {
  const epoch = generation;
  showFeedback('');
  if (!requireConnected(`store.${opName}`)) return;

  const s = state.store;
  const started = nowMs();
  try {
    if (opName === 'put') {
      const val = `mode=check;run=${++state.storeSeq}`;
      const res = await state.api.store.put(TEMP_PREF_KEY, val);
      if (epoch !== generation) return;
      s.usedKeys = res?.used_keys ?? s.usedKeys;
      s.usedBytes = res?.used_bytes ?? s.usedBytes;
      s.lastValue = val;
      const ok = Boolean(res?.ok);
      s.steps.unshift({
        op: 'store.put',
        detail: `saved ${TEMP_PREF_KEY} = "${val}" (${Math.round(nowMs() - started)} ms)`,
        tone: ok ? 'ok' : 'error',
        badge: ok ? 'ok' : 'unexpected'
      });
      s.status = ok ? 'ok' : 'error';
    } else if (opName === 'get') {
      const res = await state.api.store.get(TEMP_PREF_KEY);
      if (epoch !== generation) return;
      s.lastValue = res?.value ?? null;
      s.steps.unshift({
        op: 'store.get',
        detail: `read ${TEMP_PREF_KEY} -> ${s.lastValue === null ? 'null' : `"${s.lastValue}"`} (${Math.round(nowMs() - started)} ms)`,
        tone: 'ok',
        badge: 'ok'
      });
      if (s.status === 'idle') s.status = 'ok';
    } else if (opName === 'list') {
      const res = await state.api.store.list(TEMP_PREF_PREFIX);
      if (epoch !== generation) return;
      const keys = Array.isArray(res?.keys) ? res.keys : [];
      s.lastKeys = keys;
      s.usedKeys = res?.used_keys ?? s.usedKeys;
      s.usedBytes = res?.used_bytes ?? s.usedBytes;
      s.steps.unshift({
        op: 'store.list',
        detail: `prefix "${TEMP_PREF_PREFIX}" returned ${countWord(keys.length, 'key')} (${Math.round(nowMs() - started)} ms)`,
        tone: 'ok',
        badge: 'ok'
      });
      if (s.status === 'idle') s.status = 'ok';
    } else if (opName === 'delete') {
      const res = await state.api.store.delete(TEMP_PREF_KEY);
      if (epoch !== generation) return;
      s.usedKeys = res?.used_keys ?? s.usedKeys;
      s.usedBytes = res?.used_bytes ?? s.usedBytes;
      s.steps.unshift({
        op: 'store.delete',
        detail: `deleted=${String(Boolean(res?.deleted))} for ${TEMP_PREF_KEY} (${Math.round(nowMs() - started)} ms)`,
        tone: 'ok',
        badge: res?.deleted ? 'deleted' : 'absent'
      });
      if (s.status === 'idle') s.status = 'ok';
    }
  } catch (err) {
    if (epoch !== generation) return;
    const code = err?.code || 'temporary_failure';
    s.status = 'error';
    s.steps.unshift({
      op: `store.${opName}`,
      detail: `failed with code "${code}". ${describeErrorCode(code).recovery}`,
      tone: 'error',
      badge: code
    });
  }

  s.steps = s.steps.slice(0, 12);
  renderStorePanel();
  renderSuiteSummary();
}

async function runStoreRoundTrip() {
  const epoch = generation;
  showFeedback('');
  if (!requireConnected('settings store check')) return;

  const s = state.store;
  s.status = 'running';
  s.steps = [];
  renderStorePanel();

  const val = `mode=check;run=${++state.storeSeq}`;
  let failed = false;

  try {
    const putRes = await state.api.store.put(TEMP_PREF_KEY, val);
    if (epoch !== generation) return;
    s.usedKeys = putRes?.used_keys ?? null;
    s.usedBytes = putRes?.used_bytes ?? null;
    const putOk = Boolean(putRes?.ok);
    if (!putOk) failed = true;
    s.steps.push({
      op: '1. store.put',
      detail: `wrote temporary preference "${val}" (keys ${s.usedKeys ?? '?'}, bytes ${s.usedBytes ?? '?'})`,
      tone: putOk ? 'ok' : 'error',
      badge: putOk ? 'ok' : 'failed'
    });

    const getRes = await state.api.store.get(TEMP_PREF_KEY);
    if (epoch !== generation) return;
    s.lastValue = getRes?.value ?? null;
    const getOk = getRes?.value === val;
    if (!getOk) failed = true;
    s.steps.push({
      op: '2. store.get',
      detail: getOk ? 'read back exact temporary preference value' : `mismatch: expected "${val}", got ${String(getRes?.value)}`,
      tone: getOk ? 'ok' : 'error',
      badge: getOk ? 'matched' : 'mismatch'
    });

    const listRes = await state.api.store.list(TEMP_PREF_PREFIX);
    if (epoch !== generation) return;
    const keys = Array.isArray(listRes?.keys) ? listRes.keys : [];
    s.lastKeys = keys;
    s.usedKeys = listRes?.used_keys ?? s.usedKeys;
    s.usedBytes = listRes?.used_bytes ?? s.usedBytes;
    const listOk = keys.includes(TEMP_PREF_KEY);
    if (!listOk) failed = true;
    s.steps.push({
      op: '3. store.list',
      detail: listOk ? `prefix "${TEMP_PREF_PREFIX}" included ${TEMP_PREF_KEY}` : `key missing from prefix "${TEMP_PREF_PREFIX}"`,
      tone: listOk ? 'ok' : 'error',
      badge: listOk ? 'found' : 'missing'
    });

    const delRes = await state.api.store.delete(TEMP_PREF_KEY);
    if (epoch !== generation) return;
    s.usedKeys = delRes?.used_keys ?? s.usedKeys;
    s.usedBytes = delRes?.used_bytes ?? s.usedBytes;
    const delOk = delRes?.deleted === true;
    if (!delOk) failed = true;
    s.steps.push({
      op: '4. store.delete',
      detail: delOk ? `removed temporary key ${TEMP_PREF_KEY}` : `delete returned deleted=${String(delRes?.deleted)}`,
      tone: delOk ? 'ok' : 'error',
      badge: delOk ? 'deleted' : 'unexpected'
    });

    const verifyRes = await state.api.store.get(TEMP_PREF_KEY);
    if (epoch !== generation) return;
    s.lastValue = verifyRes?.value ?? null;
    const cleanOk = verifyRes?.value === null;
    if (!cleanOk) failed = true;
    s.steps.push({
      op: '5. cleanup verify',
      detail: cleanOk ? 'confirmed key is null after delete' : 'key still present after delete',
      tone: cleanOk ? 'ok' : 'error',
      badge: cleanOk ? 'clean' : 'leftover'
    });

    s.status = failed ? 'error' : 'ok';
  } catch (err) {
    if (epoch !== generation) return;
    const code = err?.code || 'temporary_failure';
    s.status = 'error';
    s.steps.push({
      op: 'store round-trip',
      detail: `stopped with code "${code}". ${describeErrorCode(code).recovery}`,
      tone: 'error',
      badge: code
    });
  }

  renderStorePanel();
  renderSuiteSummary();
}

async function runOpenRecord(handle, label) {
  const epoch = generation;
  showFeedback('');
  if (!requireConnected('open in journal')) return;

  state.openRecord = {
    status: 'running',
    message: `asking the solstone app to open ${label}...`,
    lastCode: null
  };
  renderOpenRecordPanel();

  const started = nowMs();
  try {
    const res = await state.api.openRecord(handle);
    if (epoch !== generation) return;
    const elapsed = Math.round(nowMs() - started);
    if (res?.opened) {
      state.openRecord = {
        status: 'opened',
        message: `opened ${label} in your journal (${elapsed} ms).`,
        lastCode: null
      };
    } else {
      state.openRecord = {
        status: 'error',
        message: `the solstone app returned opened=${String(res?.opened)} for ${label}.`,
        lastCode: 'not_available'
      };
    }
  } catch (err) {
    if (epoch !== generation) return;
    const code = err?.code || 'temporary_failure';
    state.openRecord = {
      status: 'error',
      message: `could not open ${label} (${code}). ${describeErrorCode(code).recovery}`,
      lastCode: code
    };
  }

  renderOpenRecordPanel();
  renderSuiteSummary();
}

async function runThumbnails24() {
  const epoch = generation;
  showFeedback('');
  if (!requireConnected('24-thumbnail queue check')) return;
  if (state.thumbs.running) {
    showFeedback('24-thumbnail check is already running. try check responsiveness or switching tabs while it loads.');
    return;
  }

  // If no refs are loaded yet, run photos (and entities if needed) first so real refs are used when present.
  if (state.mediaRefs.length === 0) {
    const check = updateControlsValidation();
    if (check.ok) {
      await runSingleRead('photos', { cursor: null });
      if (epoch !== generation) return;
    }
    if (state.mediaRefs.length === 0) {
      await runSingleRead('entities', { cursor: null });
      if (epoch !== generation) return;
    }
  }

  const plan = buildThumbnailPlan(state.mediaRefs, 24);
  state.tracker?.resetMediaStats();

  const t = state.thumbs;
  t.status = 'running';
  t.running = true;
  t.completed = 0;
  t.total = 24;
  t.loaded = 0;
  t.unavailable = 0;
  t.errors = 0;
  t.peak = 0;
  t.inFlight = 0;
  t.dispatched = 0;
  t.planMode = plan.mode;
  t.uniqueRefs = plan.uniqueCount;
  t.slots = plan.slots.map(item => ({
    slot: item.slot,
    ref: item.ref,
    label: item.label,
    source: item.source,
    state: 'loading',
    src: null,
    errorCode: null
  }));

  const sourceNote =
    plan.mode === 'distinct'
      ? 'using 24 distinct journal media references.'
      : plan.mode === 'repeated'
        ? `using ${countWord(plan.uniqueCount, 'journal reference')} repeated across 24 slots.`
        : 'no journal media references found for these dates; running 24 probe requests to exercise the 3-slot queue.';
  $('thumbs-status').textContent = `loading 24 thumbnails (at most 3 in flight at once). ${sourceNote} click check responsiveness or switch tabs now to verify navigation stays usable.`;

  renderThumbsMetrics();
  renderThumbsGrid();

  const started = nowMs();
  const isDataBridge = state.tracker?.probe?.transport === 'data.js';

  const jobs = t.slots.map(slot => (async () => {
    try {
      const src = await state.api.thumbnail(slot.ref);
      if (epoch !== generation) return;
      if (src) {
        slot.state = 'loaded';
        slot.src = src;
        t.loaded += 1;
      } else {
        slot.state = 'unavailable';
        t.unavailable += 1;
      }
    } catch (err) {
      if (epoch !== generation) return;
      slot.state = 'error';
      slot.errorCode = err?.code || 'temporary_failure';
      t.errors += 1;
    } finally {
      t.completed += 1;
      if (isDataBridge) {
        const wirePeak = state.tracker?.probe?.mediaPeak || 0;
        const wireInFlight = state.tracker?.probe?.mediaInFlight || 0;
        t.peak = Math.max(t.peak, wirePeak);
        t.inFlight = wireInFlight;
        t.dispatched = state.tracker?.probe?.mediaDispatched || t.completed;
      } else {
        t.peak = null;
        t.inFlight = null;
        t.dispatched = t.completed;
      }
      renderThumbsMetrics();
      renderThumbsGrid();
    }
  })());

  await Promise.allSettled(jobs);
  if (epoch !== generation || state.thumbs !== t) return;

  const elapsed = Math.round(nowMs() - started);
  const wirePeak = isDataBridge ? (state.tracker?.probe?.mediaPeak || t.peak || 0) : null;
  t.running = false;
  t.inFlight = isDataBridge ? 0 : null;
  t.peak = wirePeak;

  const peakNote = wirePeak == null ? 'concurrency managed by the solstone app' : `peak ${wirePeak} concurrent (cap 3)`;
  if (wirePeak != null && wirePeak > 3) {
    t.status = 'error';
    $('thumbs-status').textContent = `cap exceeded: peak ${wirePeak} concurrent requests observed (limit is 3). completed 24 slots in ${elapsed} ms.`;
  } else if (t.errors > 0 && t.loaded === 0 && plan.mode !== 'probe') {
    t.status = 'error';
    $('thumbs-status').textContent = `finished 24 slots in ${elapsed} ms with ${countWord(t.errors, 'error')} (${peakNote}).`;
  } else if (t.loaded === 0) {
    t.status = 'warn';
    $('thumbs-status').textContent = `finished 24 slots in ${elapsed} ms (${peakNote}). ${t.unavailable} unavailable, ${countWord(t.errors, 'error')}. ${sourceNote}`;
  } else {
    t.status = 'ok';
    $('thumbs-status').textContent = `loaded ${t.loaded} of 24 thumbnails in ${elapsed} ms (${peakNote}). ${sourceNote}`;
  }

  renderThumbsMetrics();
  renderThumbsGrid();
}

async function runThumbNavPing() {
  const epoch = generation;
  showFeedback('');
  if (!requireConnected('responsiveness check')) return;

  const started = nowMs();
  try {
    await state.api.discover();
    if (epoch !== generation) return;
    const elapsed = nowMs() - started;
    state.thumbs.navPings += 1;
    state.thumbs.lastNavPingMs = elapsed;
    const whileText = state.thumbs.running
      ? `while thumbnails were mid-load (${state.thumbs.completed}/${state.thumbs.total} done, ${state.thumbs.inFlight} in flight)`
      : 'while idle';
    $('thumbs-status').textContent = `navigation check #${state.thumbs.navPings} answered in ${Math.round(elapsed)} ms ${whileText}.`;
  } catch (err) {
    if (epoch !== generation) return;
    const code = err?.code || 'temporary_failure';
    $('thumbs-status').textContent = `navigation check failed with code "${code}".`;
  }
  renderThumbsMetrics();
}

function clearThumbnails() {
  state.thumbs = { ...state.thumbs, running: false };
  state.thumbs.status = 'idle';
  state.thumbs.completed = 0;
  state.thumbs.loaded = 0;
  state.thumbs.unavailable = 0;
  state.thumbs.errors = 0;
  state.thumbs.peak = 0;
  state.thumbs.inFlight = 0;
  state.thumbs.dispatched = 0;
  state.thumbs.navPings = 0;
  state.thumbs.lastNavPingMs = null;
  state.thumbs.slots = [];
  state.tracker?.resetMediaStats();
  $('thumbs-status').textContent = 'cleared thumbnails from memory.';
  renderThumbsMetrics();
  renderThumbsGrid();
}

async function runProbe(probeId) {
  const epoch = generation;
  showFeedback('');
  const def = PROBE_DEFS.find(item => item.id === probeId);
  if (!def) return;
  if (!requireConnected(`error check (${def.label})`)) return;
  const p = state.probes.get(probeId);
  p.status = 'running';
  p.summary = 'running probe...';
  p.detail = null;
  renderProbesPanel();

  const started = nowMs();
  const inputs = getInputs();
  const fallbackDay = state.api.ready?.context?.today || inputs.to || localTodayIso();

  try {
    let result = null;
    if (probeId === 'invalid-dates') {
      const later = shiftIsoDate(fallbackDay, 2) || fallbackDay;
      const earlier = shiftIsoDate(fallbackDay, -5) || fallbackDay;
      result = await state.api.read('activities', { from: later, to: earlier });
      if (epoch !== generation) return;
    } else if (probeId === 'stale-handle') {
      result = await state.api.openRecord('diag-stale-handle-not-issued');
      if (epoch !== generation) return;
    } else if (probeId === 'bad-cursor') {
      result = await state.api.read('facets', { cursor: 'diag-invalid-cursor' });
      if (epoch !== generation) return;
    } else if (probeId === 'full-media') {
      const ref = state.selectedMediaRef || state.mediaRefs[0]?.ref || 'diag-media-probe-ref';
      result = await state.api.read('media', { ref, variant: 'full' });
      if (epoch !== generation) return;
    } else if (probeId === 'oversized-store-key') {
      const tooLongKey = 'k'.repeat(140);
      result = await state.api.store.put(tooLongKey, 'probe');
      if (epoch !== generation) return;
    } else if (probeId === 'empty-search') {
      result = await state.api.read('search', { from: fallbackDay, to: fallbackDay, q: '' });
      if (epoch !== generation) return;
    }

    const elapsed = Math.round(nowMs() - started);
    if (def.expectedStates && result && def.expectedStates.includes(result.state)) {
      p.status = 'pass';
      p.summary = `passed: returned state "${result.state}" as expected (${elapsed} ms).`;
      p.detail = `eof: ${String(Boolean(result.eof))}`;
    } else {
      p.status = 'unexpected';
      p.summary = `unexpected success: expected refusal (${(def.expectedCodes || []).join(' or ')}), but request succeeded (${elapsed} ms).`;
      p.detail = null;
    }
  } catch (err) {
    if (epoch !== generation) return;
    const elapsed = Math.round(nowMs() - started);
    const code = err?.code || 'unknown';
    if (Array.isArray(def.expectedCodes) && def.expectedCodes.includes(code)) {
      p.status = 'pass';
      p.summary = `passed: refused with expected code "${code}" (${elapsed} ms).`;
      p.detail = describeErrorCode(code).recovery;
    } else {
      p.status = 'unexpected';
      p.summary = `received code "${code}", expected ${(def.expectedCodes || []).join(' or ')} (${elapsed} ms).`;
      p.detail = describeErrorCode(code).recovery;
    }
  }

  renderProbesPanel();
}

async function runAllProbes() {
  const epoch = generation;
  if (!requireConnected('error checks')) return;
  for (const def of PROBE_DEFS) {
    await runProbe(def.id);
    if (epoch !== generation) return;
  }
}

async function runAllChecks() {
  const epoch = generation;
  showFeedback('');
  if (!requireConnected('all checks')) return;
  const check = updateControlsValidation();
  if (!check.ok) {
    showFeedback(check.message);
    return;
  }

  state.suiteRunning = true;
  renderSuiteSummary();

  try {
    await refreshDiscovery();
    if (epoch !== generation) return;
    if (!isConnected()) return;
    await runStoreRoundTrip();
    if (epoch !== generation) return;
    for (const def of JOURNAL_READ_OPS) {
      await runSingleRead(def.name, { cursor: null });
      if (epoch !== generation) return;
    }
  } finally {
    if (epoch === generation) {
      state.suiteRunning = false;
      renderSuiteSummary();
    }
  }
}

function clearResults() {
  generation++;
  state.facets = [];
  state.entities = [];
  state.suiteRunning = false;
  renderFacetSelect();
  showFeedback('');
  for (const def of JOURNAL_READ_OPS) {
    state.reads.set(def.name, createEmptyReadState());
  }
  state.store = {
    status: 'idle',
    steps: [],
    usedKeys: null,
    usedBytes: null,
    lastValue: undefined,
    lastKeys: null
  };
  state.liveHandles.clear();
  state.mediaRefs = [];
  state.selectedMediaRef = null;
  state.selectedEntityRef = null;
  state.openRecord = {
    status: 'idle',
    message: 'cleared. run journal reads to gather live handles.',
    lastCode: null
  };
  for (const def of PROBE_DEFS) {
    state.probes.set(def.id, {
      status: 'idle',
      summary: 'not run yet.',
      detail: null,
      durationMs: null
    });
  }
  clearThumbnails();
  renderReadCards();
  renderStorePanel();
  renderOpenRecordPanel();
  renderProbesPanel();
  renderSuiteSummary();
}

function bindEvents() {
  $('btn-run-all').addEventListener('click', () => runAllChecks());
  $('btn-discover').addEventListener('click', () => refreshDiscovery());
  $('btn-reconnect').addEventListener('click', () => connectJournal());
  $('btn-clear').addEventListener('click', () => clearResults());
  $('btn-notice-refresh').addEventListener('click', () => refreshDiscovery());

  $('btn-range-today').addEventListener('click', () => applyRangePreset(0));
  $('btn-range-7d').addEventListener('click', () => applyRangePreset(6));
  $('btn-range-30d').addEventListener('click', () => applyRangePreset(29));

  $('controls-form').addEventListener('submit', event => {
    event.preventDefault();
    runAllChecks();
  });
  $('date-from').addEventListener('change', updateControlsValidation);
  $('date-to').addEventListener('change', updateControlsValidation);

  $('btn-reads-all').addEventListener('click', () => runAllReads());
  $('btn-store-roundtrip').addEventListener('click', () => runStoreRoundTrip());
  $('btn-store-put').addEventListener('click', () => runStoreOp('put'));
  $('btn-store-get').addEventListener('click', () => runStoreOp('get'));
  $('btn-store-list').addEventListener('click', () => runStoreOp('list'));
  $('btn-store-delete').addEventListener('click', () => runStoreOp('delete'));

  $('btn-open-sample').addEventListener('click', () => {
    const first = state.liveHandles.values().next().value;
    if (!first) {
      showFeedback('no live record handles yet. run journal reads first, then click open in journal.');
      return;
    }
    runOpenRecord(first.handle, `${first.kind} (${first.title})`);
  });
  $('btn-open-stale').addEventListener('click', () => {
    runOpenRecord('diag-stale-handle-not-issued', 'stale test handle');
  });

  $('btn-thumbs-24').addEventListener('click', () => runThumbnails24());
  $('btn-thumbs-nav-ping').addEventListener('click', () => runThumbNavPing());
  $('btn-thumbs-clear').addEventListener('click', () => clearThumbnails());

  $('btn-probes-all').addEventListener('click', () => runAllProbes());

  const tabButtons = TABS.map(name => $(`tab-${name}`));
  for (let i = 0; i < TABS.length; i += 1) {
    const name = TABS[i];
    const btn = tabButtons[i];
    btn.addEventListener('click', () => selectTab(name, true));
    btn.addEventListener('keydown', event => {
      if (event.key === 'ArrowRight') {
        event.preventDefault();
        const next = (i + 1) % TABS.length;
        selectTab(TABS[next], true);
        tabButtons[next].focus();
      } else if (event.key === 'ArrowLeft') {
        event.preventDefault();
        const prev = (i - 1 + TABS.length) % TABS.length;
        selectTab(TABS[prev], true);
        tabButtons[prev].focus();
      } else if (event.key === 'Home') {
        event.preventDefault();
        selectTab(TABS[0], true);
        tabButtons[0].focus();
      } else if (event.key === 'End') {
        event.preventDefault();
        selectTab(TABS[TABS.length - 1], true);
        tabButtons[TABS.length - 1].focus();
      }
    });
  }

  window.addEventListener('hashchange', () => {
    const hashTab = location.hash.replace(/^#\/?/, '');
    if (TABS.includes(hashTab)) selectTab(hashTab, false);
  });

  window.addEventListener('session_expired', () => {
    clearResults();
    renderOpenRecordPanel();
    renderReadCards();
    showSessionNotice('session expired. cached handles and cursors were cleared; refresh discovery before running more checks.');
  });

  document.addEventListener('visibilitychange', () => {
    if (!state.api || document.hidden) return;
    setTimeout(() => {
      if (state.api?.ready) {
        renderConnection();
      }
    }, 350);
  });

  window.addEventListener('pagehide', () => {
    try {
      state.api?.close();
    } catch {
      // Ignore cleanup errors on unload.
    }
  });
}

function init() {
  bindEvents();
  const initialHash = location.hash.replace(/^#\/?/, '');
  selectTab(TABS.includes(initialHash) ? initialHash : 'overview', false);
  renderReadCards();
  renderStorePanel();
  renderOpenRecordPanel();
  renderThumbsMetrics();
  renderThumbsGrid();
  renderProbesPanel();
  connectJournal();
}

init();
