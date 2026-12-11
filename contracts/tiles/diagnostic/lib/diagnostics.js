// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Pure helpers for tile diagnostics.
// Zero DOM dependencies so these run cleanly in both browsers and Node unit tests.

export const EXPECTED_BUILTIN_OPS = [
  'sys.discover',
  'store.get',
  'store.put',
  'store.delete',
  'store.list',
  'host.openRecord'
];

export const JOURNAL_READ_OPS = [
  {
    name: 'facets',
    op: 'journal.v1.facets',
    label: 'facets',
    description: 'life areas and descriptions in your journal.',
    usesDates: false,
    usesFacet: false
  },
  {
    name: 'entities',
    op: 'journal.v1.entities',
    label: 'entities',
    description: 'people, places, and topics linked across your journal.',
    usesDates: false,
    usesFacet: true
  },
  {
    name: 'entity',
    op: 'journal.v1.entity',
    label: 'entity detail',
    description: 'one entity profile with paged notes.',
    usesDates: false,
    usesFacet: false,
    usesEntityRef: true
  },
  {
    name: 'speakers',
    op: 'journal.v1.speakers',
    label: 'speakers',
    description: 'spoken line counts by speaker for the selected dates.',
    usesDates: true,
    usesFacet: true
  },
  {
    name: 'transcriptLines',
    op: 'journal.v1.transcriptLines',
    label: 'transcript lines',
    description: 'spoken lines with optional time, speaker, and screen link.',
    usesDates: true,
    usesFacet: true
  },
  {
    name: 'bodyDays',
    op: 'journal.v1.bodyDays',
    label: 'body days',
    description: 'movement, readings, and sleep grouped by wake morning.',
    usesDates: true,
    usesFacet: false
  },
  {
    name: 'places',
    op: 'journal.v1.places',
    label: 'places',
    description: 'stays, visits, and ranked places for the selected dates.',
    usesDates: true,
    usesFacet: false
  },
  {
    name: 'photos',
    op: 'journal.v1.photos',
    label: 'photos',
    description: 'photos and thumbnail availability for the selected dates.',
    usesDates: true,
    usesFacet: true
  },
  {
    name: 'activities',
    op: 'journal.v1.activities',
    label: 'activities',
    description: 'activity records grouped by facet for the selected dates.',
    usesDates: true,
    usesFacet: true
  },
  {
    name: 'activityRollup',
    op: 'journal.v1.activityRollup',
    label: 'activity rollup',
    description: 'activity counts grouped by day, month, hour, facet, activity, or person.',
    usesDates: true,
    usesFacet: true,
    usesGroupBy: true
  },
  {
    name: 'coPresence',
    op: 'journal.v1.coPresence',
    label: 'co-presence',
    description: 'ranked people and shared-activity links for the selected dates.',
    usesDates: true,
    usesFacet: true
  },
  {
    name: 'search',
    op: 'journal.v1.search',
    label: 'search',
    description: 'short matches across notes, calendar, documents, messages, transcripts, and experiences.',
    usesDates: true,
    usesFacet: true,
    usesQuery: true
  },
  {
    name: 'media',
    op: 'journal.v1.media',
    label: 'media thumbnail',
    description: 'one JPEG thumbnail for a photo, entity, or screen reference.',
    usesDates: false,
    usesFacet: false,
    usesMediaRef: true
  }
];

export const ALL_EXPECTED_OPS = [
  ...EXPECTED_BUILTIN_OPS,
  ...JOURNAL_READ_OPS.map(item => item.op)
];

export const GROUP_BY_OPTIONS = ['day', 'month', 'hour', 'facet', 'activity', 'person'];

export const TEMP_PREF_PREFIX = 'diag.pref.';
export const TEMP_PREF_KEY = 'diag.pref.probe';

const ISO_DATE_RE = /^\d{4}-\d{2}-\d{2}$/;

export function parseIsoDate(value) {
  if (typeof value !== 'string' || !ISO_DATE_RE.test(value)) return null;
  const [y, m, d] = value.split('-').map(Number);
  const dt = new Date(Date.UTC(y, m - 1, d));
  if (
    dt.getUTCFullYear() !== y ||
    dt.getUTCMonth() !== m - 1 ||
    dt.getUTCDate() !== d
  ) {
    return null;
  }
  return dt;
}

export function formatIsoDateUtc(date) {
  const y = String(date.getUTCFullYear()).padStart(4, '0');
  const m = String(date.getUTCMonth() + 1).padStart(2, '0');
  const d = String(date.getUTCDate()).padStart(2, '0');
  return `${y}-${m}-${d}`;
}

