// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Sources hub (`/app/sources/`) and detail-route dispatcher (`/app/sources/<slug>`).
//
// Shows:
// 1. Top "waiting on you" strip (sync repairs + waiting staged reviews + active
//    uploads; collapses completely when calm; surfaces degraded retry notice if
//    waiting imports could not be checked).
// 2. Device-first cards (one card per paired device with only that device's
//    active sources and an honest app-scope note — never fake toggles).
// 3. Folders band (when watched folders exist).
// 4. Unified journal syncs band (Photos, Email, Granola, Plaud, and Garmin
//    when available on desktop) with 1-hop links into `/app/sources/<slug>`.

(function (global) {
  'use strict';

  const frame = global.SolSelectiveSync
    || (typeof require === 'function' ? require('./selective_sync_frame.js') : null);
  const deviceCard = global.SolDeviceCard
    || (typeof require === 'function' ? require('../static/device_card.js') : null);

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function cardinal(n) {
    return typeof global.JournalI18n.cardinalQuantity === 'function'
      ? global.JournalI18n.cardinalQuantity(n)
      : Number(n);
  }

  const COPY = {
    title: t('journal.window.sources.copy.title.sources'),
    lede: t('journal.window.sources.switcher.lede'),
    switcherLabel: t('journal.window.sources.switcher.aria.label'),
    switcherImports: t('journal.window.sources.switcher.tab.imports'),
    empty: t('journal.window.sources.copy.empty.no.devices.are.paired.yet'),
    pair: t('journal.window.sources.copy.pair.pair.a.device'),
    manage: t('journal.window.sources.copy.manage.manage.devices'),
    importFiles: t('journal.window.sources.copy.import.import.files.from.other.apps'),
    nothing: t('journal.window.sources.copy.nothing.nothing.added.yet'),
    error: t('journal.window.sources.copy.error.this.didn.t.load'),
    retry: t('journal.window.sources.copy.retry.try.again'),
    devicesHeading: t('journal.window.sources.devices.heading'),
    devicesLede: t('journal.window.sources.devices.lede'),
    syncsHeading: t('journal.window.sources.syncs.heading'),
    syncsLede: t('journal.window.sources.syncs.lede'),
    plaud: t('journal.window.sources.syncs.provider.plaud'),
    granola: t('journal.window.sources.syncs.provider.granola'),
    garmin: t('journal.window.sources.syncs.provider.garmin'),
    bluesky: t('journal.window.sources.bluesky.name'),
    email: t('journal.window.sources.email.title'),
    photos: t('journal.window.sources.photos.title'),
    syncSyncing: t('journal.window.sources.syncs.state.syncing'),
    syncPaused: t('journal.window.sources.syncs.state.paused'),
    syncUnavailable: t('journal.window.sources.syncs.unavailable'),
    garminExpiring: t('journal.window.sources.syncs.garmin.expiring'),
    loading: t('journal.window.loading.sources'),
    rowLoading: t('journal.window.shell.loading'),
  };

  const PENDING = Object.freeze({ pending: true });

  function isPending(entry) {
    return Boolean(entry && entry.pending === true);
  }

  const SOURCES_HREF = '/app/sources/';
  const EMAIL_HREF = '/app/sources/email';
  const PHOTOS_HREF = '/app/sources/photos';
  const GRANOLA_HREF = '/app/sources/granola';
  const PLAUD_HREF = '/app/sources/plaud';
  const GARMIN_HREF = '/app/sources/garmin';
  const BLUESKY_HREF = '/app/sources/bluesky';
  const HEALTH_HREF = '/app/health/';
  const NETWORK = '/app/network/';
  const IMPORT = '/app/import/';
  const IMPORT_DROP = '/app/import/?action=drop';
  const CLIENTS = '/app/network/api/clients';
  const PLAUD = '/app/settings/api/plaud';
  const GRANOLA = '/app/settings/api/granola';
  const GARMIN = '/app/settings/api/garmin';
  const BLUESKY = '/app/settings/api/bluesky';
  const EMAIL = '/app/sources/api/email';
  const PHOTOS = '/app/sources/photos/api/state';
  const FOLDERS = '/app/sources/api/folders';
  const IMPORTS_WAITING = '/app/import/api/list?needs_review=1&per_page=100';
  const CATALOG = '/app/sources/api/catalog';
  // What the list asks for. Only the first is one it can't open without.
  const READS = {
    clients: CLIENTS, plaud: PLAUD, granola: GRANOLA, garmin: GARMIN, bluesky: BLUESKY, email: EMAIL,
    photos: PHOTOS, folders: FOLDERS, imports: IMPORTS_WAITING, catalog: CATALOG,
  };
  // What each source's own page can't open without. Their scripts are only here
  // once the page is, so a case compares these with what each page asks for.
  const DETAIL_READS = {
    plaud: PLAUD, granola: GRANOLA, garmin: GARMIN, bluesky: BLUESKY, email: EMAIL, photos: PHOTOS,
    oura: '/app/settings/api/oura',
    'home-assistant': '/app/settings/api/home-assistant',
    lunchmoney: '/app/settings/api/lunchmoney',
  };
  const KEYRING_MS = 15000;

  const DEFAULT_SYNC = { status: 200, body: { connected: false, syncing: false } };
  const DEFAULT_GARMIN_SYNC = { status: 200, body: { available: false, connected: false, syncing: false } };
  const DEFAULT_BLUESKY_SYNC = { status: 200, body: { accounts: [] } };
  const DEFAULT_PHOTOS_SYNC = {
    status: 200,
    body: {
      source: 'photos',
      state: 'ready_to_set_up',
      substate: 'never_set_up',
      capable_device_kinds: [],
      devices: [],
      scan: {},
      choice: {},
      ranges: {},
      left_out: { total: 0, reasons: {} },
      progress: {},
    },
  };
  const DEFAULT_FOLDERS = { status: 200, body: { folders: [] } };
  const DEFAULT_IMPORTS = { status: 200, body: { imports: [], active_uploads: [] } };
  const DEFAULT_EMAIL_SYNC = {
    status: 200,
    body: {
      source: 'email',
      state: 'ready_to_set_up',
      phase: 'not_connected',
      connected: false,
      syncing: false,
    },
  };

  const GRANOLA_ATTENTION_KEYS = {
    invalid_key: 'journal.window.settings.granola.response.invalidkey',
    key: 'journal.window.settings.granola.response.key',
    access: 'journal.window.settings.granola.response.access',
    limited: 'journal.window.settings.granola.response.limited',
    unavailable: 'journal.window.settings.granola.response.unavailable',
    response: 'journal.window.settings.granola.response.response',
    transcript: 'journal.window.settings.granola.response.transcript',
    storage: 'journal.window.settings.granola.response.storage',
    busy: 'journal.window.settings.granola.response.busy',
    stopped: 'journal.window.settings.granola.response.stopped',
  };

  const NAMED = [
    { label: t('journal.window.sources.source.or.date.unit.label.audio'), keys: ['audio'], carried: 'audio' },
    { label: t('journal.window.sources.source.or.date.unit.label.screen'), keys: ['screen'], carried: 'screen' },
    { label: t('journal.window.sources.source.or.date.unit.label.terminal'), keys: ['terminal', 'tmux'] },
    { label: t('journal.window.sources.source.or.date.unit.label.browsers'), keys: ['browser', 'browsers', 'safari'] },
    { label: t('journal.window.sources.source.or.date.unit.label.obsidian'), keys: ['obsidian'] },
    { label: t('journal.window.sources.source.or.date.unit.label.location'), keys: ['location'], carried: 'location' },
    { label: t('journal.window.sources.source.or.date.unit.label.calendar'), keys: ['calendar'] },
    { label: t('journal.window.sources.source.or.date.unit.label.camera'), keys: ['camera'] },
    { label: t('journal.window.sources.source.or.date.unit.label.screenshots'), keys: ['screenshots'] },
    { label: t('journal.window.sources.source.or.date.unit.label.photos'), keys: ['photos'] },
    { label: t('journal.window.sources.source.or.date.unit.label.folders'), keys: ['folder', 'folders'] },
    { label: t('journal.window.sources.source.or.date.unit.label.watch'), keys: ['watch', 'watch-audio'] },
    { label: t('journal.window.sources.source.or.date.unit.label.glow'), keys: ['glow', 'watch-glow'] },
  ];

  const NOT_ROWS = { '': true, mobile: true, 'mobile-segment': true, share: true };
  const OWN_CAPTURE = ['', 'mobile', 'mobile-segment'];

  const MONTHS = [
    t('journal.window.sources.months.label.january'), t('journal.window.sources.months.label.february'), t('journal.window.sources.months.label.march'), t('journal.window.sources.months.label.april'), t('journal.window.sources.months.label.may'), t('journal.window.sources.months.label.june'),
    t('journal.window.sources.months.label.july'), t('journal.window.sources.months.label.august'), t('journal.window.sources.months.label.september'), t('journal.window.sources.months.label.october'), t('journal.window.sources.months.label.november'), t('journal.window.sources.months.label.december'),
  ];

  function parseTime(iso) {
    if (typeof iso === 'number' && Number.isFinite(iso)) {
      return iso > 1e12 ? iso : iso * 1000;
    }
    if (typeof iso !== 'string' || iso.trim() === '') return null;
    const parsed = Date.parse(iso);
    return Number.isFinite(parsed) ? parsed : null;
  }

  function delivery(client) {
    const value = client && client.source_delivery;
    return value && typeof value === 'object' ? value : {};
  }

  function carries(row, kind) {
    return Boolean(row && Array.isArray(row.carried) && row.carried.indexOf(kind) !== -1);
  }

  function sourceTime(client, spec) {
    let best = null;
    const rows = delivery(client);
    const consider = (row) => {
      if (!row) return;
      const parsed = parseTime(row.last_accepted_ingest_at);
      if (parsed !== null && (best === null || parsed > best)) best = parsed;
    };
    spec.keys.forEach((key) => consider(rows[key]));
    if (spec.carried) {
      OWN_CAPTURE.forEach((key) => {
        if (carries(rows[key], spec.carried)) consider(rows[key]);
      });
    }
    return best;
  }

  function rowsFor(clients) {
    const list = Array.isArray(clients) ? clients : [];
    const named = NAMED.filter((spec) => list.some((client) => sourceTime(client, spec) !== null));
    const namedKeys = {};
    NAMED.forEach((spec) => spec.keys.forEach((key) => { namedKeys[key] = true; }));
    const extra = [];
    list.forEach((client) => {
      const rows = delivery(client);
      Object.keys(rows).forEach((key) => {
        if (NOT_ROWS[key] || namedKeys[key]) return;
        if (parseTime(rows[key] && rows[key].last_accepted_ingest_at) === null) return;
        if (extra.indexOf(key) === -1) extra.push(key);
      });
    });
    extra.sort();
    return named.concat(extra.map((key) => ({
      label: t('journal.window.sources.source.or.date.unit.label.other'),
      keys: [key],
    })));
  }

  function headingTime(client, rows) {
    const device = parseTime(client && client.last_accepted_ingest_at);
    const sourceTimes = rows
      .map((row) => sourceTime(client, row))
      .filter((time) => time !== null);
    if (device === null) return sourceTimes.length === 0 ? { kind: 'nothing' } : { kind: 'omit' };
    if (sourceTimes.length === 0 || device > Math.max.apply(null, sourceTimes)) {
      return { kind: 'time', ms: device };
    }
    return { kind: 'omit' };
  }

  function latestActivityMs(client, rows) {
    let best = parseTime(client && client.last_accepted_ingest_at);
    rows.forEach((row) => {
      const time = sourceTime(client, row);
      if (time !== null && (best === null || time > best)) best = time;
    });
    return best;
  }

  function ymd(ms, timeZone) {
    const parts = new Intl.DateTimeFormat('en-US', {
      timeZone: timeZone,
      year: 'numeric',
      month: '2-digit',
      day: '2-digit',
    }).formatToParts(new Date(ms));
    const read = (type) => Number(parts.find((part) => part.type === type).value);
    return { y: read('year'), m: read('month'), d: read('day') };
  }

  function previousDay(y, m, d) {
    const date = new Date(Date.UTC(y, m - 1, d));
    date.setUTCDate(date.getUTCDate() - 1);
    return { y: date.getUTCFullYear(), m: date.getUTCMonth() + 1, d: date.getUTCDate() };
  }

  function relative(value, nowMs, timeZone) {
    const dc = deviceCard || global.SolDeviceCard;
    if (dc && typeof dc.formatRelativeAgo === 'function') {
      return dc.formatRelativeAgo(value, nowMs, { timeZone });
    }
    const then = typeof value === 'number' ? value : parseTime(value);
    if (then === null) return '';
    const delta = nowMs - then;
    if (delta < 60000) return t('journal.window.shared.status.pane.visible.text.just.now');
    if (typeof global.relativeTime === 'function' && delta < 24 * 3600 * 1000) {
      return global.relativeTime(delta, 'journal.window.shared.status.pane.age.elapsed');
    }
    const now = ymd(nowMs, timeZone);
    const day = ymd(then, timeZone);
    const month = MONTHS[day.m - 1];
    if (day.y === now.y) return month + ' ' + day.d;
    return month + ' ' + day.d + ', ' + day.y;
  }

  function heading(client, allClients) {
    const dc = deviceCard || global.SolDeviceCard;
    if (dc && typeof dc.canonicalLabel === 'function') {
      return dc.canonicalLabel(client, allClients);
    }
    if (typeof client?.disambiguated_label === 'string' && client.disambiguated_label.trim() !== '') {
      return client.disambiguated_label.trim();
    }
    const fields = ['display_label', 'owner_label', 'device_label'];
    for (let i = 0; i < fields.length; i += 1) {
      const value = client && client[fields[i]];
      if (typeof value === 'string' && value.trim() !== '') return value.trim();
    }
    return t('journal.window.health.status.an.unnamed.device');
  }

  function kindWord(client) {
    const reported = (client && client.reported) || {};
    const platform = String(reported.platform || '').trim().toLowerCase();
    const type = reported.device_type == null ? null : String(reported.device_type).trim().toLowerCase();
    if (platform === 'macos') return 'mac';
    if (platform === 'ios' && type === 'phone') return 'iphone';
    if (platform === 'ios' && type === 'tablet') return 'ipad';
    if (platform === 'ipados' && type === 'tablet') return 'ipad';
    if (platform === 'android' && type === 'phone') return 'phone';
    if (platform === 'android' && type === 'tablet') return 'tablet';
    if (platform === 'android') return null;
    if (platform === 'windows' || platform === 'linux') {
      if (type === 'phone') return 'phone';
      if (type === 'tablet') return 'tablet';
      return 'computer';
    }
    if (platform === 'watchos') return 'watch';
    return null;
  }

  function failed(status, body) {
    if (status !== 200) return true;
    if (!body || !Array.isArray(body.clients)) return true;
    return body.clients.some((client) => {
      const reason = client && client.unassessed_reason;
      return reason === 'activity_unreadable' || reason === 'activity_malformed';
    });
  }

  function garminHidden(entry) {
    return Boolean(entry && entry.status === 200 && entry.body && typeof entry.body === 'object' && entry.body.available === false);
  }

  function syncFailed(entry) {
    if (!entry || entry.status !== 200) return true;
    if (!entry.body || typeof entry.body !== 'object') return true;
    return typeof entry.body.connected !== 'boolean';
  }

  function emailFailed(entry) {
    if (!entry || entry.status !== 200) return true;
    if (!entry.body || typeof entry.body !== 'object') return true;
    return typeof entry.body.phase !== 'string';
  }

  function blueskyFailed(entry) {
    if (!entry || entry.status !== 200) return true;
    if (!entry.body || typeof entry.body !== 'object') return true;
    return !Array.isArray(entry.body.accounts);
  }

  function blueskyAccountLabel(acct) {
    if (!acct || typeof acct !== 'object') return '';
    const handle = typeof acct.handle === 'string' ? acct.handle.trim() : '';
    if (handle) return handle.startsWith('@') ? handle : '@' + handle;
    return typeof acct.did === 'string' ? acct.did.trim() : '';
  }

  function blueskyItemTotal(counts) {
    if (!counts || typeof counts !== 'object') return 0;
    return (
      Number(counts.post || 0)
      + Number(counts.article || 0)
      + Number(counts.repost || 0)
      + Number(counts.like || 0)
    );
  }

  function blueskyShortAttentionReason(acct) {
    const label = blueskyAccountLabel(acct);
    const code = acct && acct.error && typeof acct.error.code === 'string' ? acct.error.code.trim() : '';
    if (code === 'storage') {
      return t('journal.window.sources.bluesky.state.attn.storage.short', [['account', label]]);
    }
    if (
      code === 'pds_unreachable'
      || code === 'offline'
      || code === 'unreadable_records'
      || code === 'host_migration_failed'
    ) {
      return t('journal.window.sources.bluesky.state.attn.host.short', [['pds', (acct && acct.pds) || label]]);
    }
    return t('journal.window.sources.bluesky.state.attn.account.short', [['account', label]]);
  }

  function photosDisabled(entry) {
    if (!entry || entry.status !== 404 || !entry.body || typeof entry.body !== 'object') return false;
    return entry.body.reason_code === 'photos_library_disabled';
  }

  function photosFailed(entry) {
    if (photosDisabled(entry)) return false;
    if (!entry || entry.status !== 200) return true;
    if (!entry.body || typeof entry.body !== 'object') return true;
    return typeof entry.body.state !== 'string';
  }

  function importsFailed(entry) {
    if (!entry || entry.status !== 200) return true;
    if (!entry.body || typeof entry.body !== 'object') return true;
    return !Array.isArray(entry.body.imports) && !Array.isArray(entry.body.active_uploads);
  }

  function catalogHidden(entry) {
    return Boolean(entry && entry.status === 404);
  }

  function catalogFailed(entry) {
    if (catalogHidden(entry)) return false;
    if (!entry || entry.status !== 200) return true;
    if (!entry.body || typeof entry.body !== 'object') return true;
    return !Array.isArray(entry.body.importers);
  }

  function syncAttention(id, data) {
    if (!data) return '';
    if (id === 'granola') {
      if (!data.connected) return '';
      const code = typeof data.attention_code === 'string' ? data.attention_code.trim() : '';
      if (code && Object.prototype.hasOwnProperty.call(GRANOLA_ATTENTION_KEYS, code)) {
        return t(GRANOLA_ATTENTION_KEYS[code]);
      }
      const msg = typeof data.attention === 'string' ? data.attention.trim() : '';
      return msg;
    }
    if (id === 'plaud') {
      const attention = typeof data.attention === 'string' ? data.attention.trim() : '';
      if (attention !== '') return attention;
      const code = typeof data.attention_code === 'string' ? data.attention_code.trim() : '';
      if (code === 'credentials_unreadable') {
        return t('journal.window.settings.plaud.response.credentials.unreadable');
      }
      if (code !== '') return t('journal.window.settings.plaud.response.storage');
      return '';
    }
    if (id === 'garmin') {
      if (!data.connected) return '';
      const attention = typeof data.attention === 'string' ? data.attention.trim() : '';
      if (attention !== '') return attention;
      if (data.key_expiring_soon === true || data.attention_code === 'key_expiring') return COPY.garminExpiring;
      return '';
    }
    const attention = typeof data.attention === 'string' ? data.attention.trim() : '';
    return attention;
  }

  function unpackPayload(payload) {
    const catalog = payload && Object.prototype.hasOwnProperty.call(payload, 'catalog')
      ? payload.catalog
      : null;
    if (payload && payload.clients && typeof payload.clients === 'object') {
      return {
        clients: payload.clients,
        plaud: payload.plaud || DEFAULT_SYNC,
        granola: payload.granola || DEFAULT_SYNC,
        garmin: payload.garmin || DEFAULT_GARMIN_SYNC,
        bluesky: payload.bluesky || DEFAULT_BLUESKY_SYNC,
        email: payload.email || DEFAULT_EMAIL_SYNC,
        photos: payload.photos || DEFAULT_PHOTOS_SYNC,
        folders: payload.folders || DEFAULT_FOLDERS,
        imports: payload.imports || DEFAULT_IMPORTS,
        catalog: catalog,
      };
    }
    return {
      clients: payload || { status: 0, body: null },
      plaud: (payload && payload.plaud) || DEFAULT_SYNC,
      granola: (payload && payload.granola) || DEFAULT_SYNC,
      garmin: (payload && payload.garmin) || DEFAULT_GARMIN_SYNC,
      bluesky: (payload && payload.bluesky) || DEFAULT_BLUESKY_SYNC,
      email: (payload && payload.email) || DEFAULT_EMAIL_SYNC,
      photos: (payload && payload.photos) || DEFAULT_PHOTOS_SYNC,
      folders: (payload && payload.folders) || DEFAULT_FOLDERS,
      imports: (payload && payload.imports) || DEFAULT_IMPORTS,
      catalog: catalog,
    };
  }

  function el(doc, tag, className) {
    const node = doc.createElement(tag);
    if (className) node.className = className;
    return node;
  }

  function text(doc, tag, className, value) {
    const node = el(doc, tag, className);
    node.textContent = value;
    return node;
  }

  function link(doc, className, label, href) {
    const node = text(doc, 'a', className, label);
    node.setAttribute('href', href);
    return node;
  }

  function emailAttentionText(data) {
    const reason = (data && data.attention_reason) || 'password_rejected';
    const provider = String((data && data.provider) || 'gmail').toLowerCase();
    const isImapProvider = provider === 'imap';
    const authMode = String((data && data.auth_mode) || '').toLowerCase();
    const isMicrosoftProvider = provider === 'microsoft' || authMode === 'microsoft_graph';
    const isOAuthAccount = authMode === 'oauth';
    const isOAuthReason = isOAuthAccount
      && (reason === 'auth_oauth_required'
        || reason === 'oauth_required'
        || reason === 'auth_failed'
        || reason === 'password_rejected');
    const isPasswordReason = !isOAuthAccount
      && !isMicrosoftProvider
      && (reason === 'password_rejected'
        || reason === 'auth_failed'
        || reason === 'auth_app_password_required'
        || reason === 'app_password_required'
        || reason === 'auth_password_expired'
        || reason === 'password_expired');
    const gmailOffered = Boolean(data && data.gmail_sign_in_offered === true);
    const microsoftOffered = Boolean(data && data.microsoft_sign_in_offered === true);
    const custody = (data && data.sign_in_custody) || {};
    if (reason === 'keyring_locked') {
      return t('journal.window.sources.email.keyring.row', [['system', custody.system]]);
    }
    if (reason === 'microsoft_sign_in_stopped') {
      return microsoftOffered
        ? t('journal.window.sources.email.microsoft.stopped.row')
        : t('journal.window.sources.email.microsoft.stopped.row.nooffer');
    }
    if (reason === 'microsoft_sign_in_needed') {
      return microsoftOffered
        ? t('journal.window.sources.email.microsoft.needed.row')
        : t('journal.window.sources.email.microsoft.needed.row.nooffer');
    }
    if (reason === 'gmail_sign_in_stopped') {
      return gmailOffered
        ? t('journal.window.sources.email.gmail.stopped.row')
        : t('journal.window.sources.email.gmail.stopped.row.nooffer');
    }
    if (reason === 'gmail_sign_in_needed') {
      if (gmailOffered && custody.temporary_ended) {
        return t('journal.window.sources.email.storage.lost.row');
      }
      return gmailOffered
        ? t('journal.window.sources.email.gmail.needed.row')
        : t('journal.window.sources.email.gmail.needed.row.nooffer');
    }
    if (reason === 'mail_sign_in_needed') {
      return t('journal.window.sources.email.imap.row.attention.needed');
    }
    if (reason === 'all_mail_hidden' || reason === 'imap_disabled') {
      return isImapProvider
        ? t('journal.window.sources.email.imap.row.attention.imap')
        : t('journal.window.sources.email.row.attention.imap');
    }
    if (reason === 'unreachable') {
      if (isMicrosoftProvider) {
        return t('journal.window.sources.email.microsoft.row.attention.unreachable');
      }
      return isImapProvider
        ? t('journal.window.sources.email.imap.row.attention.unreachable')
        : t('journal.window.sources.email.row.attention.unreachable');
    }
    if (reason === 'sync_incomplete') {
      return t('journal.window.sources.email.row.attention.incomplete');
    }
    if (reason === 'storage') {
      return t('journal.window.sources.email.row.attention.storage');
    }
    if (isOAuthReason) return t('journal.window.sources.email.imap.row.attention.oauth');
    if (isPasswordReason) {
      return isImapProvider
        ? t('journal.window.sources.email.imap.row.attention.password')
        : t('journal.window.sources.email.row.attention.password');
    }
    if (isMicrosoftProvider) {
      return t('journal.window.sources.email.microsoft.row.attention.general');
    }
    return isImapProvider
      ? t('journal.window.sources.email.imap.row.attention.general')
      : t('journal.window.sources.email.row.attention.general');
  }

  function photosDeviceSummary(devices) {
    if (!Array.isArray(devices) || devices.length === 0) return '';
    const seen = [];
    devices.forEach((d) => {
      const n = d && typeof d.name === 'string' ? d.name.trim() : '';
      if (n && seen.indexOf(n) === -1) seen.push(n);
    });
    return global.JournalI18n.list(seen);
  }

  function attentionPhotosDevices(devices, isAlbum) {
    if (!Array.isArray(devices) || devices.length === 0) return [];
    const byReason = devices.filter((d) => {
      const reason = d && typeof d.attention_reason === 'string' ? d.attention_reason.trim() : '';
      if (!reason) return false;
      return isAlbum
        ? reason === 'smart_album_contract_failed'
        : (reason === 'access_limited' || reason === 'access_off' || reason === 'access_restricted');
    });
    if (byReason.length > 0) return byReason;
    if (isAlbum) return devices;
    const bad = devices.filter((d) => {
      const acc = d && d.access_state ? String(d.access_state) : '';
      return acc === 'limited' || acc === 'denied' || acc === 'restricted';
    });
    return bad.length > 0 ? bad : devices;
  }

  function photosAttentionText(data) {
    const substate = (data && data.substate) || '';
    const isAlbum = substate === 'album_contract_error'
      || (data && data.attention_reason === 'smart_album_contract_failed');
    if (isAlbum) return t('journal.window.sources.photos.row.attention.album');
    const attnDevices = attentionPhotosDevices(data && data.devices, false);
    const isRestricted = substate === 'access_restricted'
      || (data && data.attention_reason === 'access_restricted')
      || (
        (substate === 'access_off' || (data && data.attention_reason === 'access_off'))
        && attnDevices.length > 0
        && attnDevices.every((d) => String((d && d.access_state) || '').toLowerCase() === 'restricted')
      );
    const named = [];
    attnDevices.forEach((d) => {
      const n = d && typeof d.name === 'string' ? d.name.trim() : '';
      if (n && named.indexOf(n) === -1) named.push(n);
    });
    if (isRestricted) {
      if (attnDevices.length === 1 && named.length === 1) {
        return t('journal.window.sources.photos.attention.restricted', [['device', named[0]]]);
      }
      return t('journal.window.sources.photos.attention.restricted.nodevice');
    }
    if (attnDevices.length === 1 && named.length === 1) {
      const isMac = attnDevices[0]
        && typeof attnDevices[0].kind === 'string'
        && attnDevices[0].kind.trim().toLowerCase() === 'mac';
      return t(
        isMac
          ? 'journal.window.sources.photos.row.attention.access.mac'
          : 'journal.window.sources.photos.row.attention.access',
        [['device', named[0]]],
      );
    }
    return t('journal.window.sources.photos.row.attention.access.nodevice');
  }

  function paintSwitcher(doc) {
    const header = el(doc, 'header', 'intake-switcher');
    header.appendChild(text(doc, 'h1', 'sr-only', COPY.title));
    const top = el(doc, 'div', 'intake-switcher-top');
    const nav = el(doc, 'nav', 'intake-switcher-nav');
    nav.setAttribute('aria-label', COPY.switcherLabel);
    const sourcesTab = link(doc, 'intake-switcher-tab sources-current', COPY.title, SOURCES_HREF);
    sourcesTab.setAttribute('aria-current', 'page');
    const importsTab = link(doc, 'intake-switcher-tab sources-import', COPY.switcherImports, IMPORT);
    nav.appendChild(sourcesTab);
    nav.appendChild(importsTab);
    top.appendChild(nav);
    header.appendChild(top);
    header.appendChild(text(doc, 'p', 'intake-switcher-lede', COPY.lede));
    return header;
  }

  function isPhotoOnlyFolder(folder) {
    const ps = folder && folder.photo_status && typeof folder.photo_status === 'object'
      ? folder.photo_status
      : null;
    if (!ps) return false;
    const kinds = Array.isArray(folder.kinds) ? folder.kinds : [];
    const itemsCount = Number(folder.items_count || 0);
    const segmentsCount = Number(folder.segments_count || 0);
    const addedMs = parseTime(folder.last_added_at);
    return itemsCount === 0
      && segmentsCount === 0
      && addedMs === null
      && (kinds.length === 0 || kinds.every((k) => k === 'photos'));
  }

  function collectWaitingItems(unpacked, opts) {
    const items = [];
    const f = frame || global.SolSelectiveSync;

    // 1. Sync repairs / attention
    if (!isPending(unpacked.email) && !emailFailed(unpacked.email)) {
      const ed = unpacked.email.body;
      if (ed.state === 'needs_attention' || ed.phase === 'needs_attention') {
        items.push({
          kind: 'repair',
          id: 'email',
          title: t('journal.window.sources.waiting.repair.title', [['source', COPY.email]]),
          meta: emailAttentionText(ed),
          actionLabel: t('journal.window.sources.email.row.fix'),
          actionHref: EMAIL_HREF,
        });
      }
    }
    if (!isPending(unpacked.photos) && !photosDisabled(unpacked.photos) && !photosFailed(unpacked.photos)) {
      const pd = unpacked.photos.body;
      if (pd.state === 'needs_attention') {
        items.push({
          kind: 'repair',
          id: 'photos',
          title: t('journal.window.sources.waiting.repair.title', [['source', COPY.photos]]),
          meta: photosAttentionText(pd),
          actionLabel: t('journal.window.sources.photos.row.open'),
          actionHref: PHOTOS_HREF,
        });
      }
    }
    if (!isPending(unpacked.granola) && !syncFailed(unpacked.granola)) {
      const gd = unpacked.granola.body;
      const attn = syncAttention('granola', gd);
      if (attn) {
        items.push({
          kind: 'repair',
          id: 'granola',
          title: t('journal.window.sources.waiting.repair.title', [['source', COPY.granola]]),
          meta: attn,
          actionLabel: gd.attention_code === 'key'
            ? t('journal.window.sources.syncs.action.new.key')
            : t('journal.window.sources.syncs.action.fix'),
          actionHref: GRANOLA_HREF,
        });
      }
    }
    if (!isPending(unpacked.plaud) && !syncFailed(unpacked.plaud)) {
      const pld = unpacked.plaud.body;
      const attn = syncAttention('plaud', pld);
      if (attn) {
        items.push({
          kind: 'repair',
          id: 'plaud',
          title: t('journal.window.sources.waiting.repair.title', [['source', COPY.plaud]]),
          meta: attn,
          actionLabel: pld.attention_code === 'auth' || pld.attention_code === 'credentials_unreadable'
            ? t('journal.window.sources.syncs.action.sign.in.again')
            : t('journal.window.sources.syncs.action.fix'),
          actionHref: PLAUD_HREF,
        });
      }
    }
    for (const source of unpacked.catalog?.body?.syncs || []) {
      if (['home-assistant', 'lunchmoney'].includes(source?.slug) && source.status === 'attention') {
        items.push({ kind: 'repair', id: source.slug, title: t('journal.window.sources.waiting.repair.title', [['source', source.name]]),
          meta: source.status_label, actionLabel: t('journal.window.sources.syncs.action.open', [['source', source.name]]), actionHref: source.href });
      }
    }
    const ouraCatalog = !isPending(unpacked.catalog)
      && !catalogFailed(unpacked.catalog)
      && !catalogHidden(unpacked.catalog)
      && Array.isArray(unpacked.catalog?.body?.syncs)
      ? unpacked.catalog.body.syncs.find((s) => s && s.slug === 'oura')
      : null;
    if (ouraCatalog && ouraCatalog.status === 'attention') {
      const ouraCode = typeof ouraCatalog.attention_code === 'string' ? ouraCatalog.attention_code.trim() : '';
      const ouraMeta = ouraCode === 'auth'
        ? t('journal.window.sources.oura.attention.auth')
        : ouraCode === 'membership'
          ? t('journal.window.sources.oura.attention.membership')
          : String(ouraCatalog.status_label || '');
      items.push({
        kind: 'repair',
        id: 'oura',
        title: t('journal.window.sources.waiting.repair.title', [['source', ouraCatalog.name]]),
        meta: ouraMeta,
        actionLabel: ouraCode === 'auth'
          ? t('journal.window.sources.syncs.action.sign.in.again')
          : t('journal.window.sources.syncs.action.open', [['source', ouraCatalog.name]]),
        actionHref: '/app/sources/oura',
      });
    }
    if (!isPending(unpacked.garmin) && !garminHidden(unpacked.garmin) && !syncFailed(unpacked.garmin)) {
      const gmd = unpacked.garmin.body;
      const attn = syncAttention('garmin', gmd);
      if (attn) {
        const expiringOnly = gmd.attention_code === 'key_expiring'
          || (!gmd.attention && gmd.key_expiring_soon === true);
        const needsKey = expiringOnly || gmd.attention_code === 'key' || gmd.key_expiring_soon === true;
        items.push({
          kind: 'repair',
          id: 'garmin',
          title: expiringOnly
            ? t('journal.window.sources.waiting.repair.expiring', [['source', COPY.garmin]])
            : t('journal.window.sources.waiting.repair.title', [['source', COPY.garmin]]),
          meta: attn,
          actionLabel: needsKey
            ? t('journal.window.sources.syncs.action.new.key')
            : t('journal.window.sources.syncs.action.fix'),
          actionHref: GARMIN_HREF,
        });
      }
    }
    if (!isPending(unpacked.bluesky) && !blueskyFailed(unpacked.bluesky)) {
      const accounts = unpacked.bluesky.body.accounts;
      accounts.forEach((acct) => {
        if (!acct || !acct.connected) return;
        if (acct.state !== 'needs_attention' && acct.phase !== 'needs_attention') return;
        const label = blueskyAccountLabel(acct);
        items.push({
          kind: 'repair',
          id: 'bluesky',
          focusKey: 'waiting-bluesky|' + String(acct.did || ''),
          title: t('journal.window.sources.bluesky.waiting.title', [['account', label || COPY.bluesky]]),
          meta: t('journal.window.sources.bluesky.waiting.meta', [['reason', blueskyShortAttentionReason(acct)]]),
          actionLabel: t('journal.window.sources.bluesky.row.action.open'),
          actionHref: BLUESKY_HREF,
        });
      });
    }
    folderRowsFrom(unpacked.folders).forEach((folder) => {
      const ps = folder && folder.photo_status;
      if (ps && ps.state === 'needs_attention') {
        const col = ps.collection || {};
        const fid = String(folder.id || col.folder_id || '');
        if (!fid) return;
        const cid = String(folder.device_id || col.device_cid || '');
        const devName = folderPhotoDeviceName(folder, ps);
        const folderName = String(folder.name || ps.display_name || fid);
        items.push({
          kind: 'repair',
          id: 'folder-photos',
          focusKey: 'waiting-folder|' + cid + '|' + fid,
          title: t('journal.window.sources.waiting.repair.title', [['source', folderName]]),
          meta: folderPhotoRowAttentionText(ps, devName),
          actionLabel: t('journal.window.sources.folders.photos.row.action.open'),
          actionHref: folderPhotoHref(fid, cid),
        });
        return;
      }
      if (folder && folder.state === 'needs_attention' && !isPhotoOnlyFolder(folder)) {
        const fid = String(folder.id || '');
        const cid = String(folder.device_id || '');
        const folderName = String(folder.name || fid || '');
        const devLabel = String(folder.device_label || '').trim();
        items.push({
          kind: 'repair',
          id: 'folder',
          focusKey: 'waiting-folder-decl|' + cid + '|' + fid,
          title: t('journal.window.sources.waiting.repair.title', [['source', folderName]]),
          meta: t('journal.window.sources.folders.attention', [['device', devLabel || 'this device']]),
          actionLabel: COPY.manage,
          actionHref: NETWORK,
        });
      }
    });

    // 2. Waiting staged bulk imports (`imports[].needs_review`)
    const importsPending = isPending(unpacked.imports);
    const importsOk = !importsPending && !importsFailed(unpacked.imports);
    if (importsOk) {
      const rows = Array.isArray(unpacked.imports.body.imports) ? unpacked.imports.body.imports : [];
      rows.forEach((row) => {
        if (!row || row.needs_review !== true || !row.timestamp) return;
        const sourceLabel = String(row.source_display || row.source_type || '').trim();
        const title = sourceLabel
          ? t('journal.window.sources.waiting.staged.title', [['source', sourceLabel]])
          : t('journal.window.sources.waiting.staged.title.generic');
        const metaParts = [];
        const filename = String(row.filename || '').trim();
        if (filename && filename.toLowerCase() !== sourceLabel.toLowerCase()) {
          metaParts.push(filename);
        }
        const whenMs = parseTime(row.imported_at);
        if (whenMs !== null) {
          metaParts.push(relative(whenMs, opts.now, opts.timeZone));
        }
        items.push({
          kind: 'staged',
          id: String(row.timestamp),
          title,
          meta: metaParts.join(' \u00b7 '),
          actionLabel: t('journal.window.sources.waiting.staged.action'),
          actionHref: IMPORT + encodeURIComponent(String(row.timestamp)),
        });
      });

      // 3. Active uploads (`active_uploads[]`)
      const uploads = Array.isArray(unpacked.imports.body.active_uploads) ? unpacked.imports.body.active_uploads : [];
      uploads.forEach((u) => {
        if (!u || (u.status && u.status !== 'open')) return;
        const name = String(u.filename || u.source_hint || '').trim() || COPY.switcherImports;
        const phase = String(u.phase || 'sending').toLowerCase();
        let titleKey = 'journal.window.sources.waiting.upload.sending';
        if (phase === 'paused') titleKey = 'journal.window.sources.waiting.upload.paused';
        else if (phase === 'checking') titleKey = 'journal.window.sources.waiting.upload.checking';

        const totalBytes = Number(u.total_bytes || 0);
        const nextOffset = Math.max(0, Number(u.next_offset || 0));
        const metaParts = [];
        let pct = null;
        if (totalBytes > 0) {
          const sentLabel = f && typeof f.formatBytes === 'function' ? f.formatBytes(Math.min(nextOffset, totalBytes)) : String(nextOffset);
          const totalLabel = f && typeof f.formatBytes === 'function' ? f.formatBytes(totalBytes) : String(totalBytes);
          metaParts.push(t('journal.window.sources.waiting.upload.progress', [
            ['sent', sentLabel],
            ['total', totalLabel],
          ]));
          pct = phase === 'checking'
            ? 100
            : Math.max(0, Math.min(100, Math.round((nextOffset / totalBytes) * 100)));
        } else if (phase === 'checking') {
          pct = 100;
        }
        const deviceNoun = String(u.device_noun || '').trim();
        const deviceLower = deviceNoun.toLowerCase();
        const importedVia = String(u.imported_via || '').trim().toLowerCase();
        const isBrowser = deviceLower === 'browser'
          || importedVia === 'web_dashboard'
          || importedVia === 'browser';
        const isKnownDevice = Boolean(deviceNoun) && !isBrowser;
        if (isBrowser) {
          metaParts.push(t('journal.window.sources.waiting.upload.from.browser'));
        } else if (isKnownDevice) {
          metaParts.push(t('journal.window.sources.waiting.upload.from', [['device', deviceNoun]]));
        }
        if (phase === 'checking' || (isKnownDevice && phase !== 'paused')) {
          metaParts.push(t('journal.window.sources.waiting.upload.leave'));
        }
        items.push({
          kind: 'upload',
          id: String(u.upload_id || name),
          phase,
          pct,
          title: t(titleKey, [['name', name]]),
          meta: metaParts.join(' \u00b7 '),
          actionLabel: t('journal.window.sources.waiting.upload.action'),
          actionHref: IMPORT,
        });
      });
    }

    return { items, importsErrored: !importsPending && !importsOk };
  }

  function paintWaiting(doc, root, unpacked, opts) {
    const collected = collectWaitingItems(unpacked, opts);
    if (collected.items.length === 0 && !collected.importsErrored) {
      return null;
    }
    const f = frame || global.SolSelectiveSync;
    const needsOwnerAction = collected.items.some((item) => (
      item.kind === 'repair'
      || item.kind === 'staged'
      || (item.kind === 'upload' && item.phase === 'paused')
    ));
    const section = el(
      doc,
      'section',
      !needsOwnerAction && !collected.importsErrored && collected.items.length > 0
        ? 'sources-waiting is-active-only'
        : 'sources-waiting',
    );
    section.setAttribute('aria-labelledby', 'sources-waiting-title');
    const headingKey = needsOwnerAction
      ? 'journal.window.sources.waiting.heading'
      : collected.items.length > 0
        ? 'journal.window.sources.waiting.heading.active'
        : 'journal.window.sources.waiting.heading.check';

    const head = el(doc, 'div', 'sources-waiting-head');
    const headCopy = el(doc, 'div', 'sources-waiting-head-copy');
    const headingNode = text(doc, 'h2', 'sources-waiting-title', t(headingKey));
    headingNode.setAttribute('id', 'sources-waiting-title');
    headCopy.appendChild(headingNode);
    if (needsOwnerAction) {
      headCopy.appendChild(text(doc, 'p', 'sources-waiting-lede', t('journal.window.sources.waiting.lede')));
    }
    head.appendChild(headCopy);

    if (collected.items.length > 0) {
      const countText = t('journal.window.sources.waiting.count', [
        ['quantity', cardinal(collected.items.length)],
        ['count', f && typeof f.formatCount === 'function' ? f.formatCount(collected.items.length) : String(collected.items.length)],
      ]);
      head.appendChild(text(doc, 'span', 'sources-waiting-count', countText));
    }
    section.appendChild(head);

    if (collected.items.length > 0) {
      const list = el(doc, 'ul', 'sources-waiting-list');
      collected.items.forEach((item) => {
        const li = el(doc, 'li', 'sources-waiting-row is-' + item.kind);
        li.setAttribute('data-waiting-kind', item.kind);
        li.setAttribute('data-waiting-id', item.focusKey || item.id);

        const body = el(doc, 'div', 'sources-waiting-main');
        body.appendChild(text(doc, 'strong', 'sources-waiting-item-title', item.title));
        if (item.meta) {
          body.appendChild(text(doc, 'span', 'sources-waiting-item-meta', item.meta));
        }
        if (item.kind === 'upload' && item.pct !== null) {
          const track = el(doc, 'div', item.phase === 'paused' ? 'ss-prog-track paused' : 'ss-prog-track');
          const fill = el(doc, 'div', 'ss-prog-fill');
          fill.setAttribute('style', 'width:' + String(item.pct) + '%');
          track.appendChild(fill);
          body.appendChild(track);
        }
        li.appendChild(body);

        const actCls = item.kind === 'repair' || item.kind === 'staged'
          ? 'sources-waiting-action pri sources-waiting-action-' + item.id
          : 'sources-waiting-action sources-waiting-action-' + item.id;
        const actionNode = link(doc, actCls, item.actionLabel, item.actionHref);
        if (item.focusKey) {
          actionNode.setAttribute('data-focus-key', item.focusKey);
        }
        li.appendChild(actionNode);
        list.appendChild(li);
      });
      section.appendChild(list);
    }

    if (collected.importsErrored) {
      const degraded = el(doc, 'div', 'sources-waiting-degraded');
      degraded.setAttribute('role', 'status');
      degraded.appendChild(text(doc, 'span', 'sources-waiting-degraded-text', t('journal.window.sources.waiting.load.failed')));
      const retryBtn = text(doc, 'button', 'sources-retry-waiting', t('journal.window.sources.waiting.retry'));
      retryBtn.setAttribute('type', 'button');
      retryBtn.setAttribute('data-retry-waiting', 'true');
      retryBtn.addEventListener('click', () => load(doc, root, opts, true));
      degraded.appendChild(retryBtn);
      section.appendChild(degraded);
    }

    return section;
  }

  function deviceAttentionSources(client) {
    const rows = delivery(client);
    const labels = [];
    NAMED.forEach((spec) => {
      const hit = spec.keys.some((k) => rows[k] && rows[k].state === 'needs_attention');
      if (hit && labels.indexOf(spec.label) === -1) labels.push(spec.label);
    });
    return labels;
  }

  function hasSourceDeliveryAttention(client) {
    const rows = delivery(client);
    return Object.keys(rows).some((k) => rows[k] && rows[k].state === 'needs_attention');
  }

  function deviceNeedsAttention(client) {
    const dc = deviceCard || global.SolDeviceCard;
    if (dc && typeof dc.deviceNeedsAttention === 'function') {
      return dc.deviceNeedsAttention(client);
    }
    if (!client || typeof client !== 'object') return false;
    return client.failing === true
      || client.capture_state === 'degraded'
      || hasSourceDeliveryAttention(client);
  }

  function deviceHasSecurityAdvisory(client) {
    const dc = deviceCard || global.SolDeviceCard;
    if (dc && typeof dc.hasSecurityAdvisory === 'function') {
      return dc.hasSecurityAdvisory(client);
    }
    return Boolean(
      client
      && client.security_advisory
      && typeof client.security_advisory === 'object'
      && typeof client.security_advisory.fixed_in === 'string'
      && client.security_advisory.fixed_in.trim() !== '',
    );
  }

  function paintDeviceCard(doc, client, opts, displayName, allClients) {
    const dc = deviceCard || global.SolDeviceCard;
    if (dc && typeof dc.renderCard === 'function') {
      return dc.renderCard(doc, client, {
        mode: 'sources',
        allClients: allClients,
        displayName: displayName,
        nowMs: opts && opts.now,
        timeZone: opts && opts.timeZone,
      });
    }
    const isAttention = deviceNeedsAttention(client);
    const card = el(
      doc,
      'article',
      isAttention ? 'sources-card sources-device is-attention' : 'sources-card sources-device',
    );
    const name = displayName || heading(client, allClients);
    card.setAttribute('data-device', name);
    return card;
  }

  function markDevice(node, client) {
    const id = client.cid || client.cid_short;
    if (id) node.setAttribute('data-place', 'device:' + id);
    return node;
  }

  function paintDevices(doc, root, clientsEntry, opts) {
    const band = el(doc, 'section', 'sources-devices-band');
    band.setAttribute('aria-labelledby', 'sources-devices-title');

    const head = el(doc, 'div', 'sources-band-head');
    const headTop = el(doc, 'div', 'sources-band-head-top');
    const title = text(doc, 'h2', 'sources-section-title', COPY.devicesHeading);
    title.setAttribute('id', 'sources-devices-title');
    headTop.appendChild(title);
    head.appendChild(headTop);
    head.appendChild(text(doc, 'p', 'sources-section-lede', COPY.devicesLede));
    band.appendChild(head);

    if (isPending(clientsEntry)) {
      const loading = text(doc, 'p', 'sources-loading', COPY.loading);
      loading.setAttribute('role', 'status');
      loading.setAttribute('aria-live', 'polite');
      band.appendChild(loading);
      return band;
    }
    const status = clientsEntry ? clientsEntry.status : 0;
    const body = clientsEntry && clientsEntry.body;
    if (failed(status, body)) {
      band.appendChild(text(doc, 'p', 'sources-error', COPY.error));
      const button = text(doc, 'button', 'sources-retry', COPY.retry);
      button.setAttribute('type', 'button');
      button.setAttribute('data-retry', 'true');
      button.addEventListener('click', () => load(doc, root, opts, true));
      band.appendChild(button);
      return band;
    }
    const dc = deviceCard || global.SolDeviceCard;
    const allClients = body.clients;
    if (allClients.length > 0) {
      headTop.appendChild(link(doc, 'sources-manage', COPY.manage, NETWORK));
    }
    const clients = allClients.filter((client) => {
      if (dc && typeof dc.isPeerDevice === 'function' && dc.isPeerDevice(client)) return false;
      if (dc && typeof dc.isCliNoCapture === 'function' && dc.isCliNoCapture(client)) return false;
      return true;
    });
    if (clients.length === 0) {
      band.appendChild(text(doc, 'p', 'sources-empty', COPY.empty));
      band.appendChild(link(doc, 'sources-pair', COPY.pair, NETWORK));
      return band;
    }

    const withActivity = [];
    const withoutActivity = [];
    clients.forEach((client, index) => {
      const deviceRows = rowsFor([client]);
      const latest = latestActivityMs(client, deviceRows);
      if (
        latest !== null
        || deviceNeedsAttention(client)
        || deviceHasSecurityAdvisory(client)
        || client.declared_quiet === true
      ) {
        withActivity.push({
          client,
          attn: deviceNeedsAttention(client) ? 0 : 1,
          sec: deviceHasSecurityAdvisory(client) ? 0 : 1,
          ms: latest !== null ? latest : -Infinity,
          index,
        });
      } else {
        withoutActivity.push({ client, index });
      }
    });
    withActivity.sort((a, b) => (a.attn - b.attn) || (a.sec - b.sec) || (b.ms - a.ms) || (a.index - b.index));

    const deviceLabelsById = {};
    const labelFor = (client) => {
      const label = heading(client, allClients);
      if (client && client.cid) deviceLabelsById[client.cid] = label;
      return label;
    };

    if (withActivity.length > 0) {
      const grid = el(doc, 'div', 'sol-device-grid sources-cards sources-device-grid');
      grid.setAttribute('role', 'list');
      withActivity.forEach(({ client }) => {
        grid.appendChild(markDevice(paintDeviceCard(doc, client, opts, labelFor(client), allClients), client));
      });
      band.appendChild(grid);
      if (withoutActivity.length > 0) {
        const fold = el(doc, 'details', 'sol-devices-unused-fold ss-fold sources-devices-unused');
        if (opts && opts.unusedDevicesOpen) {
          fold.open = true;
          fold.setAttribute('open', '');
        }
        fold.addEventListener('toggle', () => {
          if (opts) opts.unusedDevicesOpen = Boolean(fold.open);
        });
        const summary = text(
          doc,
          'summary',
          null,
          t('journal.window.sources.devices.unused.summary', [
            ['quantity', cardinal(withoutActivity.length)],
            ['count', String(withoutActivity.length)],
          ]),
          { 'data-focus-key': 'sources-devices-unused' },
        );
        fold.appendChild(summary);
        // There is nothing to say of these but their names.
        const names = el(doc, 'ul', 'sources-device-names');
        withoutActivity.forEach(({ client }) => {
          const name = labelFor(client);
          const row = markDevice(el(doc, 'li'), client);
          row.setAttribute('data-device', name);
          row.appendChild(dc && typeof dc.deviceHref === 'function'
            ? link(doc, 'sources-device-name', name, dc.deviceHref(client.cid || client.cid_short))
            : text(doc, 'span', 'sources-device-name', name));
          names.appendChild(row);
        });
        fold.appendChild(names);
        band.appendChild(fold);
      }
    } else {
      const grid = el(doc, 'div', 'sol-device-grid sources-cards sources-device-grid');
      grid.setAttribute('role', 'list');
      clients.forEach((client) => {
        grid.appendChild(markDevice(paintDeviceCard(doc, client, opts, labelFor(client), allClients), client));
      });
      band.appendChild(grid);
    }
    if (opts) opts.deviceLabelsById = deviceLabelsById;
    return band;
  }

  function paintLoadingSyncRow(doc, id, name, actionLabel, actionHref) {
    const row = el(doc, 'li', 'sources-sync-row sources-sync-loading');
    row.setAttribute('data-sync', id);
    row.setAttribute('data-loading', 'true');
    const top = el(doc, 'div', 'ss-sync-top');
    const idBox = el(doc, 'div', 'ss-sync-id');
    idBox.appendChild(text(doc, 'strong', 'sources-sync-name', name));
    top.appendChild(idBox);
    row.appendChild(top);
    const meta = el(doc, 'div', 'ss-sync-meta');
    meta.appendChild(text(doc, 'span', 'sources-sync-status', COPY.rowLoading));
    row.appendChild(meta);
    if (actionLabel && actionHref) {
      const actions = el(doc, 'div', 'ss-sync-actions');
      actions.appendChild(link(doc, 'ss-action-link sources-sync-action-' + id, actionLabel, actionHref));
      row.appendChild(actions);
    }
    return row;
  }

  function paintEmailRow(doc, emailEntry, opts) {
    if (isPending(emailEntry)) {
      return paintLoadingSyncRow(doc, 'email', COPY.email, t('journal.window.sources.email.row.open'), EMAIL_HREF);
    }
    const f = frame || global.SolSelectiveSync;
    if (emailFailed(emailEntry)) {
      return f.renderSyncRow(doc, {
        id: 'email',
        name: COPY.email,
        state: 'unavailable',
        unavailable: true,
        statusText: COPY.syncUnavailable,
        actionLabel: t('journal.window.sources.email.row.open'),
        actionHref: EMAIL_HREF,
      });
    }

    const data = emailEntry.body;
    const phase = data.phase || 'not_connected';
    const state = data.state || 'ready_to_set_up';
    const account = data.account || '';
    const scan = data.scan || {};
    const sync = data.sync || {};
    const acc = data.accounting || {};
    const lo = acc.left_out || { total: 0 };

    if (phase === 'not_connected' && state === 'ready_to_set_up') {
      return f.renderSyncRow(doc, {
        id: 'email',
        name: COPY.email,
        state: 'ready_to_set_up',
        statusText: t('journal.window.sources.email.row.ready'),
        actionLabel: t('journal.window.sources.email.row.connect'),
        actionHref: EMAIL_HREF,
      });
    }

    if (state === 'needs_attention' || phase === 'needs_attention') {
      return f.renderSyncRow(doc, {
        id: 'email',
        name: COPY.email,
        subtitle: account,
        state: 'needs_attention',
        statusText: emailAttentionText(data),
        actionLabel: t('journal.window.sources.email.row.fix'),
        actionHref: EMAIL_HREF,
        actionTone: 'attn',
      });
    }

    if (phase === 'scanning' || phase === 'scan_paused') {
      const checked = Number(scan.checked || 0);
      const total = Number(scan.total || 0);
      let statusText;
      if (phase === 'scan_paused' && total > 0) {
        statusText = t('journal.window.sources.email.scan.paused.notice', [
          ['checked', f.formatCount(checked)],
          ['total', f.formatCount(total)],
        ]);
      } else if (total > 0) {
        statusText = t('journal.window.sources.email.row.scanning', [
          ['checked', f.formatCount(checked)],
          ['total', f.formatCount(total)],
        ]);
      } else {
        statusText = t('journal.window.sources.email.row.scanning.empty');
      }
      return f.renderSyncRow(doc, {
        id: 'email',
        name: COPY.email,
        subtitle: account,
        state: 'setting_up',
        statusText,
        actionLabel: t('journal.window.sources.email.row.open'),
        actionHref: EMAIL_HREF,
      });
    }

    if (phase === 'awaiting_choice') {
      const eligible = Number(scan.eligible_sent || 0);
      return f.renderSyncRow(doc, {
        id: 'email',
        name: COPY.email,
        subtitle: account,
        state: 'setting_up',
        statusText: t('journal.window.sources.email.row.scan.done', [
          ['quantity', eligible],
          ['count', f.formatCount(eligible)],
        ]),
        actionLabel: t('journal.window.sources.email.row.choose'),
        actionHref: EMAIL_HREF,
        actionTone: 'accent',
      });
    }

    if (phase === 'fetching') {
      const done = Number(sync.done || 0);
      const total = Number(sync.total || 0);
      return f.renderSyncRow(doc, {
        id: 'email',
        name: COPY.email,
        subtitle: account,
        state: 'on',
        statusText: t('journal.window.sources.email.row.bringing.in', [
          ['done', f.formatCount(done)],
          ['total', f.formatCount(total)],
        ]),
        statusLink: {
          label: t('journal.window.sources.email.row.follow.status'),
          href: HEALTH_HREF,
        },
        actionLabel: t('journal.window.sources.email.row.open'),
        actionHref: EMAIL_HREF,
      });
    }

    if (phase === 'disconnected' || state === 'off') {
      const inJournal = Number(acc.in_journal || 0);
      const statusText = inJournal > 0
        ? t('journal.window.sources.email.row.disconnected', [
          ['quantity', inJournal],
          ['count', f.formatCount(inJournal)],
        ])
        : t('journal.window.sources.email.row.disconnected.none');
      return f.renderSyncRow(doc, {
        id: 'email',
        name: COPY.email,
        subtitle: account,
        state: 'off',
        statusText,
        actionLabel: t('journal.window.sources.email.row.reconnect'),
        actionHref: EMAIL_HREF,
      });
    }

    const parts = [
      t('journal.window.sources.email.row.in.journal', [['count', f.formatCount(acc.in_journal || 0)]]),
    ];
    const addedMs = parseTime(sync.last_added_at);
    if (addedMs !== null) {
      parts.push(t('journal.window.sources.syncs.last.added', [['when', relative(addedMs, opts.now, opts.timeZone)]]));
    }
    if (data.syncing === true) {
      parts.push(COPY.syncSyncing);
    } else {
      const checkedMs = parseTime(sync.last_checked_at);
      if (checkedMs !== null) {
        parts.push(t('journal.window.sources.syncs.last.checked', [['when', relative(checkedMs, opts.now, opts.timeZone)]]));
      }
    }

    const leftOut = lo.total > 0
      ? {
        total: lo.total,
        foldId: 'left-out-email',
        focusKey: 'sources-left-out-email',
        open: Boolean(opts && opts.openFolds && opts.openFolds.has('email')),
        onToggle: (isOpen) => {
          if (!opts) return;
          if (!opts.openFolds) opts.openFolds = new Set();
          if (isOpen) opts.openFolds.add('email');
          else opts.openFolds.delete('email');
        },
        summary: t('journal.window.sources.email.row.left.out.summary', [['count', f.formatCount(lo.total)]]),
        items: [
          { label: t('journal.window.sources.email.reason.calendar'), count: lo.calendar_responses || 0 },
          { label: t('journal.window.sources.email.reason.auto'), count: lo.automatic_replies || 0 },
          { label: t('journal.window.sources.email.reason.drafts'), count: lo.drafts || 0 },
          { label: t('journal.window.sources.email.reason.bounces'), count: lo.delivery_reports || 0 },
        ],
        note: t('journal.window.sources.email.row.left.out.note'),
      }
      : null;

    return f.renderSyncRow(doc, {
      id: 'email',
      name: COPY.email,
      subtitle: account,
      state: 'on',
      statusText: parts.join(' \u00b7 '),
      leftOut,
      actionLabel: t('journal.window.sources.email.row.manage'),
      actionHref: EMAIL_HREF,
    });
  }

  const PHOTOS_REASON_SPECS = [
    ['near_duplicates', 'journal.window.sources.photos.reason.near.duplicates'],
    ['videos', 'journal.window.sources.photos.reason.videos'],
    ['saved_and_shared', 'journal.window.sources.photos.reason.saved.shared'],
    ['busy_moments', 'journal.window.sources.photos.reason.busy.moments'],
    ['screenshots', 'journal.window.sources.photos.reason.screenshots'],
    ['noise', 'journal.window.sources.photos.reason.noise'],
  ];

  function latestPhotosDeviceTime(devices, field) {
    if (!Array.isArray(devices)) return null;
    let best = null;
    devices.forEach((d) => {
      const ms = parseTime(d && d[field]);
      if (ms !== null && (best === null || ms > best)) best = ms;
    });
    return best;
  }

  function readyPhotosDeviceKind(photosData) {
    const f = frame || global.SolSelectiveSync;
    if (f && typeof f.singleCapableDeviceKind === 'function') {
      return f.singleCapableDeviceKind(photosData);
    }
    return null;
  }

  function paintPhotosRow(doc, photosEntry, opts) {
    if (isPending(photosEntry)) {
      return paintLoadingSyncRow(doc, 'photos', COPY.photos, t('journal.window.sources.photos.row.open'), PHOTOS_HREF);
    }
    const f = frame || global.SolSelectiveSync;
    if (photosDisabled(photosEntry)) {
      return f.renderSyncRow(doc, {
        id: 'photos',
        name: COPY.photos,
        state: 'off',
        statusText: t('journal.window.sources.photos.unavailable.lede'),
        actionLabel: t('journal.window.sources.photos.row.open'),
        actionHref: PHOTOS_HREF,
      });
    }
    if (photosFailed(photosEntry)) {
      return f.renderSyncRow(doc, {
        id: 'photos',
        name: COPY.photos,
        state: 'unavailable',
        unavailable: true,
        statusText: COPY.syncUnavailable,
        actionLabel: t('journal.window.sources.photos.row.open'),
        actionHref: PHOTOS_HREF,
      });
    }

    const data = photosEntry.body;
    const topState = data.state || 'ready_to_set_up';
    const substate = data.substate || '';
    const dev = photosDeviceSummary(data.devices);
    const scan = data.scan || {};
    const prog = data.progress || {};
    const ranges = data.ranges || {};
    const lo = data.left_out || { total: 0, reasons: {} };

    if (topState === 'ready_to_set_up') {
      const kind = readyPhotosDeviceKind(data);
      const statusText = kind
        ? t('journal.window.sources.photos.row.ready.device', [['device_kind', t('journal.window.sources.devices.kind.label', [['kind', kind]])]])
        : t('journal.window.sources.photos.row.ready');
      return f.renderSyncRow(doc, {
        id: 'photos',
        name: COPY.photos,
        state: 'ready_to_set_up',
        statusText: statusText,
        actionLabel: t('journal.window.sources.photos.row.open'),
        actionHref: PHOTOS_HREF,
      });
    }

    if (topState === 'needs_attention') {
      return f.renderSyncRow(doc, {
        id: 'photos',
        name: COPY.photos,
        subtitle: dev,
        state: 'needs_attention',
        statusText: photosAttentionText(data),
        actionLabel: t('journal.window.sources.photos.row.open'),
        actionHref: PHOTOS_HREF,
        actionTone: 'attn',
      });
    }

    if (topState === 'setting_up' && (substate === 'scanning' || substate === 'scan_paused')) {
      const checked = Number(scan.items_checked || 0);
      const total = Number(scan.items_total || 0);
      const hasActiveChoice = Boolean(data.choice && data.choice.range)
        || Number(scan.photos_brought_in_so_far || 0) > 0
        || Number((data.progress && data.progress.in_journal) || 0) > 0;
      let statusText;
      if (substate === 'scan_paused' || scan.paused === true) {
        if (total > 0) {
          statusText = dev
            ? t('journal.window.sources.photos.row.scan.paused', [
              ['checked', f.formatCount(checked)],
              ['total', f.formatCount(total)],
              ['device', dev],
            ])
            : t('journal.window.sources.photos.row.scan.paused.nodevice', [
              ['checked', f.formatCount(checked)],
              ['total', f.formatCount(total)],
            ]);
        } else {
          statusText = dev
            ? t('journal.window.sources.photos.scan.paused.empty', [['device', dev]])
            : t('journal.window.sources.photos.scan.paused.empty.nodevice');
        }
      } else if (total > 0) {
        statusText = t(
          hasActiveChoice
            ? 'journal.window.sources.photos.row.scanning.rescan'
            : 'journal.window.sources.photos.row.scanning',
          [
            ['checked', f.formatCount(checked)],
            ['total', f.formatCount(total)],
          ],
        );
      } else {
        statusText = t(
          hasActiveChoice
            ? 'journal.window.sources.photos.row.scanning.rescan.empty'
            : 'journal.window.sources.photos.row.scanning.empty',
        );
      }
      return f.renderSyncRow(doc, {
        id: 'photos',
        name: COPY.photos,
        subtitle: dev,
        state: 'setting_up',
        statusText: statusText,
        actionLabel: t('journal.window.sources.photos.row.open'),
        actionHref: PHOTOS_HREF,
      });
    }

    if (topState === 'setting_up' && substate === 'choose') {
      const hasExisting = Number(prog.in_journal || 0) > 0
        || Number(prog.moved_to_trash_by_owner || 0) > 0;
      const yearEst = ranges['1y'] || {};
      const readyInYear = hasExisting && yearEst.delta_photos !== undefined
        ? Number(yearEst.delta_photos || 0)
        : Number(yearEst.photos || 0);
      const statusText = readyInYear > 0
        ? t('journal.window.sources.photos.row.scan.done', [
          ['quantity', readyInYear],
          ['count', f.formatCount(readyInYear)],
        ])
        : t('journal.window.sources.photos.row.scan.done.generic');
      return f.renderSyncRow(doc, {
        id: 'photos',
        name: COPY.photos,
        subtitle: dev,
        state: 'setting_up',
        statusText: statusText,
        actionLabel: t('journal.window.sources.photos.row.choose'),
        actionHref: PHOTOS_HREF,
        actionTone: 'accent',
      });
    }

    if (topState === 'paused') {
      const done = Number(prog.arrived || 0);
      const total = Number(prog.chosen_total || 0);
      const waiting = Number(prog.waiting_on_phone || 0);
      const statusText = waiting > 0 && total > 0
        ? t('journal.window.sources.photos.row.paused.backfill', [
          ['quantity', total],
          ['done', f.formatCount(done)],
          ['total', f.formatCount(total)],
        ])
        : t('journal.window.sources.photos.row.paused.steady');
      return f.renderSyncRow(doc, {
        id: 'photos',
        name: COPY.photos,
        subtitle: dev,
        state: 'paused',
        statusText: statusText,
        actionLabel: t('journal.window.sources.photos.row.open'),
        actionHref: PHOTOS_HREF,
      });
    }

    if (topState === 'off') {
      const inJournal = Number(prog.in_journal || 0);
      const statusText = inJournal > 0
        ? t('journal.window.sources.photos.row.off.stay', [
          ['quantity', inJournal],
          ['count', f.formatCount(inJournal)],
        ])
        : t('journal.window.sources.photos.row.off.none');
      return f.renderSyncRow(doc, {
        id: 'photos',
        name: COPY.photos,
        subtitle: dev,
        state: 'off',
        statusText: statusText,
        actionLabel: t('journal.window.sources.photos.row.open'),
        actionHref: PHOTOS_HREF,
      });
    }

    if (substate === 'bringing_in') {
      const done = Number(prog.arrived || 0);
      const total = Number(prog.chosen_total || 0);
      return f.renderSyncRow(doc, {
        id: 'photos',
        name: COPY.photos,
        subtitle: dev,
        state: 'on',
        statusText: t('journal.window.sources.photos.row.bringing.in', [
          ['quantity', total],
          ['done', f.formatCount(done)],
          ['total', f.formatCount(total)],
        ]),
        statusLink: {
          label: t('journal.window.sources.photos.row.follow.status'),
          href: HEALTH_HREF,
        },
        actionLabel: t('journal.window.sources.photos.row.open'),
        actionHref: PHOTOS_HREF,
      });
    }

    const inJournal = Number(prog.in_journal || 0);
    const parts = [
      t('journal.window.sources.photos.row.in.journal', [
        ['quantity', inJournal],
        ['count', f.formatCount(inJournal)],
      ]),
    ];
    const addedMs = latestPhotosDeviceTime(data.devices, 'last_upload_at');
    if (addedMs !== null) {
      parts.push(t('journal.window.sources.syncs.last.added', [['when', relative(addedMs, opts.now, opts.timeZone)]]));
    }
    const scanMs = latestPhotosDeviceTime(data.devices, 'last_scan_at');
    if (scanMs !== null) {
      parts.push(t('journal.window.sources.photos.row.last.scan', [['when', relative(scanMs, opts.now, opts.timeZone)]]));
    }

    const leftOutItems = [];
    const reasons = lo.reasons || {};
    PHOTOS_REASON_SPECS.forEach((spec) => {
      const count = Number(reasons[spec[0]] || 0);
      if (count > 0) leftOutItems.push({ label: t(spec[1]), count: count });
    });
    const leftOut = Number(lo.total || 0) > 0
      ? {
        total: Number(lo.total || 0),
        foldId: 'left-out-photos',
        focusKey: 'sources-left-out-photos',
        open: Boolean(opts && opts.openFolds && opts.openFolds.has('photos')),
        onToggle: (isOpen) => {
          if (!opts) return;
          if (!opts.openFolds) opts.openFolds = new Set();
          if (isOpen) opts.openFolds.add('photos');
          else opts.openFolds.delete('photos');
        },
        summary: t('journal.window.sources.photos.row.left.out.summary', [['count', f.formatCount(lo.total)]]),
        items: leftOutItems,
        note: t('journal.window.sources.photos.row.left.out.note'),
      }
      : null;

    return f.renderSyncRow(doc, {
      id: 'photos',
      name: COPY.photos,
      subtitle: dev,
      state: 'on',
      statusText: parts.join(' \u00b7 '),
      leftOut: leftOut,
      actionLabel: t('journal.window.sources.photos.row.manage'),
      actionHref: PHOTOS_HREF,
    });
  }

  function paintGranolaRow(doc, granolaEntry, opts) {
    if (isPending(granolaEntry)) {
      return paintLoadingSyncRow(doc, 'granola', COPY.granola, t('journal.window.sources.syncs.action.open', [['source', COPY.granola]]), GRANOLA_HREF);
    }
    const f = frame || global.SolSelectiveSync;
    if (syncFailed(granolaEntry)) {
      return f.renderSyncRow(doc, {
        id: 'granola',
        name: COPY.granola,
        state: 'unavailable',
        unavailable: true,
        statusText: COPY.syncUnavailable,
        actionLabel: t('journal.window.sources.syncs.action.open', [['source', COPY.granola]]),
        actionHref: GRANOLA_HREF,
      });
    }
    const data = granolaEntry.body;
    const meetings = Number(data.meetings || 0);
    if (!data.connected) {
      if (meetings > 0) {
        return f.renderSyncRow(doc, {
          id: 'granola',
          name: COPY.granola,
          state: 'off',
          statusText: t('journal.window.sources.granola.row.off', [
            ['quantity', cardinal(meetings)],
            ['count', f.formatCount(meetings)],
          ]),
          actionLabel: t('journal.window.sources.syncs.action.reconnect'),
          actionHref: GRANOLA_HREF,
        });
      }
      return f.renderSyncRow(doc, {
        id: 'granola',
        name: COPY.granola,
        state: 'ready_to_set_up',
        statusText: t('journal.window.sources.granola.row.ready'),
        actionLabel: t('journal.window.sources.syncs.action.connect'),
        actionHref: GRANOLA_HREF,
      });
    }

    const attn = syncAttention('granola', data);
    if (attn) {
      return f.renderSyncRow(doc, {
        id: 'granola',
        name: COPY.granola,
        state: 'needs_attention',
        statusText: attn,
        actionLabel: data.attention_code === 'key'
          ? t('journal.window.sources.syncs.action.new.key')
          : t('journal.window.sources.syncs.action.fix'),
        actionHref: GRANOLA_HREF,
        actionTone: 'attn',
      });
    }

    const parts = [];
    const addedMs = parseTime(data.last_added);
    parts.push(addedMs !== null
      ? t('journal.window.sources.syncs.last.added', [['when', relative(addedMs, opts.now, opts.timeZone)]])
      : COPY.nothing);
    if (data.syncing === true) {
      parts.push(COPY.syncSyncing);
    } else {
      const checkedMs = parseTime(data.last_sync);
      if (checkedMs !== null) {
        parts.push(t('journal.window.sources.syncs.last.checked', [['when', relative(checkedMs, opts.now, opts.timeZone)]]));
      }
    }

    const rowState = !data.last_sync ? 'setting_up' : 'on';
    return f.renderSyncRow(doc, {
      id: 'granola',
      name: COPY.granola,
      state: rowState,
      statusText: parts.join(' \u00b7 '),
      actionLabel: t('journal.window.sources.syncs.action.manage'),
      actionHref: GRANOLA_HREF,
    });
  }

  function paintPlaudRow(doc, plaudEntry, opts, catalogPlaudStatus) {
    if (isPending(plaudEntry)) {
      return paintLoadingSyncRow(doc, 'plaud', COPY.plaud, t('journal.window.sources.syncs.action.open', [['source', COPY.plaud]]), PLAUD_HREF);
    }
    const f = frame || global.SolSelectiveSync;
    if (syncFailed(plaudEntry)) {
      return f.renderSyncRow(doc, {
        id: 'plaud',
        name: COPY.plaud,
        state: 'unavailable',
        unavailable: true,
        statusText: COPY.syncUnavailable,
        actionLabel: t('journal.window.sources.syncs.action.open', [['source', COPY.plaud]]),
        actionHref: PLAUD_HREF,
      });
    }
    const data = plaudEntry.body;
    const subtitle = data.connected && data.account_label ? data.account_label : '';
    const recordings = Number(data.recordings || 0);

    // Check attention BEFORE `!connected` so unreadable credentials (`connected: false, attention_code: 'storage'`)
    // stay aligned with `/api/shell/badges`, `"waiting on you"`, and `/app/sources/plaud`.
    const attn = syncAttention('plaud', data);
    if (attn) {
      return f.renderSyncRow(doc, {
        id: 'plaud',
        name: COPY.plaud,
        subtitle,
        state: 'needs_attention',
        statusText: attn,
        actionLabel: data.attention_code === 'auth' || data.attention_code === 'credentials_unreadable'
          ? t('journal.window.sources.syncs.action.sign.in.again')
          : t('journal.window.sources.syncs.action.fix'),
        actionHref: PLAUD_HREF,
        actionTone: 'attn',
      });
    }

    if ((data.pending_setup && data.pending_setup.attempt_id) || catalogPlaudStatus === 'setting_up') {
      return f.renderSyncRow(doc, {
        id: 'plaud',
        name: COPY.plaud,
        subtitle,
        state: 'setting_up',
        statusText: t('journal.window.settings.plaud.signin.waiting'),
        actionLabel: t('journal.window.sources.syncs.action.open', [['source', COPY.plaud]]),
        actionHref: PLAUD_HREF,
      });
    }

    if (!data.connected) {
      if (recordings > 0) {
        return f.renderSyncRow(doc, {
          id: 'plaud',
          name: COPY.plaud,
          state: 'off',
          statusText: t('journal.window.sources.plaud.row.off', [
            ['quantity', cardinal(recordings)],
            ['count', f.formatCount(recordings)],
          ]),
          actionLabel: t('journal.window.sources.syncs.action.reconnect'),
          actionHref: PLAUD_HREF,
        });
      }
      return f.renderSyncRow(doc, {
        id: 'plaud',
        name: COPY.plaud,
        state: 'ready_to_set_up',
        statusText: t('journal.window.sources.plaud.row.ready'),
        actionLabel: t('journal.window.sources.syncs.action.connect'),
        actionHref: PLAUD_HREF,
      });
    }

    const parts = [];
    const addedMs = parseTime(data.last_added);
    parts.push(addedMs !== null
      ? t('journal.window.sources.syncs.last.added', [['when', relative(addedMs, opts.now, opts.timeZone)]])
      : COPY.nothing);
    if (data.syncing === true) {
      parts.push(COPY.syncSyncing);
    } else if (data.enabled === false) {
      parts.push(COPY.syncPaused);
    } else {
      const checkedMs = parseTime(data.last_sync);
      if (checkedMs !== null) {
        parts.push(t('journal.window.sources.syncs.last.checked', [['when', relative(checkedMs, opts.now, opts.timeZone)]]));
      }
    }

    const rowState = data.enabled === false ? 'paused' : 'on';
    return f.renderSyncRow(doc, {
      id: 'plaud',
      name: COPY.plaud,
      subtitle,
      state: rowState,
      statusText: parts.join(' \u00b7 '),
      actionLabel: t('journal.window.sources.syncs.action.manage'),
      actionHref: PLAUD_HREF,
    });
  }

  function paintGarminRow(doc, garminEntry, opts) {
    if (isPending(garminEntry) || garminHidden(garminEntry)) return null;
    const f = frame || global.SolSelectiveSync;
    if (syncFailed(garminEntry)) {
      return f.renderSyncRow(doc, {
        id: 'garmin',
        name: COPY.garmin,
        state: 'unavailable',
        unavailable: true,
        statusText: COPY.syncUnavailable,
        actionLabel: t('journal.window.sources.syncs.action.open', [['source', COPY.garmin]]),
        actionHref: GARMIN_HREF,
      });
    }
    const data = garminEntry.body;
    const days = Number(data.days_covered || 0);
    const hasKept = days > 0 || Number(data.workouts || 0) > 0 || (Array.isArray(data.runs) && data.runs.length > 0);
    if (!data.connected) {
      if (hasKept) {
        return f.renderSyncRow(doc, {
          id: 'garmin',
          name: COPY.garmin,
          state: 'off',
          statusText: days > 0
            ? t('journal.window.sources.garmin.row.off', [['quantity', cardinal(days)], ['count', f.formatCount(days)]])
            : t('journal.window.sources.garmin.row.off.none'),
          actionLabel: t('journal.window.sources.syncs.action.reconnect'),
          actionHref: GARMIN_HREF,
        });
      }
      return f.renderSyncRow(doc, {
        id: 'garmin',
        name: COPY.garmin,
        state: 'ready_to_set_up',
        statusText: t('journal.window.sources.garmin.row.ready'),
        actionLabel: t('journal.window.sources.syncs.action.connect'),
        actionHref: GARMIN_HREF,
      });
    }

    const attn = syncAttention('garmin', data);
    if (attn) {
      const needsKey = data.attention_code === 'key'
        || data.attention_code === 'key_expiring'
        || data.key_expiring_soon === true;
      return f.renderSyncRow(doc, {
        id: 'garmin',
        name: COPY.garmin,
        state: 'needs_attention',
        statusText: attn,
        actionLabel: needsKey
          ? t('journal.window.sources.syncs.action.new.key')
          : t('journal.window.sources.syncs.action.fix'),
        actionHref: GARMIN_HREF,
        actionTone: 'attn',
      });
    }

    const parts = [];
    const addedMs = parseTime(data.last_added);
    parts.push(addedMs !== null
      ? t('journal.window.sources.syncs.last.added', [['when', relative(addedMs, opts.now, opts.timeZone)]])
      : COPY.nothing);
    if (data.syncing === true) {
      parts.push(COPY.syncSyncing);
    } else {
      const checkedMs = parseTime(data.last_sync);
      if (checkedMs !== null) {
        parts.push(t('journal.window.sources.syncs.last.checked', [['when', relative(checkedMs, opts.now, opts.timeZone)]]));
      }
    }

    const rowState = !data.last_sync ? 'setting_up' : 'on';
    return f.renderSyncRow(doc, {
      id: 'garmin',
      name: COPY.garmin,
      state: rowState,
      statusText: parts.join(' \u00b7 '),
      actionLabel: t('journal.window.sources.syncs.action.manage'),
      actionHref: GARMIN_HREF,
    });
  }

  function paintBlueskyRow(doc, blueskyEntry, opts) {
    if (isPending(blueskyEntry)) {
      return paintLoadingSyncRow(doc, 'bluesky', COPY.bluesky, t('journal.window.sources.bluesky.row.action.open'), BLUESKY_HREF);
    }
    const f = frame || global.SolSelectiveSync;
    if (blueskyFailed(blueskyEntry)) {
      return f.renderSyncRow(doc, {
        id: 'bluesky',
        name: COPY.bluesky,
        state: 'unavailable',
        unavailable: true,
        statusText: COPY.syncUnavailable,
        actionLabel: t('journal.window.sources.bluesky.row.action.open'),
        actionHref: BLUESKY_HREF,
      });
    }
    const accounts = blueskyEntry.body.accounts;
    const pending = blueskyEntry.body.pending_setup && typeof blueskyEntry.body.pending_setup === 'object'
      ? blueskyEntry.body.pending_setup
      : null;
    const connected = accounts.filter((a) => a && a.connected);
    const subtitle = '';
    const attnAccts = connected.filter((a) => a.state === 'needs_attention' || a.phase === 'needs_attention');
    if (attnAccts.length > 0) {
      const statusText = connected.length === 1
        ? t('journal.window.sources.bluesky.row.attention.one', [['account', blueskyAccountLabel(attnAccts[0])]])
        : t('journal.window.sources.bluesky.row.attention.many', [
          ['attention', f.formatCount(attnAccts.length)],
          ['total', f.formatCount(connected.length)],
        ]);
      return f.renderSyncRow(doc, {
        id: 'bluesky',
        name: COPY.bluesky,
        subtitle,
        state: 'needs_attention',
        statusText,
        actionLabel: t('journal.window.sources.bluesky.row.action.open'),
        actionHref: BLUESKY_HREF,
        actionTone: 'attn',
      });
    }
    if (pending && pending.state === 'signed_in') {
      return f.renderSyncRow(doc, {
        id: 'bluesky',
        name: COPY.bluesky,
        state: 'setting_up',
        statusText: t('journal.window.sources.bluesky.row.setting.up', [
          ['account', blueskyAccountLabel(pending)],
        ]),
        actionLabel: t('journal.window.sources.bluesky.row.action.choose'),
        actionHref: BLUESKY_HREF,
        actionTone: 'accent',
      });
    }
    if (pending && pending.state === 'pending') {
      return f.renderSyncRow(doc, {
        id: 'bluesky',
        name: COPY.bluesky,
        state: 'setting_up',
        statusText: t('journal.window.sources.bluesky.waiting.body', [
          ['handle', pending.handle || ''],
        ]),
        actionLabel: t('journal.window.sources.bluesky.row.action.open'),
        actionHref: BLUESKY_HREF,
        actionTone: 'accent',
      });
    }
    if (accounts.length === 0) {
      return f.renderSyncRow(doc, {
        id: 'bluesky',
        name: COPY.bluesky,
        state: 'ready_to_set_up',
        statusText: t('journal.window.sources.bluesky.row.ready'),
        actionLabel: t('journal.window.sources.bluesky.row.action.connect'),
        actionHref: BLUESKY_HREF,
      });
    }
    if (connected.length === 0) {
      return f.renderSyncRow(doc, {
        id: 'bluesky',
        name: COPY.bluesky,
        state: 'off',
        statusText: t('journal.window.sources.bluesky.row.off'),
        actionLabel: t('journal.window.sources.bluesky.action.reconnect'),
        actionHref: BLUESKY_HREF,
      });
    }
    const syncingAcct = connected.find((a) => a.phase === 'syncing' || (a.progress && a.progress.active));
    if (syncingAcct) {
      const prog = syncingAcct.progress || {};
      const done = Number(prog.fetched || blueskyItemTotal(syncingAcct.counts));
      const total = typeof prog.target === 'number' && prog.target > 0 ? prog.target : null;
      const acctLabel = blueskyAccountLabel(syncingAcct);
      const statusText = total !== null
        ? t('journal.window.sources.bluesky.row.syncing.of.count', [
          ['account', acctLabel],
          ['quantity', global.JournalI18n.cardinalQuantity(total)],
          ['done', f.formatCount(done)],
          ['total', f.formatCount(total)],
        ])
        : t('journal.window.sources.bluesky.row.syncing.count', [
          ['account', acctLabel],
          ['quantity', global.JournalI18n.cardinalQuantity(done)],
          ['count', f.formatCount(done)],
        ]);
      return f.renderSyncRow(doc, {
        id: 'bluesky',
        name: COPY.bluesky,
        subtitle,
        state: 'on',
        statusText,
        statusLink: { label: t('journal.window.sources.bluesky.row.syncing.link'), href: HEALTH_HREF },
        actionLabel: t('journal.window.sources.bluesky.row.action.manage'),
        actionHref: BLUESKY_HREF,
      });
    }
    if (connected.every((a) => a.paused || a.phase === 'paused')) {
      return f.renderSyncRow(doc, {
        id: 'bluesky',
        name: COPY.bluesky,
        subtitle,
        state: 'paused',
        statusText: t('journal.window.sources.bluesky.row.paused', [['account', blueskyAccountLabel(connected[0])]]),
        actionLabel: t('journal.window.sources.bluesky.row.action.manage'),
        actionHref: BLUESKY_HREF,
      });
    }
    const retryingAcct = connected.find((a) => a.phase === 'retrying');
    if (retryingAcct) {
      return f.renderSyncRow(doc, {
        id: 'bluesky',
        name: COPY.bluesky,
        subtitle,
        state: 'on',
        statusText: t('journal.window.sources.bluesky.row.retrying', [['account', blueskyAccountLabel(retryingAcct)]]),
        actionLabel: t('journal.window.sources.bluesky.row.action.manage'),
        actionHref: BLUESKY_HREF,
      });
    }
    const total = connected.reduce((sum, a) => sum + blueskyItemTotal(a.counts), 0);
    let newestMs = null;
    connected.forEach((a) => {
      const ms = parseTime(a.last_success);
      if (ms !== null && (newestMs === null || ms > newestMs)) newestMs = ms;
    });
    const when = newestMs !== null
      ? relative(newestMs, opts.now, opts.timeZone)
      : t('journal.window.sources.bluesky.fact.last.check.none');
    let statusText;
    if (connected.length > 1) {
      statusText = t('journal.window.sources.bluesky.row.steady.accounts', [
        ['accounts', f.formatCount(connected.length)],
        ['quantity', global.JournalI18n.cardinalQuantity(total)],
        ['count', f.formatCount(total)],
        ['when', when],
      ]);
    } else if (connected[0].phase === 'empty' && total === 0) {
      statusText = t('journal.window.sources.bluesky.row.empty', [
        ['account', blueskyAccountLabel(connected[0])],
        ['when', when],
      ]);
    } else {
      statusText = t('journal.window.sources.bluesky.row.steady.account', [
        ['account', blueskyAccountLabel(connected[0])],
        ['quantity', global.JournalI18n.cardinalQuantity(total)],
        ['count', f.formatCount(total)],
        ['when', when],
      ]);
    }
    return f.renderSyncRow(doc, {
      id: 'bluesky',
      name: COPY.bluesky,
      subtitle,
      state: 'on',
      statusText,
      actionLabel: t('journal.window.sources.bluesky.row.action.manage'),
      actionHref: BLUESKY_HREF,
    });
  }

  function paintSyncs(doc, plaudEntry, granolaEntry, garminEntry, blueskyEntry, emailEntry, photosEntry, opts, catalog, shownSyncSlugs) {
    const catalogSyncSlugs = new Set(
      catalog && !isPending(catalog) && catalog.status === 200 && catalog.body && Array.isArray(catalog.body.syncs)
        ? catalog.body.syncs
          .filter((sync) => sync && sync.slug && (sync.status === 'available' || sync.status === 'disconnected'))
          .map((sync) => String(sync.slug).toLowerCase())
        : [],
    );
    const catalogPlaud = catalog?.body?.syncs?.find((source) => source && source.slug === 'plaud');
    const candidates = [
      paintPhotosRow(doc, photosEntry, opts),
      paintEmailRow(doc, emailEntry, opts),
      paintGranolaRow(doc, granolaEntry, opts),
      paintPlaudRow(doc, plaudEntry, opts, catalogPlaud ? catalogPlaud.status : null),
    ];
    for (const source of catalog?.body?.syncs || []) {
      if (['home-assistant', 'lunchmoney'].includes(source?.slug)) {
        candidates.push((frame || global.SolSelectiveSync).renderSyncRow(doc, {
          id: source.slug, name: source.name, statusText: source.status_label,
          state: ({ connected: 'on', setting_up: 'setting_up', paused: 'paused', attention: 'needs_attention', disconnected: 'off' })[source.status] || 'ready_to_set_up',
          actionLabel: t('journal.window.sources.syncs.action.open', [['source', source.name]]),
          actionHref: source.href, actionTone: source.status === 'attention' ? 'attn' : '',
        }));
      }
    }
    const oura = catalog?.body?.syncs?.find((source) => source.slug === 'oura');
    if (oura) {
      const ouraCode = typeof oura.attention_code === 'string' ? oura.attention_code.trim() : '';
      const ouraState = ({
        connected: 'on',
        setting_up: 'setting_up',
        paused: 'paused',
        attention: 'needs_attention',
        disconnected: 'off',
      })[oura.status] || 'ready_to_set_up';
      const ouraStatusText = oura.status === 'attention'
        ? (ouraCode === 'auth'
          ? t('journal.window.sources.oura.attention.auth')
          : ouraCode === 'membership'
            ? t('journal.window.sources.oura.attention.membership')
            : oura.status_label)
        : oura.status_label;
      const ouraActionLabel = oura.status === 'attention' && ouraCode === 'auth'
        ? t('journal.window.sources.syncs.action.sign.in.again')
        : t('journal.window.sources.syncs.action.open', [['source', oura.name]]);
      candidates.push((frame || global.SolSelectiveSync).renderSyncRow(doc, {
        id: 'oura',
        name: oura.name,
        statusText: ouraStatusText,
        state: ouraState,
        actionLabel: ouraActionLabel,
        actionHref: '/app/sources/oura',
        actionTone: oura.status === 'attention' ? 'attn' : '',
      }));
    }
    const garminRow = paintGarminRow(doc, garminEntry, opts);
    if (garminRow) candidates.push(garminRow);
    candidates.push(paintBlueskyRow(doc, blueskyEntry, opts));

    const kept = [];
    candidates.forEach((row) => {
      if (!row) return;
      const pill = typeof row.querySelector === 'function' ? row.querySelector('.ss-pill') : null;
      const rowState = pill ? pill.getAttribute('data-state') : '';
      const slug = String(row.getAttribute('data-sync') || '').toLowerCase();
      if (rowState === 'ready_to_set_up' && catalogSyncSlugs.has(slug)) {
        return;
      }
      kept.push(row);
      if (slug) row.setAttribute('data-place', 'on:' + slug);
      if (shownSyncSlugs && slug) shownSyncSlugs.add(slug);
    });

    if (catalogSyncSlugs.size > 0 && kept.length === 0) {
      return null;
    }

    const section = el(doc, 'section', 'sources-syncs');
    section.setAttribute('aria-labelledby', 'sources-syncs-title');

    const head = el(doc, 'div', 'sources-band-head');
    const title = text(doc, 'h2', 'sources-syncs-title', COPY.syncsHeading);
    title.setAttribute('id', 'sources-syncs-title');
    head.appendChild(title);
    head.appendChild(text(doc, 'p', 'sources-section-lede', COPY.syncsLede));
    section.appendChild(head);

    const list = el(doc, 'ul', 'sources-sync-list');
    kept.forEach((row) => list.appendChild(row));
    section.appendChild(list);
    return section;
  }

  const FOLDER_KIND_KEYS = {
    notes: 'journal.window.sources.folders.kind.notes',
    documents: 'journal.window.sources.folders.kind.documents',
    transcripts: 'journal.window.sources.folders.kind.transcripts',
    screenshots: 'journal.window.sources.folders.kind.screenshots',
    photos: 'journal.window.sources.folders.kind.photos',
    other: 'journal.window.sources.folders.kind.other',
  };

  const FOLDER_STATES = {
    on: true,
    paused: true,
    setting_up: true,
    needs_attention: true,
    off: true,
    ready_to_set_up: true,
    unavailable: true,
  };

  function folderPhotoHref(folderId, deviceCid) {
    const base = '/app/sources/folders/' + encodeURIComponent(String(folderId || ''));
    const cid = String(deviceCid || '').trim();
    return cid ? base + '?device_cid=' + encodeURIComponent(cid) : base;
  }

  function folderPhotoDeviceName(folder, ps) {
    const label = String((folder && folder.device_label) || '').trim();
    if (label && label !== 'this device') return label;
    const devs = ps && Array.isArray(ps.device_attention) ? ps.device_attention : [];
    const cid = String((folder && folder.device_id) || (ps && ps.collection && ps.collection.device_cid) || '').trim();
    for (let i = 0; i < devs.length; i += 1) {
      const name = devs[i] && typeof devs[i].name === 'string' ? devs[i].name.trim() : '';
      if (name && name !== cid) return name;
    }
    return '';
  }

  function folderPhotoRowAttentionText(ps, deviceName) {
    const code = String((ps && ps.attention && ps.attention.code) || (ps && ps.substate) || '').trim();
    let baseKey = 'journal.window.sources.folders.photos.row.attn.generic';
    if (code === 'grant_lost') baseKey = 'journal.window.sources.folders.photos.row.attn.grant.lost';
    else if (code === 'volume_offline') baseKey = 'journal.window.sources.folders.photos.row.attn.volume.offline';
    else if (code === 'access_limited') baseKey = 'journal.window.sources.folders.photos.row.attn.access.limited';
    else if (code === 'folder_missing') baseKey = 'journal.window.sources.folders.photos.row.attn.folder.missing';
    return deviceName
      ? t(baseKey, [['device', deviceName]])
      : t(baseKey + '.nodevice');
  }

  function folderPhotoRowSummary(ps, deviceName, f) {
    const fmt = (n) => (f && typeof f.formatCount === 'function' ? f.formatCount(n) : String(n));
    const st = String((ps && ps.state) || 'ready_to_set_up');
    const sub = String((ps && ps.substate) || '');
    const counts = (ps && ps.counts) || {};
    if (st === 'ready_to_set_up') {
      return deviceName
        ? t('journal.window.sources.folders.photos.row.ready', [['device', deviceName]])
        : t('journal.window.sources.folders.photos.row.ready.nodevice');
    }
    if (st === 'needs_attention') {
      return folderPhotoRowAttentionText(ps, deviceName);
    }
    if (st === 'setting_up') {
      if (sub === 'scan_paused') {
        return deviceName
          ? t('journal.window.sources.folders.photos.row.scan.paused', [['device', deviceName]])
          : t('journal.window.sources.folders.photos.row.scan.paused.nodevice');
      }
      if (sub === 'scanning') {
        return t('journal.window.sources.folders.photos.row.scanning');
      }
      const estimates = (ps && ps.history_estimates) || {};
      const readyN = Number((estimates.all && estimates.all.photos) || (estimates['1y'] && estimates['1y'].photos) || 0);
      if (readyN > 0) {
        return t('journal.window.sources.folders.photos.row.choose', [
          ['quantity', cardinal(readyN)],
          ['count', fmt(readyN)],
        ]);
      }
      return t('journal.window.sources.folders.photos.row.choose.generic');
    }
    if (st === 'paused') {
      const done = Number(counts.received || 0);
      const total = Number(counts.selected || 0);
      const waiting = Number(counts.waiting_on_device || 0);
      if (waiting > 0 && total > 0) {
        return t('journal.window.sources.folders.photos.row.paused.backfill', [
          ['quantity', cardinal(total)],
          ['done', fmt(done)],
          ['total', fmt(total)],
        ]);
      }
      return t('journal.window.sources.folders.photos.row.paused.steady');
    }
    if (st === 'off') {
      return t('journal.window.sources.folders.photos.row.off');
    }
    if (sub === 'volume_offline') {
      return deviceName
        ? t('journal.window.sources.folders.photos.row.attn.volume.offline', [['device', deviceName]])
        : t('journal.window.sources.folders.photos.row.attn.volume.offline.nodevice');
    }
    if (sub === 'bringing_in') {
      const done = Number(counts.received || 0);
      const total = Number(counts.selected || 0);
      return t('journal.window.sources.folders.photos.row.bringing.in', [
        ['quantity', cardinal(total)],
        ['done', fmt(done)],
        ['total', fmt(total)],
      ]);
    }
    const inJournal = Number(counts.in_journal || 0);
    if (inJournal > 0) {
      return t('journal.window.sources.folders.photos.row.in.journal', [
        ['quantity', cardinal(inJournal)],
        ['count', fmt(inJournal)],
      ]);
    }
    return t('journal.window.sources.folders.photos.row.in.journal.none');
  }

  function folderPhotoRowAction(ps) {
    const st = String((ps && ps.state) || '');
    const sub = String((ps && ps.substate) || '');
    if (st === 'setting_up' && sub === 'choose') {
      return { label: t('journal.window.sources.folders.photos.row.action.choose'), tone: 'accent' };
    }
    if (st === 'on' && sub === 'steady') {
      return { label: t('journal.window.sources.folders.photos.row.action.manage'), tone: '' };
    }
    if (st === 'needs_attention') {
      return { label: t('journal.window.sources.folders.photos.row.action.open'), tone: 'attn' };
    }
    return { label: t('journal.window.sources.folders.photos.row.action.open'), tone: '' };
  }

  function folderIconSvg(doc) {
    const ns = 'http://www.w3.org/2000/svg';
    const svg = typeof doc.createElementNS === 'function'
      ? doc.createElementNS(ns, 'svg')
      : doc.createElement('svg');
    svg.setAttribute('class', 'sources-folder-icon');
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.8');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    svg.setAttribute('aria-hidden', 'true');
    const path = typeof doc.createElementNS === 'function'
      ? doc.createElementNS(ns, 'path')
      : doc.createElement('path');
    path.setAttribute('d', 'M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z');
    svg.appendChild(path);
    return svg;
  }

  function folderRowsFrom(entry) {
    if (!entry || entry.status !== 200 || !entry.body || !Array.isArray(entry.body.folders)) {
      return [];
    }
    return entry.body.folders.filter((row) => row && typeof row === 'object');
  }

  function paintFolders(doc, foldersEntry, opts) {
    const rows = folderRowsFrom(foldersEntry);
    if (rows.length === 0) return null;

    const section = el(doc, 'section', 'sources-folders');
    section.setAttribute('aria-labelledby', 'sources-folders-title');

    const head = el(doc, 'div', 'sources-folders-head');
    const title = text(doc, 'h2', 'sources-folders-title', t('journal.window.sources.folders.heading'));
    title.id = 'sources-folders-title';
    head.appendChild(title);
    head.appendChild(text(doc, 'p', 'sources-folders-lede', t('journal.window.sources.folders.lede')));
    section.appendChild(head);

    const f = frame || global.SolSelectiveSync;
    const list = el(doc, 'ul', 'sources-folder-list');
    rows.forEach((folder) => {
      const ps = folder.photo_status && typeof folder.photo_status === 'object' ? folder.photo_status : null;
      const col = (ps && ps.collection) || {};
      const folderId = String(folder.id || col.folder_id || '');
      const deviceCid = String(folder.device_id || col.device_cid || '');
      const kinds = Array.isArray(folder.kinds) ? folder.kinds : [];
      const itemsCount = Number(folder.items_count || 0);
      const segmentsCount = Number(folder.segments_count || 0);
      const addedMs = parseTime(folder.last_added_at);
      const isPhotoOnly = isPhotoOnlyFolder(folder);
      const baseState = Object.prototype.hasOwnProperty.call(FOLDER_STATES, folder.state) ? folder.state : 'on';
      let state = baseState;
      if (isPhotoOnly && Object.prototype.hasOwnProperty.call(FOLDER_STATES, ps.state)) {
        state = ps.state;
      } else if (ps && ps.state === 'needs_attention') {
        state = 'needs_attention';
      }
      const item = el(doc, 'li', state === 'needs_attention' ? 'sources-folder-row is-attention' : 'sources-folder-row');
      if (folderId) item.setAttribute('data-folder-id', folderId);
      if (deviceCid) item.setAttribute('data-device-cid', deviceCid);
      if (folderId) item.setAttribute('data-place', 'folder:' + deviceCid + ':' + folderId);

      const top = el(doc, 'div', 'sources-folder-top');
      const idGroup = el(doc, 'div', 'sources-folder-id');
      idGroup.appendChild(folderIconSvg(doc));
      idGroup.appendChild(text(doc, 'strong', 'sources-folder-name', String(folder.name || '')));
      const deviceLabel = String(folder.device_label || '').trim();
      if (deviceLabel !== '') {
        idGroup.appendChild(text(doc, 'span', 'sources-folder-device', '\u00b7 ' + deviceLabel));
      }
      if (folder.facet && typeof folder.facet === 'object' && folder.facet.title) {
        const chip = el(doc, 'span', 'fchip');
        if (global.ConveyFacetMark && typeof global.ConveyFacetMark.node === 'function') {
          const mark = global.ConveyFacetMark.node(folder.facet, 'sm');
          if (mark) chip.appendChild(mark);
        }
        chip.appendChild(text(doc, 'span', '', String(folder.facet.title)));
        idGroup.appendChild(chip);
      }
      top.appendChild(idGroup);
      if (f && typeof f.renderStatePill === 'function') {
        const pill = f.renderStatePill(doc, state);
        pill.className = (pill.className ? pill.className + ' ' : '') + 'sources-folder-state';
        top.appendChild(pill);
      }
      item.appendChild(top);

      if (kinds.length > 0) {
        const kindRow = el(doc, 'div', 'sources-folder-kinds');
        let kindCount = 0;
        kinds.forEach((k) => {
          if (Object.prototype.hasOwnProperty.call(FOLDER_KIND_KEYS, k)) {
            kindRow.appendChild(text(doc, 'span', 'sources-folder-kind', t(FOLDER_KIND_KEYS[k])));
            kindCount += 1;
          }
        });
        if (kindCount > 0) item.appendChild(kindRow);
      }

      if (!isPhotoOnly) {
        let countLine;
        if (itemsCount === 0 && addedMs === null) {
          countLine = COPY.nothing;
        } else {
          const parts = [
            t('journal.window.sources.folders.items', [
              ['quantity', itemsCount],
              ['count', f && typeof f.formatCount === 'function' ? f.formatCount(itemsCount) : String(itemsCount)],
            ]),
            t('journal.window.sources.folders.segments', [
              ['quantity', segmentsCount],
              ['count', f && typeof f.formatCount === 'function' ? f.formatCount(segmentsCount) : String(segmentsCount)],
            ]),
          ];
          if (addedMs !== null) {
            parts.push(t('journal.window.sources.syncs.last.added', [['when', relative(addedMs, opts.now, opts.timeZone)]]));
          }
          countLine = parts.join('\u00a0\u00b7 ');
        }
        item.appendChild(text(doc, 'p', 'sources-folder-counts', countLine));
      }

      const hasBrowse = Boolean(folderId) && (itemsCount > 0 || segmentsCount > 0);
      const hasBackfill = folder.backfill_active === true;
      if (hasBrowse || hasBackfill) {
        const linksRow = el(doc, 'div', 'sources-folder-links');
        if (hasBrowse) {
          linksRow.appendChild(link(
            doc,
            'sources-folder-browse',
            t('journal.window.sources.folders.browse.link'),
            `/app/items/?scope=folder:${encodeURIComponent(folderId)}`,
          ));
        }
        if (hasBackfill) {
          linksRow.appendChild(link(doc, 'sources-folder-status', t('journal.window.sources.folders.backfill.link'), HEALTH_HREF));
        }
        item.appendChild(linksRow);
      }

      if (ps && folderId) {
        const photoSub = el(
          doc,
          'div',
          ps.state === 'needs_attention' ? 'sources-folder-photos is-attention' : 'sources-folder-photos',
        );
        photoSub.setAttribute('data-folder-photos', 'true');
        photoSub.setAttribute('data-photo-state', String(ps.state || ''));
        const meta = el(doc, 'span', 'sources-folder-photos-meta');
        meta.appendChild(text(doc, 'span', 'sources-folder-photos-label', t('journal.window.sources.folders.photos.row.label')));
        meta.appendChild(text(doc, 'span', 'sources-folder-photos-sep', '\u00a0\u00b7 '));
        const devName = folderPhotoDeviceName(folder, ps);
        meta.appendChild(text(doc, 'span', 'sources-folder-photos-summary', folderPhotoRowSummary(ps, devName, f)));
        photoSub.appendChild(meta);
        const actionSpec = folderPhotoRowAction(ps);
        const actionCls = ['ss-action-link', 'sources-folder-photos-action'];
        if (actionSpec.tone) actionCls.push(actionSpec.tone);
        const actionLink = link(doc, actionCls.join(' '), actionSpec.label, folderPhotoHref(folderId, deviceCid));
        actionLink.setAttribute('data-focus-key', 'folder-photos|' + deviceCid + '|' + folderId);
        photoSub.appendChild(actionLink);
        item.appendChild(photoSub);
      }

      if (state === 'needs_attention' && !(ps && ps.state === 'needs_attention')) {
        const attnRow = el(doc, 'div', 'sources-folder-attn-row');
        attnRow.appendChild(text(doc, 'p', 'sources-folder-attn', t('journal.window.sources.folders.attention', [['device', deviceLabel || 'this device']])));
        attnRow.appendChild(link(doc, 'ss-action-link attn sources-folder-manage', COPY.manage, NETWORK));
        item.appendChild(attnRow);
      }

      list.appendChild(item);
    });
    section.appendChild(list);
    return section;
  }

  function parseAddSlug(search) {
    const raw = String(search || '').replace(/^\?/, '');
    if (!raw) return '';
    const pairs = raw.split('&');
    for (let i = 0; i < pairs.length; i += 1) {
      const idx = pairs[i].indexOf('=');
      const key = idx >= 0 ? pairs[i].slice(0, idx) : pairs[i];
      if (key === 'add') {
        const val = idx >= 0 ? pairs[i].slice(idx + 1) : '';
        try {
          return decodeURIComponent(val.replace(/\+/g, ' ')).trim().toLowerCase();
        } catch (_) {
          return val.trim().toLowerCase();
        }
      }
    }
    return '';
  }

  function catalogMatches(terms, fields) {
    if (!terms.length) return true;
    const hay = global.JournalI18n.filterText(fields.filter(Boolean).join(' '));
    for (let i = 0; i < terms.length; i += 1) {
      if (hay.indexOf(terms[i]) === -1) return false;
    }
    return true;
  }

  function renderDiscoveryBody(doc, bodyHost, catalog, opts) {
    bodyHost.textContent = '';
    const rawQuery = String(opts.discoveryQuery || '').trim();
    const terms = rawQuery ? global.JournalI18n.filterText(rawQuery).split(/\s+/).filter(Boolean) : [];
    const searching = terms.length > 0;
    const highlight = String(opts.addHighlight || '').trim().toLowerCase();

    const syncs = Array.isArray(catalog.syncs) ? catalog.syncs : [];
    const importers = Array.isArray(catalog.importers) ? catalog.importers : [];
    const devices = Array.isArray(catalog.devices) ? catalog.devices : [];
    const deviceSources = Array.isArray(catalog.device_sources) ? catalog.device_sources : [];
    const deviceLabelById = {};
    const paintedLabels = (opts && opts.deviceLabelsById) || {};
    const fallbackDevices = devices.filter((dev) => dev && dev.client_id && !Object.hasOwn(paintedLabels, dev.client_id));
    const labelTotals = {};
    fallbackDevices.forEach((dev) => {
      const base = String(dev.display_label || dev.label || dev.kind || '').trim();
      if (base) labelTotals[base] = (labelTotals[base] || 0) + 1;
    });
    const labelSeen = {};
    devices.forEach((dev) => {
      if (dev && dev.client_id) {
        if (Object.hasOwn(paintedLabels, dev.client_id)) {
          deviceLabelById[dev.client_id] = paintedLabels[dev.client_id];
          return;
        }
        const base = String(dev.display_label || dev.label || dev.kind || '').trim();
        if (!base) {
          deviceLabelById[dev.client_id] = '';
          return;
        }
        if (labelTotals[base] > 1) {
          labelSeen[base] = (labelSeen[base] || 0) + 1;
          deviceLabelById[dev.client_id] = labelSeen[base] === 1 ? base : `${base} (${labelSeen[base]})`;
        } else {
          deviceLabelById[dev.client_id] = base;
        }
      }
    });

    // If ?add=<slug> targets a non-popular importer, expand importers so it is visible.
    if (highlight && !opts.discoveryShowAll) {
      const matchedNonPopular = importers.some(
        (imp) => imp && String(imp.slug || '').toLowerCase() === highlight && imp.popular !== true
      );
      if (matchedNonPopular) {
        opts.discoveryShowAll = true;
      }
    }

    let renderedCount = 0;

    // Compact drop entry (shown at top when not searching, or when query mentions drop/file/paste/upload).
    const dropTitle = t('journal.window.sources.discovery.drop.title');
    const dropDesc = t('journal.window.sources.discovery.drop.desc');
    if (!searching || catalogMatches(terms, [dropTitle, dropDesc, 'drop', 'file', 'upload', 'paste', 'text', 'pdf', 'zip', 'audio', 'image'])) {
      const dropLink = el(doc, 'a', 'sources-discovery-drop');
      dropLink.setAttribute('href', IMPORT_DROP);
      dropLink.setAttribute('data-discovery-drop', 'true');
      dropLink.setAttribute('data-place', 'drop');
      const copy = el(doc, 'div', 'sources-discovery-drop-copy');
      copy.appendChild(text(doc, 'span', 'sources-discovery-drop-title', dropTitle));
      copy.appendChild(text(doc, 'span', 'sources-discovery-drop-desc', dropDesc));
      dropLink.appendChild(copy);
      dropLink.appendChild(text(doc, 'span', 'sources-discovery-drop-cta', t('journal.window.sources.discovery.drop.action')));
      bodyHost.appendChild(dropLink);
      renderedCount += 1;
    }

    // 1. Journal syncs: unconnected by default (+ highlighted slug), excluding
    // any sync already shown in the top Syncs list so rows never repeat back-to-back.
    const shownSyncSlugs = opts && opts.shownSyncSlugs instanceof Set ? opts.shownSyncSlugs : null;
    const visibleSyncs = syncs.filter((sync) => {
      if (!sync || !sync.slug) return false;
      const slugLower = String(sync.slug).toLowerCase();
      if (searching) {
        return catalogMatches(terms, [
          sync.slug,
          sync.name,
          sync.description,
          sync.status_label,
          ...(Array.isArray(sync.synonyms) ? sync.synonyms : []),
        ]);
      }
      if (highlight && slugLower === highlight) return true;
      if (shownSyncSlugs && shownSyncSlugs.has(slugLower)) return false;
      return sync.status === 'available' || sync.status === 'disconnected';
    });

    if (visibleSyncs.length > 0) {
      const group = el(doc, 'div', 'sources-discovery-group');
      group.setAttribute('data-discovery-group', 'syncs');
      const head = el(doc, 'div', 'sources-discovery-group-head');
      head.appendChild(text(doc, 'h3', 'sources-discovery-group-title', t('journal.window.sources.discovery.group.syncs')));
      group.appendChild(head);
      const grid = el(doc, 'div', 'sources-discovery-grid');
      visibleSyncs.forEach((sync) => {
        const slugLower = String(sync.slug).toLowerCase();
        const card = el(doc, 'a', 'sources-discovery-card sources-discovery-sync');
        card.setAttribute('href', String(sync.href || (SOURCES_HREF + encodeURIComponent(sync.slug))));
        card.setAttribute('data-discovery-slug', String(sync.slug));
        card.setAttribute('data-discovery-kind', 'sync');
        card.setAttribute('data-place', 'sync:' + slugLower);
        if (highlight && slugLower === highlight) card.setAttribute('data-highlighted', 'true');

        const top = el(doc, 'div', 'sources-discovery-card-top');
        top.appendChild(text(doc, 'span', 'sources-discovery-card-name', String(sync.name || sync.slug)));
        if (sync.status_label) {
          let chipCls = 'sources-discovery-chip';
          if (sync.status === 'attention') chipCls += ' is-attention';
          else if (sync.status === 'connected' || sync.status === 'setting_up') chipCls += ' is-connected';
          top.appendChild(text(doc, 'span', chipCls, String(sync.status_label)));
        }
        card.appendChild(top);
        if (sync.description) {
          card.appendChild(text(doc, 'p', 'sources-discovery-card-desc', String(sync.description)));
        }
        grid.appendChild(card);
      });
      group.appendChild(grid);
      bodyHost.appendChild(group);
      renderedCount += visibleSyncs.length;
    }

    // 2. One-time importers: popular by default with show-all toggle; all matched when searching.
    const matchedImporters = importers.filter((imp) => {
      if (!imp || !imp.slug) return false;
      if (!searching) return true;
      return catalogMatches(terms, [
        imp.slug,
        imp.name,
        imp.description,
        imp.scope_label,
        ...(Array.isArray(imp.synonyms) ? imp.synonyms : []),
        ...(Array.isArray(imp.family) ? imp.family : []),
      ]);
    });
    const popularImporters = matchedImporters.filter((imp) => imp.popular === true);
    const showAllImporters = searching || Boolean(opts.discoveryShowAll) || popularImporters.length === 0 || popularImporters.length === matchedImporters.length;
    const visibleImporters = showAllImporters ? matchedImporters : popularImporters;

    if (visibleImporters.length > 0) {
      const group = el(doc, 'div', 'sources-discovery-group');
      group.setAttribute('data-discovery-group', 'importers');
      const head = el(doc, 'div', 'sources-discovery-group-head');
      head.appendChild(text(doc, 'h3', 'sources-discovery-group-title', t('journal.window.sources.discovery.group.importers')));
      group.appendChild(head);
      const grid = el(doc, 'div', 'sources-discovery-grid');
      visibleImporters.forEach((imp) => {
        const slugLower = String(imp.slug).toLowerCase();
        const card = el(doc, 'a', 'sources-discovery-card sources-discovery-importer');
        card.setAttribute('href', String(imp.href || (IMPORT + '#guide/' + encodeURIComponent(imp.slug))));
        card.setAttribute('data-discovery-slug', String(imp.slug));
        card.setAttribute('data-discovery-kind', 'importer');
        card.setAttribute('data-place', 'importer:' + slugLower);
        if (highlight && slugLower === highlight) card.setAttribute('data-highlighted', 'true');

        const top = el(doc, 'div', 'sources-discovery-card-top');
        top.appendChild(text(doc, 'span', 'sources-discovery-card-name', String(imp.name || imp.slug)));
        if (imp.scope_label) {
          top.appendChild(text(doc, 'span', 'sources-discovery-chip', String(imp.scope_label)));
        }
        card.appendChild(top);
        if (imp.description) {
          card.appendChild(text(doc, 'p', 'sources-discovery-card-desc', String(imp.description)));
        }
        if (Array.isArray(imp.family) && imp.family.length > 0) {
          const fam = el(doc, 'div', 'sources-discovery-family');
          imp.family.forEach((label) => {
            fam.appendChild(text(doc, 'span', 'sources-discovery-badge', String(label)));
          });
          card.appendChild(fam);
        }
        grid.appendChild(card);
      });
      group.appendChild(grid);

      if (!searching && popularImporters.length > 0 && popularImporters.length < matchedImporters.length) {
        const toggleLabel = opts.discoveryShowAll
          ? t('journal.window.sources.discovery.importers.show.fewer')
          : t('journal.window.sources.discovery.importers.show.all', [['count', String(matchedImporters.length)]]);
        const toggleBtn = text(doc, 'button', 'sources-discovery-more', toggleLabel);
        toggleBtn.setAttribute('type', 'button');
        toggleBtn.setAttribute('data-discovery-toggle-all', 'true');
        toggleBtn.setAttribute('data-place-part', 'show-all');
        toggleBtn.addEventListener('click', () => {
          opts.discoveryShowAll = !opts.discoveryShowAll;
          renderDiscoveryBody(doc, bodyHost, catalog, opts);
        });
        group.appendChild(toggleBtn);
      }
      bodyHost.appendChild(group);
      renderedCount += visibleImporters.length;
    }

    // 3. Device sources: read-only scope notes + active devices (zero fake toggles/checkboxes).
    const visibleDeviceSources = deviceSources.filter((src) => {
      if (!src || !src.slug) return false;
      if (!searching) return true;
      return catalogMatches(terms, [
        src.slug,
        src.name,
        src.description,
        src.scope_label,
        ...(Array.isArray(src.synonyms) ? src.synonyms : []),
      ]);
    });

    if (visibleDeviceSources.length > 0) {
      const group = el(doc, 'div', 'sources-discovery-group');
      group.setAttribute('data-discovery-group', 'devices');
      const head = el(doc, 'div', 'sources-discovery-group-head');
      head.appendChild(text(doc, 'h3', 'sources-discovery-group-title', t('journal.window.sources.discovery.group.devices')));
      head.appendChild(text(doc, 'p', 'sources-discovery-group-note', t('journal.window.sources.discovery.group.devices.note')));
      group.appendChild(head);
      const grid = el(doc, 'div', 'sources-discovery-grid');
      visibleDeviceSources.forEach((src) => {
        const slugLower = String(src.slug).toLowerCase();
        const card = el(doc, 'article', 'sources-discovery-card sources-discovery-device');
        card.setAttribute('data-discovery-slug', String(src.slug));
        card.setAttribute('data-discovery-kind', 'device_source');
        card.setAttribute('data-place', 'device_source:' + slugLower);
        if (highlight && slugLower === highlight) card.setAttribute('data-highlighted', 'true');

        const top = el(doc, 'div', 'sources-discovery-card-top');
        top.appendChild(text(doc, 'span', 'sources-discovery-card-name', String(src.name || src.slug)));
        if (src.scope_label) {
          top.appendChild(text(doc, 'span', 'sources-discovery-chip', String(src.scope_label)));
        }
        card.appendChild(top);
        if (src.description) {
          card.appendChild(text(doc, 'p', 'sources-discovery-card-desc', String(src.description)));
        }
        const activeIds = Array.isArray(src.active_on) ? src.active_on : [];
        if (activeIds.length > 0) {
          const names = activeIds
            .map((cid) => deviceLabelById[cid] || '')
            .filter(Boolean);
          if (names.length > 0) {
            card.appendChild(text(
              doc,
              'p',
              'sources-discovery-active',
              t('journal.window.sources.discovery.device.active', [['devices', global.JournalI18n.list(names)]]),
            ));
          }
        }
        grid.appendChild(card);
      });
      group.appendChild(grid);
      bodyHost.appendChild(group);
      renderedCount += visibleDeviceSources.length;
    }

    if (renderedCount === 0 && searching) {
      const empty = el(doc, 'div', 'sources-discovery-empty');
      empty.appendChild(text(doc, 'span', null, t('journal.window.sources.discovery.empty', [['query', rawQuery]])));
      const reset = text(doc, 'button', 'sources-discovery-reset', t('journal.window.sources.discovery.reset'));
      reset.setAttribute('type', 'button');
      reset.setAttribute('data-discovery-clear-search', 'true');
      reset.setAttribute('data-place-part', 'reset');
      reset.addEventListener('click', () => {
        opts.discoveryQuery = '';
        const input = doc.getElementById('sources-discovery-search');
        if (input) input.value = '';
        renderDiscoveryBody(doc, bodyHost, catalog, opts);
        if (input && typeof input.focus === 'function') input.focus();
      });
      empty.appendChild(reset);
      bodyHost.appendChild(empty);
    }
  }

  function paintDiscovery(doc, root, catalogEntry, opts) {
    if (!catalogEntry || isPending(catalogEntry)) return null;
    const section = el(doc, 'section', 'sources-discovery');
    section.setAttribute('id', 'add');
    section.setAttribute('aria-labelledby', 'sources-discovery-title');

    // Older journal (404): degrade silently to a calm import link with zero error/retry noise.
    if (catalogHidden(catalogEntry)) {
      const head = el(doc, 'div', 'sources-band-head');
      const title = text(doc, 'h2', 'sources-section-title', t('journal.window.sources.discovery.heading'));
      title.setAttribute('id', 'sources-discovery-title');
      head.appendChild(title);
      section.appendChild(head);
      const fallback = el(doc, 'div', 'sources-discovery-fallback');
      fallback.appendChild(link(doc, 'ss-action-link accent sources-discovery-fallback-link', t('journal.window.sources.discovery.fallback.import'), IMPORT));
      section.appendChild(fallback);
      return section;
    }

    // Transient failure (500/network): calm notice + wired retry button + import link.
    if (catalogFailed(catalogEntry)) {
      const head = el(doc, 'div', 'sources-band-head');
      const title = text(doc, 'h2', 'sources-section-title', t('journal.window.sources.discovery.heading'));
      title.setAttribute('id', 'sources-discovery-title');
      head.appendChild(title);
      section.appendChild(head);
      const fallback = el(doc, 'div', 'sources-discovery-fallback');
      fallback.setAttribute('role', 'status');
      fallback.appendChild(text(doc, 'span', 'sources-discovery-fallback-text', t('journal.window.sources.discovery.load.failed')));
      const actions = el(doc, 'div', 'sources-discovery-fallback-actions');
      const retryBtn = text(doc, 'button', 'sources-retry-discovery', COPY.retry);
      retryBtn.setAttribute('type', 'button');
      retryBtn.setAttribute('data-retry-discovery', 'true');
      retryBtn.addEventListener('click', () => load(doc, root, opts, true));
      actions.appendChild(retryBtn);
      actions.appendChild(link(doc, 'ss-action-link accent sources-discovery-fallback-link', t('journal.window.sources.discovery.fallback.import'), IMPORT));
      fallback.appendChild(actions);
      section.appendChild(fallback);
      return section;
    }

    const head = el(doc, 'div', 'sources-discovery-head');
    const headCopy = el(doc, 'div', 'sources-discovery-head-copy');
    const title = text(doc, 'h2', 'sources-section-title', t('journal.window.sources.discovery.heading'));
    title.setAttribute('id', 'sources-discovery-title');
    headCopy.appendChild(title);
    headCopy.appendChild(text(doc, 'p', 'sources-section-lede', t('journal.window.sources.discovery.lede')));
    head.appendChild(headCopy);

    const search = el(doc, 'input', 'sources-discovery-search');
    search.setAttribute('type', 'search');
    search.setAttribute('id', 'sources-discovery-search');
    search.setAttribute('data-place-part', 'search');
    const label = text(doc, 'label', 'sources-search-label', t('journal.window.sources.discovery.search.aria'));
    label.setAttribute('for', 'sources-discovery-search');
    search.setAttribute('autocomplete', 'off');
    search.value = String(opts.discoveryQuery || '');
    const field = el(doc, 'div', 'sources-search-field');
    field.appendChild(label);
    field.appendChild(search);
    head.appendChild(field);
    section.appendChild(head);

    const bodyHost = el(doc, 'div', 'sources-discovery-body');
    renderDiscoveryBody(doc, bodyHost, catalogEntry.body, opts);
    section.appendChild(bodyHost);

    search.addEventListener('input', () => {
      opts.discoveryQuery = search.value || '';
      renderDiscoveryBody(doc, bodyHost, catalogEntry.body, opts);
    });
    return section;
  }

  function findDiscoveryCard(section, slug) {
    const wanted = String(slug || '').trim().toLowerCase();
    if (!wanted) return null;
    const cards = section.querySelectorAll('[data-discovery-slug]');
    for (let i = 0; i < cards.length; i += 1) {
      if (String(cards[i].getAttribute('data-discovery-slug') || '').toLowerCase() === wanted) {
        return cards[i];
      }
    }
    return null;
  }

  function applyDiscoveryDeepLink(doc, root, opts) {
    if (typeof opts.ended === 'function' && opts.ended()) return;
    const loc = opts.location || global.location;
    if (!loc) return;
    const addSlug = parseAddSlug(loc.search);
    const hash = String(loc.hash || '');
    const section = root.querySelector('#add');
    if (!section) return;

    if (addSlug) {
      opts.addHighlight = addSlug;
      let target = findDiscoveryCard(section, addSlug);
      if (!target && opts.last && opts.last.catalog && !catalogFailed(opts.last.catalog) && !catalogHidden(opts.last.catalog)) {
        const bodyHost = section.querySelector('.sources-discovery-body');
        if (bodyHost) {
          opts.discoveryShowAll = true;
          renderDiscoveryBody(doc, bodyHost, opts.last.catalog.body, opts);
          target = findDiscoveryCard(section, addSlug);
        }
      }
      if (target) {
        target.setAttribute('data-highlighted', 'true');
        if (target.tagName !== 'A' && target.tagName !== 'BUTTON' && target.getAttribute('tabindex') === null) {
          target.setAttribute('tabindex', '-1');
        }
        if (typeof target.scrollIntoView === 'function') target.scrollIntoView({ block: 'center' });
        if (typeof target.focus === 'function') target.focus({ preventScroll: true });
        return;
      }
    }

    if (hash === '#add') {
      if (section.getAttribute('tabindex') === null) section.setAttribute('tabindex', '-1');
      if (typeof section.scrollIntoView === 'function') section.scrollIntoView({ block: 'start' });
      const search = section.querySelector('.sources-discovery-search');
      if (search && typeof search.focus === 'function') {
        search.focus({ preventScroll: true });
      } else if (typeof section.focus === 'function') {
        section.focus({ preventScroll: true });
      }
    }
  }

  const CONTROLS = [
    'sources-retry',
    'sources-retry-waiting',
    'sources-retry-discovery',
    'sources-discovery-search',
    'sources-discovery-more',
    'sources-discovery-reset',
    'sources-manage',
    'sources-pair',
    'sources-current',
    'sources-import',
    'sources-folder-browse',
    'sources-folder-status',
    'sources-sync-action-photos',
    'sources-sync-unavailable-photos',
    'sources-sync-action-email',
    'sources-sync-unavailable-email',
    'sources-sync-action-granola',
    'sources-sync-unavailable-granola',
    'sources-sync-action-plaud',
    'sources-sync-unavailable-plaud',
    'sources-sync-action-garmin',
    'sources-sync-unavailable-garmin',
    'sources-sync-action-bluesky',
    'sources-sync-unavailable-bluesky',
    'sources-sync-action-home-assistant',
    'sources-sync-action-lunchmoney',
    'sources-sync-action-oura',
  ];

  function focusedControl(doc, root) {
    const active = doc.activeElement;
    if (!active || active === root || !root.contains(active)) return active === root ? 'root' : null;
    const selection = typeof active.selectionStart === 'number'
      ? { selectionStart: active.selectionStart, selectionEnd: typeof active.selectionEnd === 'number' ? active.selectionEnd : active.selectionStart }
      : null;
    const attrKey = typeof active.getAttribute === 'function' ? active.getAttribute('data-focus-key') : null;
    if (attrKey) return Object.assign({ attrKey: attrKey }, selection);
    const classes = (active.className || '').split(/\s+/);
    const name = CONTROLS.find((value) => classes.indexOf(value) !== -1);
    if (name) return selection ? Object.assign({ cls: name }, selection) : name;
    const waitingCls = classes.find((c) => c.startsWith('sources-waiting-action-'));
    if (waitingCls) return waitingCls;
    // A row or a part of one, which is also how the shell knows it.
    const marked = (name) => active.closest?.('[' + name + ']')?.getAttribute(name) ?? null;
    const place = marked('data-place');
    const part = marked('data-place-part');
    return place === null && part === null ? 'root' : { place: place, part: part, href: active.getAttribute('href') };
  }

  // The control in its row, as it is drawn now. The row itself when only that is left.
  function findMarked(root, held) {
    const first = (within, name, value) => (value === null ? null
      : Array.from(within.querySelectorAll('[' + name + ']')).find((node) => node.getAttribute(name) === value) || null);
    const row = first(root, 'data-place', held.place);
    if (held.place !== null && !row) return null;
    const part = first(row || root, 'data-place-part', held.part);
    if (part || !row || row.getAttribute('href') !== null) return part || row;
    const again = first(row, 'href', held.href);
    if (again) return again;
    if (row.getAttribute('tabindex') === null) row.setAttribute('tabindex', '-1');
    return row;
  }

  function refocus(doc, root, held) {
    if (!held) return;
    let again = null;
    if (typeof held === 'object' && held.attrKey) {
      const nodes = root.querySelectorAll('[data-focus-key]');
      for (let i = 0; i < nodes.length; i += 1) {
        if (nodes[i].getAttribute('data-focus-key') === held.attrKey) {
          again = nodes[i];
          break;
        }
      }
    } else if (typeof held === 'object' && 'place' in held) {
      again = findMarked(root, held);
    } else if (typeof held === 'object' && held.cls) {
      again = root.querySelector('.' + held.cls);
    } else if (held !== 'root') {
      again = root.querySelector('.' + held);
    }
    const target = again || root;
    if (doc.activeElement !== target && typeof target.focus === 'function') target.focus();
    if (again && typeof held === 'object' && typeof held.selectionStart === 'number' && typeof again.setSelectionRange === 'function') {
      try { again.setSelectionRange(held.selectionStart, held.selectionEnd); } catch (_) {}
    }
  }

  function render(doc, root, payload, opts) {
    const held = focusedControl(doc, root);
    paint(doc, root, payload, opts);
    refocus(doc, root, held);
  }

  function paint(doc, root, payload, opts) {
    root.textContent = '';
    const unpacked = unpackPayload(payload);
    const clientsEntry = unpacked.clients;
    root.appendChild(paintSwitcher(doc));
    const waitingStrip = paintWaiting(doc, root, unpacked, opts);
    if (waitingStrip) root.appendChild(waitingStrip);
    root.appendChild(paintDevices(doc, root, clientsEntry, opts));
    const foldersBand = paintFolders(doc, unpacked.folders, opts);
    if (foldersBand) root.appendChild(foldersBand);
    const shownSyncSlugs = new Set();
    const syncsBand = paintSyncs(doc, unpacked.plaud, unpacked.granola, unpacked.garmin, unpacked.bluesky, unpacked.email, unpacked.photos, opts, unpacked.catalog, shownSyncSlugs);
    if (syncsBand) root.appendChild(syncsBand);
    if (opts) opts.shownSyncSlugs = shownSyncSlugs;
    const discoveryBand = paintDiscovery(doc, root, unpacked.catalog, opts);
    if (discoveryBand) root.appendChild(discoveryBand);
  }

  function readiness(clientsEntry) {
    if (failed(clientsEntry.status, clientsEntry.body)) return 'error';
    return clientsEntry.body.clients.length === 0 ? 'empty' : 'content';
  }

  async function fetchEndpoint(fetchFn, url, ended) {
    try {
      const response = await fetchFn(url, { method: 'GET' });
      if (ended()) return null;
      if (!response || typeof response.json !== 'function') {
        return { status: response ? response.status : 0, body: null };
      }
      const status = response.status;
      const body = await response.json();
      if (ended()) return null;
      return { status: status, body: body };
    } catch (_) {
      return ended() ? null : { status: 0, body: null };
    }
  }

  const endedOf = (opts) => () => typeof opts.ended === 'function' && opts.ended();

  // Once, and again when "try again" brings what the first time didn't.
  function report(opts, clientsEntry) {
    const state = readiness(clientsEntry);
    if (typeof opts.ready !== 'function' || (opts.reported && (opts.reported !== 'error' || state === 'error'))) return;
    opts.reported = state;
    opts.ready(state);
  }

  // Draws a whole answer, and while email waits for the keyring, reads only
  // that source again. The open list stays as it is until there is a change.
  function show(doc, root, payload, opts) {
    opts.last = payload;
    render(doc, root, payload, opts);
    const locked = (entry) => Boolean(entry.body) && entry.body.attention_reason === 'keyring_locked';
    if (!locked(payload.email)) {
      if (opts.stopKeyring) opts.stopKeyring();
      opts.stopKeyring = null;
    } else if (opts.every && !opts.stopKeyring) {
      const ended = endedOf(opts);
      opts.stopKeyring = opts.every(async () => {
        const entry = await fetchEndpoint(opts.fetch, EMAIL, ended);
        if (!entry || ended() || !opts.stopKeyring || emailFailed(entry) || locked(entry)) return;
        show(doc, root, Object.assign({}, opts.last, { email: entry }), opts);
      }, KEYRING_MS);
    }
  }

  // Asks for everything on the list again. What is drawn stays until there is an
  // answer, and a row whose read gets none stays as it was.
  async function reread(doc, root, opts) {
    const ended = endedOf(opts);
    if (opts.rereading || ended()) return;
    // The first load is still out, and the time away may have cut it short.
    opts.returned = !opts.last;
    if (opts.returned) return;
    opts.rereading = true;
    // The email row has a read of its own on the way.
    const keys = Object.keys(READS).filter((key) => key !== 'email' || !opts.stopKeyring);
    const entries = await Promise.all(keys.map((key) => fetchEndpoint(opts.fetch, READS[key], ended)));
    opts.rereading = false;
    if (ended()) return;
    const next = Object.assign({}, opts.last);
    keys.forEach((key, i) => {
      if ([0, 502, 503, 504].indexOf(entries[i].status) === -1) next[key] = entries[i];
    });
    next.status = next.clients.status;
    next.body = next.clients.body;
    // How long ago things were is drawn too.
    const now = Date.now();
    if (now - opts.now < 60000 && JSON.stringify(next) === JSON.stringify(opts.last)) return;
    opts.now = now;
    show(doc, root, next, opts);
  }

  async function load(doc, root, opts, isRetry) {
    const ended = endedOf(opts);
    const prev = isRetry ? opts.last : null;
    const needClients = !prev || !prev.clients || failed(prev.clients.status, prev.clients.body);
    const needPlaud = !prev || !prev.plaud || syncFailed(prev.plaud);
    const needGranola = !prev || !prev.granola || syncFailed(prev.granola);
    const needGarmin = !prev || !prev.garmin || (!garminHidden(prev.garmin) && syncFailed(prev.garmin));
    const needBluesky = !prev || !prev.bluesky || blueskyFailed(prev.bluesky);
    const needEmail = !prev || !prev.email || emailFailed(prev.email);
    const needPhotos = !prev || !prev.photos || photosFailed(prev.photos);
    const needFolders = !prev || !prev.folders || (prev.folders.status !== 200 && prev.folders.status !== 404);
    const needImports = !prev || !prev.imports || importsFailed(prev.imports);
    const needCatalog = !prev || !prev.catalog || (!catalogHidden(prev.catalog) && catalogFailed(prev.catalog));

    const live = {
      clients: needClients ? PENDING : prev.clients,
      plaud: needPlaud ? PENDING : prev.plaud,
      granola: needGranola ? PENDING : prev.granola,
      garmin: needGarmin ? PENDING : prev.garmin,
      bluesky: needBluesky ? PENDING : prev.bluesky,
      email: needEmail ? PENDING : prev.email,
      photos: needPhotos ? PENDING : prev.photos,
      folders: needFolders ? PENDING : prev.folders,
      imports: needImports ? PENDING : prev.imports,
      catalog: needCatalog ? PENDING : prev.catalog,
    };

    if (!isRetry && !ended()) {
      render(doc, root, live, opts);
    }

    let settledAll = false;
    let renderScheduled = false;
    const scheduleProgressRender = () => {
      if (settledAll || renderScheduled || ended()) return;
      renderScheduled = true;
      Promise.resolve().then(() => {
        renderScheduled = false;
        if (settledAll || ended()) return;
        render(doc, root, live, opts);
      });
    };

    const fetchSlot = (key, needed) => {
      if (!needed) return Promise.resolve(prev[key]);
      return fetchEndpoint(opts.fetch, READS[key], ended).then((res) => {
        if (!res || ended()) return res;
        live[key] = res;
        if (key === 'clients') report(opts, res);
        scheduleProgressRender();
        return res;
      });
    };

    const results = await Promise.all([
      fetchSlot('clients', needClients),
      fetchSlot('plaud', needPlaud),
      fetchSlot('granola', needGranola),
      fetchSlot('garmin', needGarmin),
      fetchSlot('bluesky', needBluesky),
      fetchSlot('email', needEmail),
      fetchSlot('photos', needPhotos),
      fetchSlot('folders', needFolders),
      fetchSlot('imports', needImports),
      fetchSlot('catalog', needCatalog),
    ]);
    settledAll = true;
    if (ended() || results.some((r) => !r)) return null;
    const payload = {
      status: results[0].status,
      body: results[0].body,
      clients: results[0],
      plaud: results[1],
      granola: results[2],
      garmin: results[3],
      bluesky: results[4],
      email: results[5],
      photos: results[6],
      folders: results[7],
      imports: results[8],
      catalog: results[9],
    };
    show(doc, root, payload, opts);
    report(opts, payload.clients);
    if (opts.returned) reread(doc, root, opts);
    const loc = opts.location || global.location;
    if (!opts.deepLinkApplied && loc && (parseAddSlug(loc.search) || String(loc.hash || '') === '#add')) {
      opts.deepLinkApplied = true;
      const runDeepLink = () => applyDiscoveryDeepLink(doc, root, opts);
      if (typeof opts.schedule === 'function') {
        opts.schedule(runDeepLink);
      } else {
        runDeepLink();
      }
    }
    return payload;
  }

  function stateFor(fetchFn) {
    return {
      now: Date.now(),
      timeZone: Intl.DateTimeFormat().resolvedOptions().timeZone,
      fetch: fetchFn,
      last: null,
      discoveryQuery: '',
      discoveryShowAll: false,
      addHighlight: '',
      deepLinkApplied: false,
    };
  }

  function detailSlugFor(pathname) {
    const match = /^\/app\/sources\/([^/]+)\/?$/.exec(String(pathname || ''));
    if (!match) return null;
    try {
      return decodeURIComponent(match[1]);
    } catch (_) {
      return match[1];
    }
  }

  function detailRouteFor(pathname) {
    const path = String(pathname || '');
    const folderMatch = /^\/app\/sources\/folders\/([^/]+)\/?$/.exec(path);
    if (folderMatch) {
      let folderId = folderMatch[1];
      try {
        folderId = decodeURIComponent(folderId);
      } catch (_) {}
      return { slug: 'folder-photos', folderId: folderId };
    }
    const slug = detailSlugFor(path);
    return slug ? { slug: slug } : null;
  }

  // The one read the address can't be drawn without. A source's page has its own
  // words for being turned off, and a folder's for one that several devices have.
  async function needs(route, read) {
    const matched = detailRouteFor(route.pathname);
    if (matched && matched.folderId) {
      const cid = (new URLSearchParams(route.search || '').get('device_cid') || '').trim();
      const base = '/app/sources/api/folders/' + encodeURIComponent(matched.folderId) + '/photos/status';
      await read(cid ? base + '?device_cid=' + encodeURIComponent(cid) : base, { usable: [400, 404] });
      return;
    }
    const slug = matched && Object.prototype.hasOwnProperty.call(DETAIL_READS, matched.slug) ? matched.slug : '';
    await read(slug ? DETAIL_READS[slug] : CLIENTS, { usable: slug === 'photos' ? [404] : [] });
  }

  function mount(ctx) {
    const doc = global.document;
    const root = doc.getElementById('sources-root');
    if (!root) throw new Error('sources has no root');
    const pathname = (ctx.route && ctx.route.pathname) || (global.location && global.location.pathname) || SOURCES_HREF;
    const matched = detailRouteFor(pathname);
    const sharedFrame = frame || global.SolSelectiveSync;
    if (matched && sharedFrame && typeof sharedFrame.getDetail === 'function') {
      const detail = sharedFrame.getDetail(matched.slug);
      if (detail) {
        // Its address is all that is kept: what is typed there can be a key or a code.
        ctx.keep({});
        return detail.mount(ctx, root, sharedFrame, matched);
      }
    }
    const state = stateFor(ctx.fetch);
    state.every = ctx.visibleInterval;
    state.ended = () => ctx.disposed;
    state.ready = ctx.ready;
    state.location = global.location;
    // An owner who comes back is taken to where they were, not to what the address
    // asked for when they first came.
    const place = ctx.place;
    state.deepLinkApplied = Boolean(place);
    state.addHighlight = place ? '' : parseAddSlug(global.location && global.location.search);
    state.discoveryQuery = place && typeof place.search === 'string' ? place.search : '';
    state.discoveryShowAll = Boolean(place && place.showAll);
    ctx.keep({ save: () => ({ state: { search: state.discoveryQuery, showAll: state.discoveryShowAll } }) });
    state.schedule = (fn) => {
      if (typeof ctx.setTimeout === 'function') {
        ctx.setTimeout(fn, 0);
      } else {
        fn();
      }
    };
    if (typeof ctx.on === 'function') {
      ctx.on(global, 'hashchange', () => {
        if (!ctx.disposed && global.location && global.location.hash === '#add') {
          state.schedule(() => applyDiscoveryDeepLink(doc, root, state));
        }
      });
    }
    ctx.onReturn(() => reread(doc, root, state));
    load(doc, root, state, false).catch((error) => {
      if (!ctx.disposed) global.logError?.(error, { context: 'sources' });
    });
  }

  const api = {
    COPY: COPY,
    relative: relative,
    rowsFor: rowsFor,
    headingTime: headingTime,
    kindWord: kindWord,
    render: render,
    load: load,
    mount: mount,
  };

  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  if (global.SolViews && typeof global.SolViews.register === 'function') {
    global.SolViews.register('sources', { needs: needs, mount: mount });
  }
})(typeof window !== 'undefined' ? window : globalThis);