export function shiftIsoDate(isoDate, deltaDays) {
  const parsed = parseIsoDate(isoDate);
  if (!parsed) return null;
  parsed.setUTCDate(parsed.getUTCDate() + deltaDays);
  return formatIsoDateUtc(parsed);
}

export function localTodayIso(now = new Date()) {
  const y = String(now.getFullYear()).padStart(4, '0');
  const m = String(now.getMonth() + 1).padStart(2, '0');
  const d = String(now.getDate()).padStart(2, '0');
  return `${y}-${m}-${d}`;
}

export function validateDateRange(from, to, today) {
  const fromDt = parseIsoDate(from);
  const toDt = parseIsoDate(to);
  if (!fromDt || !toDt) {
    return { ok: false, message: 'enter both dates as YYYY-MM-DD.' };
  }
  if (fromDt.getTime() > toDt.getTime()) {
    return { ok: false, message: 'from date must be on or before to date.' };
  }
  const days = Math.floor((toDt.getTime() - fromDt.getTime()) / 86400000) + 1;
  if (days < 1 || days > 366) {
    return { ok: false, message: `date range must be 1 to 366 days (currently ${days}).` };
  }
  if (today && parseIsoDate(today) && to > today) {
    return {
      ok: true,
      days,
      warning: `to date (${to}) is after your journal's today (${today}); the journal may reject future dates.`
    };
  }
  return { ok: true, days, warning: null };
}

export function buildReadParams(name, inputs, extras = {}) {
  const params = {};
  const limit = Number(inputs.limit);
  const hasLimit = Number.isInteger(limit) && limit >= 1 && limit <= 100;
  const facet = typeof inputs.facet === 'string' && inputs.facet.trim() ? inputs.facet.trim() : null;
  const cursor = typeof extras.cursor === 'string' && extras.cursor.length > 0 ? extras.cursor : null;

  switch (name) {
    case 'facets':
      if (hasLimit) params.limit = limit;
      if (cursor) params.cursor = cursor;
      return params;

    case 'entities':
      if (facet) params.facet = facet;
      if (hasLimit) params.limit = limit;
      if (cursor) params.cursor = cursor;
      return params;

    case 'entity':
      if (extras.ref) params.ref = extras.ref;
      if (hasLimit) params.limit = limit;
      if (cursor) params.cursor = cursor;
      return params;

    case 'speakers':
    case 'transcriptLines':
    case 'activities':
    case 'coPresence':
      params.from = inputs.from;
      params.to = inputs.to;
      if (facet) params.facet = facet;
      if (hasLimit) params.limit = limit;
      if (cursor) params.cursor = cursor;
      return params;

    case 'bodyDays':
    case 'places':
      params.from = inputs.from;
      params.to = inputs.to;
      if (hasLimit) params.limit = limit;
      if (cursor) params.cursor = cursor;
      return params;

    case 'photos':
      params.from = inputs.from;
      params.to = inputs.to;
      if (facet) params.facet = facet;
      if (hasLimit) params.limit = limit;
      if (cursor) params.cursor = cursor;
      return params;

    case 'activityRollup':
      params.from = inputs.from;
      params.to = inputs.to;
      params.group_by = GROUP_BY_OPTIONS.includes(inputs.group_by) ? inputs.group_by : 'day';
      if (facet) params.facet = facet;
      if (hasLimit) params.limit = limit;
      if (cursor) params.cursor = cursor;
      return params;

    case 'search':
      params.from = inputs.from;
      params.to = inputs.to;
      params.q = typeof inputs.q === 'string' ? inputs.q.trim() : '';
      if (facet) params.facet = facet;
      if (hasLimit) params.limit = limit;
      if (cursor) params.cursor = cursor;
      return params;

    case 'media':
      if (extras.ref) params.ref = extras.ref;
      params.variant = extras.variant === 'full' ? 'full' : 'thumb';
      return params;

    default:
      return params;
  }
}

export function describeErrorCode(code) {
  switch (code) {
    case 'invalid':
      return {
        label: 'invalid request',
        recovery: 'check the date range, search text, or parameters above and run the check again.'
      };
    case 'expired_continuation':
      return {
        label: 'page cursor expired',
        recovery: 'the paging cursor expired. start again from page 1.'
      };
    case 'not_available':
      return {
        label: 'not available',
        recovery: 'this operation or record handle is not available in this session. refresh discovery or run the list read again.'
      };
    case 'quota':
      return {
        label: 'limit reached',
        recovery: 'a session rate or store limit was reached. pause briefly or remove temporary store keys before retrying.'
      };
    case 'partial':
      return {
        label: 'partial response',
        recovery: 'only part of the result could be read. try a narrower date range or check again.'
      };
    case 'temporary_failure':
      return {
        label: 'temporary failure',
        recovery: 'the journal could not complete this request right now. try running the check again.'
      };
    default:
      return {
        label: code ? `error (${code})` : 'request failed',
        recovery: 'refresh discovery and try the check again.'
      };
  }
}

export function classifyCoverage(coverage) {
  switch (coverage) {
    case 'exact':
      return { badge: 'exact', tone: 'ok', incomplete: false, text: 'complete for this query' };
    case 'no_data':
      return { badge: 'no data', tone: 'neutral', incomplete: false, text: 'no matching items in this range' };
    case 'partial':
      return { badge: 'partial', tone: 'warn', incomplete: true, text: 'incomplete: partial coverage' };
    case 'lower_bound':
      return { badge: 'lower bound', tone: 'warn', incomplete: true, text: 'incomplete: lower bound only' };
    default:
      return {
        badge: typeof coverage === 'string' && coverage ? coverage : 'unknown',
        tone: 'warn',
        incomplete: true,
        text: 'unrecognized coverage value'
      };
  }
}

export function formatOptionalNumber(value, unit = '') {
  if (typeof value !== 'number' || Number.isNaN(value)) return 'not recorded';
  const rounded = Number.isInteger(value) ? String(value) : value.toFixed(1);
  return unit ? `${rounded} ${unit}` : rounded;
}

export function formatDurationSeconds(seconds) {
  if (typeof seconds !== 'number' || Number.isNaN(seconds)) return 'not recorded';
  if (seconds === 0) return '0 min';
  const mins = Math.round(seconds / 60);
  if (mins < 60) return `${mins} min`;
  const hrs = Math.floor(mins / 60);
  const rem = mins % 60;
  return rem ? `${hrs}h ${rem}m` : `${hrs}h`;
}

export function inspectCapabilities(ready) {
  const ops = Array.isArray(ready?.capabilities?.ops) ? ready.capabilities.ops : [];
  const opSet = new Set(ops);
  const features = ready?.capabilities?.features && typeof ready.capabilities.features === 'object'
    ? ready.capabilities.features
    : {};
  const missing = ALL_EXPECTED_OPS.filter(op => !opSet.has(op));
  const presentCount = ALL_EXPECTED_OPS.length - missing.length;
  return {
    ops,
    opSet,
    features,
    missing,
    presentCount,
    totalExpected: ALL_EXPECTED_OPS.length,
    complete: missing.length === 0
  };
}

export function classifyConnectionOutcome(api, probe, thrownError) {
  if (thrownError) {
    return {
      state: 'error',
      code: thrownError.code || 'temporary_failure',
      unexpectedFallback: probe.solstoneJsPresent || probe.dataJsPresent
    };
  }
  if (api) {
    const validReady =
      api.ready &&
      api.ready.proto === 'solstone.journal.tile' &&
      api.ready.v === 1 &&
      Array.isArray(api.ready.capabilities?.ops);
    if (!validReady) {
      return {
        state: 'fallback',
        code: 'invalid',
        unexpectedFallback: true
      };
    }
    return {
      state: 'connected',
      code: null,
      unexpectedFallback: false
    };
  }
  if (probe.solstoneJsPresent || probe.dataJsPresent) {
    return {
      state: 'fallback',
      code: probe.lastDiscoverError || (probe.dataJsValid ? 'temporary_failure' : 'invalid'),
      unexpectedFallback: true
    };
  }
  return {
    state: 'standalone',
    code: null,
    unexpectedFallback: false
  };
}

export function createTrackedLoader(importer, onConcurrencyChange = null) {
  const probe = {
    solstoneJsPresent: false,
    dataJsPresent: false,
    dataJsValid: false,
    transport: 'none',
    lastDiscoverError: null,
    dualDeliveries: 0,
    mediaInFlight: 0,
    mediaPeak: 0,
    mediaDispatched: 0
  };

  const activeMediaIds = new Set();
  const discoverIds = new Set();
  const settledIds = [];
  const settledSet = new Set();

  function rememberSettled(id) {
    if (settledSet.has(id)) {
      probe.dualDeliveries += 1;
      return;
    }
    settledSet.add(id);
    settledIds.push(id);
    if (settledIds.length > 512) {
      settledSet.delete(settledIds.shift());
    }
  }

  function observeReply(msg) {
    if (!msg || typeof msg !== 'object') return;
    if (msg.proto !== 'solstone.journal.tile' || msg.v !== 1) return;
    if (msg.id == null) return;

    if (activeMediaIds.delete(msg.id)) {
      probe.mediaInFlight = activeMediaIds.size;
      if (onConcurrencyChange) onConcurrencyChange(probe.mediaInFlight, probe.mediaPeak);
    }
    if (discoverIds.has(msg.id)) {
      if (msg.ok === false) {
        probe.lastDiscoverError = msg.error?.code || 'temporary_failure';
      } else if (msg.ok === true) {
        probe.lastDiscoverError = null;
      }
      discoverIds.delete(msg.id);
    }
    rememberSettled(msg.id);
  }

  function resetMediaStats() {
    activeMediaIds.clear();
    probe.mediaInFlight = 0;
    probe.mediaPeak = 0;
    probe.mediaDispatched = 0;
    if (onConcurrencyChange) onConcurrencyChange(0, 0);
  }

  async function load(path) {
    const mod = await importer(path);
    if (path.endsWith('/solstone.js')) {
      probe.solstoneJsPresent = true;
      if (typeof mod?.connect === 'function') {
        probe.transport = 'solstone.js';
      }
      return mod;
    }
    if (path.endsWith('/data.js')) {
      probe.dataJsPresent = true;
      if (!mod?.addDataHandler || !mod.listen || !mod.sendData) {
        return mod;
      }
      probe.dataJsValid = true;
      probe.transport = 'data.js';
      const handlerMap = new Map();

      return {
        addDataHandler(fn) {
          const wrapped = msg => {
            observeReply(msg);
            return fn(msg);
          };
          handlerMap.set(fn, wrapped);
          return mod.addDataHandler(wrapped);
        },
        removeDataHandler(fn) {
          const wrapped = handlerMap.get(fn) || fn;
          handlerMap.delete(fn);
          if (typeof mod.removeDataHandler === 'function') {
            return mod.removeDataHandler(wrapped);
          }
          return undefined;
        },
        listen() {
          return mod.listen();
        },
        sendData(payload) {
          const isMedia = payload?.proto === 'solstone.journal.tile' && payload?.op === 'journal.v1.media';
          const isDiscover = payload?.proto === 'solstone.journal.tile' && payload?.op === 'sys.discover';
          const id = payload?.id;
          if (isDiscover && id != null) {
            discoverIds.add(id);
          }
          if (isMedia && id != null) {
            activeMediaIds.add(id);
            probe.mediaDispatched += 1;
            probe.mediaInFlight = activeMediaIds.size;
            if (probe.mediaInFlight > probe.mediaPeak) {
              probe.mediaPeak = probe.mediaInFlight;
            }
            if (onConcurrencyChange) onConcurrencyChange(probe.mediaInFlight, probe.mediaPeak);
          }

          let out;
          try {
            out = mod.sendData(payload);
          } catch (err) {
            if (isMedia && id != null && activeMediaIds.delete(id)) {
              probe.mediaInFlight = activeMediaIds.size;
              if (onConcurrencyChange) onConcurrencyChange(probe.mediaInFlight, probe.mediaPeak);
            }
            throw err;
          }

          if (out && typeof out.then === 'function') {
            return out.then(
              reply => {
                observeReply(reply);
                return reply;
              },
              err => {
                if (isMedia && id != null && activeMediaIds.delete(id)) {
                  probe.mediaInFlight = activeMediaIds.size;
                  if (onConcurrencyChange) onConcurrencyChange(probe.mediaInFlight, probe.mediaPeak);
                }
                throw err;
              }
            );
          }
          return out;
        }
      };
    }
    return mod;
  }

  return { load, probe, resetMediaStats };
}

export function buildThumbnailPlan(availableRefs, totalSlots = 24) {
  const unique = [];
  const seen = new Set();
  for (const entry of availableRefs) {
    if (!entry || typeof entry.ref !== 'string' || !entry.ref) continue;
    if (seen.has(entry.ref)) continue;
    seen.add(entry.ref);
    unique.push(entry);
  }

  if (unique.length === 0) {
    return {
      mode: 'probe',
      uniqueCount: 0,
      slots: Array.from({ length: totalSlots }, (_, idx) => ({
        slot: idx + 1,
        ref: `diag-thumb-probe-${String(idx + 1).padStart(2, '0')}`,
        label: `probe ${idx + 1}`,
        source: 'probe'
      }))
    };
  }

  const repeated = unique.length < totalSlots;
  return {
    mode: repeated ? 'repeated' : 'distinct',
    uniqueCount: unique.length,
    slots: Array.from({ length: totalSlots }, (_, idx) => {
      const picked = unique[idx % unique.length];
      return {
        slot: idx + 1,
        ref: picked.ref,
        label: picked.label || `ref ${(idx % unique.length) + 1}`,
        source: picked.source || 'journal'
      };
    })
  };
}
