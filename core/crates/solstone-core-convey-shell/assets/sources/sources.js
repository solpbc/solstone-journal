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
// 4. Unified journal syncs band (Photos library when enabled, Email, Granola,
//    Plaud, and Garmin when available on desktop) with 1-hop links into
//    `/app/sources/<slug>`.

(function (global) {
  'use strict';

  const frame = global.SolSelectiveSync
    || (typeof require === 'function' ? require('./selective_sync_frame.js') : null);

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
    email: t('journal.window.sources.email.title'),
    photos: t('journal.window.sources.photos.title'),
    syncSyncing: t('journal.window.sources.syncs.state.syncing'),
    syncPaused: t('journal.window.sources.syncs.state.paused'),
    syncUnavailable: t('journal.window.sources.syncs.unavailable'),
    garminExpiring: t('journal.window.sources.syncs.garmin.expiring'),
  };

  const SOURCES_HREF = '/app/sources/';
  const EMAIL_HREF = '/app/sources/email';
  const PHOTOS_HREF = '/app/sources/photos';
  const GRANOLA_HREF = '/app/sources/granola';
  const PLAUD_HREF = '/app/sources/plaud';
  const GARMIN_HREF = '/app/sources/garmin';
  const HEALTH_HREF = '/app/health/';
  const NETWORK = '/app/network/';
  const IMPORT = '/app/import/';
  const CLIENTS = '/app/network/api/clients';
  const PLAUD = '/app/settings/api/plaud';
  const GRANOLA = '/app/settings/api/granola';
  const GARMIN = '/app/settings/api/garmin';
  const EMAIL = '/app/sources/api/email';
  const PHOTOS = '/app/sources/photos/api/state';
  const FOLDERS = '/app/sources/api/folders';
  const IMPORTS_WAITING = '/app/import/api/list?needs_review=1&per_page=100';

  const DEFAULT_SYNC = { status: 200, body: { connected: false, syncing: false } };
  const DEFAULT_GARMIN_SYNC = { status: 200, body: { available: false, connected: false, syncing: false } };
  const DEFAULT_PHOTOS_SYNC = { status: 404, body: { code: 'photos_library_disabled' } };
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
      label: key.replace(/[-_]/g, ' ').toLowerCase(),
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
    const then = typeof value === 'number' ? value : parseTime(value);
    if (then === null) return '';
    const delta = nowMs - then;
    if (delta < 60000) return 'just now';
    const minutes = Math.floor(delta / 60000);
    if (minutes < 60) return minutes === 1 ? '1 min ago' : minutes + ' min ago';
    const hours = Math.floor(delta / 3600000);
    if (hours < 24) return hours === 1 ? '1 hour ago' : hours + ' hours ago';
    const now = ymd(nowMs, timeZone);
    const day = ymd(then, timeZone);
    const prev = previousDay(now.y, now.m, now.d);
    if (day.y === prev.y && day.m === prev.m && day.d === prev.d) return 'yesterday';
    const month = MONTHS[day.m - 1];
    if (day.y === now.y) return month + ' ' + day.d;
    return month + ' ' + day.d + ', ' + day.y;
  }

  function heading(client) {
    const fields = ['display_label', 'owner_label', 'device_label'];
    for (let i = 0; i < fields.length; i += 1) {
      const value = client && client[fields[i]];
      if (typeof value === 'string' && value.trim() !== '') return value.trim();
    }
    return '';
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

  function photosHidden(entry) {
    return Boolean(entry && entry.status === 404);
  }

  function photosFailed(entry) {
    if (photosHidden(entry)) return false;
    if (!entry || entry.status !== 200) return true;
    if (!entry.body || typeof entry.body !== 'object') return true;
    return typeof entry.body.state !== 'string';
  }

  function importsFailed(entry) {
    if (!entry || entry.status !== 200) return true;
    if (!entry.body || typeof entry.body !== 'object') return true;
    return !Array.isArray(entry.body.imports) && !Array.isArray(entry.body.active_uploads);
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
    if (payload && payload.clients && typeof payload.clients === 'object') {
      return {
        clients: payload.clients,
        plaud: payload.plaud || DEFAULT_SYNC,
        granola: payload.granola || DEFAULT_SYNC,
        garmin: payload.garmin || DEFAULT_GARMIN_SYNC,
        email: payload.email || DEFAULT_EMAIL_SYNC,
        photos: payload.photos || DEFAULT_PHOTOS_SYNC,
        folders: payload.folders || DEFAULT_FOLDERS,
        imports: payload.imports || DEFAULT_IMPORTS,
      };
    }
    return {
      clients: payload || { status: 0, body: null },
      plaud: (payload && payload.plaud) || DEFAULT_SYNC,
      granola: (payload && payload.granola) || DEFAULT_SYNC,
      garmin: (payload && payload.garmin) || DEFAULT_GARMIN_SYNC,
      email: (payload && payload.email) || DEFAULT_EMAIL_SYNC,
      photos: (payload && payload.photos) || DEFAULT_PHOTOS_SYNC,
      folders: (payload && payload.folders) || DEFAULT_FOLDERS,
      imports: (payload && payload.imports) || DEFAULT_IMPORTS,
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
    const isImapProvider = String((data && data.provider) || 'gmail').toLowerCase() === 'imap';
    const isOAuthAccount = String((data && data.auth_mode) || '').toLowerCase() === 'oauth';
    const isOAuthReason = isOAuthAccount
      && (reason === 'auth_oauth_required'
        || reason === 'oauth_required'
        || reason === 'auth_failed'
        || reason === 'password_rejected');
    const isPasswordReason = !isOAuthAccount
      && (reason === 'password_rejected'
        || reason === 'auth_failed'
        || reason === 'auth_app_password_required'
        || reason === 'app_password_required'
        || reason === 'auth_password_expired'
        || reason === 'password_expired');
    const gmailOffered = Boolean(data && data.gmail_sign_in_offered === true);
    const memoryOnly = Boolean(data && data.sign_in_custody && data.sign_in_custody.tier === 'memory_only');
    if (reason === 'gmail_sign_in_stopped') {
      return gmailOffered
        ? t('journal.window.sources.email.gmail.stopped.row')
        : t('journal.window.sources.email.gmail.stopped.row.nooffer');
    }
    if (reason === 'gmail_sign_in_needed') {
      if (memoryOnly) {
        return gmailOffered
          ? t('journal.window.sources.email.gmail.needed.memory.row')
          : t('journal.window.sources.email.gmail.needed.memory.row.nooffer');
      }
      return gmailOffered
        ? t('journal.window.sources.email.gmail.needed.row')
        : t('journal.window.sources.email.gmail.needed.row.nooffer');
    }
    if (reason === 'mail_sign_in_needed') {
      return memoryOnly
        ? t('journal.window.sources.email.imap.row.attention.needed.memory')
        : t('journal.window.sources.email.imap.row.attention.needed');
    }
    if (reason === 'all_mail_hidden' || reason === 'imap_disabled') {
      return isImapProvider
        ? t('journal.window.sources.email.imap.row.attention.imap')
        : t('journal.window.sources.email.row.attention.imap');
    }
    if (reason === 'unreachable') {
      return isImapProvider
        ? t('journal.window.sources.email.imap.row.attention.unreachable')
        : t('journal.window.sources.email.row.attention.unreachable');
    }
    if (reason === 'sync_incomplete') {
      return t('journal.window.sources.email.row.attention.incomplete');
    }
    if (isOAuthReason) return t('journal.window.sources.email.imap.row.attention.oauth');
    if (isPasswordReason) {
      return isImapProvider
        ? t('journal.window.sources.email.imap.row.attention.password')
        : t('journal.window.sources.email.row.attention.password');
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
    return seen.join(', ');
  }

  function attentionPhotosDevice(devices) {
    if (!Array.isArray(devices) || devices.length === 0) return '';
    const bad = devices.filter((d) => {
      const acc = d && d.access_state ? String(d.access_state) : '';
      return acc === 'limited' || acc === 'denied' || acc === 'restricted';
    });
    return photosDeviceSummary(bad.length > 0 ? bad : devices);
  }

  function photosAttentionText(data) {
    const substate = (data && data.substate) || '';
    const isAlbum = substate === 'album_contract_error'
      || (data && data.attention_reason === 'smart_album_contract_failed');
    const attnDev = attentionPhotosDevice(data && data.devices);
    if (isAlbum) return t('journal.window.sources.photos.row.attention.album');
    if (attnDev) return t('journal.window.sources.photos.row.attention.access', [['device', attnDev]]);
    return t('journal.window.sources.photos.row.attention.access.nodevice');
  }

  function paintSwitcher(doc, showManageDevices) {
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
    if (showManageDevices) {
      top.appendChild(link(doc, 'sources-manage', COPY.manage, NETWORK));
    }
    header.appendChild(top);
    header.appendChild(text(doc, 'p', 'intake-switcher-lede', COPY.lede));
    return header;
  }

  function collectWaitingItems(unpacked, opts) {
    const items = [];
    const f = frame || global.SolSelectiveSync;

    // 1. Sync repairs / attention
    if (!emailFailed(unpacked.email)) {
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
    if (!photosHidden(unpacked.photos) && !photosFailed(unpacked.photos)) {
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
    if (!syncFailed(unpacked.granola)) {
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
    if (!syncFailed(unpacked.plaud)) {
      const pld = unpacked.plaud.body;
      const attn = syncAttention('plaud', pld);
      if (attn) {
        items.push({
          kind: 'repair',
          id: 'plaud',
          title: t('journal.window.sources.waiting.repair.title', [['source', COPY.plaud]]),
          meta: attn,
          actionLabel: pld.attention_code === 'auth'
            ? t('journal.window.sources.syncs.action.sign.in.again')
            : t('journal.window.sources.syncs.action.fix'),
          actionHref: PLAUD_HREF,
        });
      }
    }
    if (!garminHidden(unpacked.garmin) && !syncFailed(unpacked.garmin)) {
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

    // 2. Waiting staged bulk imports (`imports[].needs_review`)
    const importsOk = !importsFailed(unpacked.imports);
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

    return { items, importsErrored: !importsOk };
  }

  function paintWaiting(doc, root, unpacked, opts) {
    const collected = collectWaitingItems(unpacked, opts);
    if (collected.items.length === 0 && !collected.importsErrored) {
      return null;
    }
    const f = frame || global.SolSelectiveSync;
    const section = el(doc, 'section', 'sources-waiting');
    section.setAttribute('aria-labelledby', 'sources-waiting-title');

    const needsOwnerAction = collected.items.some((item) => (
      item.kind === 'repair'
      || item.kind === 'staged'
      || (item.kind === 'upload' && item.phase === 'paused')
    ));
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
        li.setAttribute('data-waiting-id', item.id);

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
        li.appendChild(link(doc, actCls, item.actionLabel, item.actionHref));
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

  function paintDeviceCard(doc, client, opts) {
    const card = el(doc, 'article', 'sources-card sources-device');
    const name = heading(client);
    card.setAttribute('data-device', name);

    const deviceRows = rowsFor([client]);
    const head = el(doc, 'div', 'sources-card-head');
    const idCol = el(doc, 'div', 'sources-card-id');
    idCol.appendChild(text(doc, 'h3', 'sources-name', name));
    const kind = kindWord(client);
    if (kind) idCol.appendChild(text(doc, 'span', 'sources-kind', kind));
    head.appendChild(idCol);

    const mark = headingTime(client, deviceRows);
    if (mark.kind === 'nothing') {
      head.appendChild(text(doc, 'span', 'sources-none', COPY.nothing));
    } else if (mark.kind === 'time') {
      head.appendChild(text(doc, 'span', 'sources-device-time', relative(mark.ms, opts.now, opts.timeZone)));
    }
    card.appendChild(head);

    if (deviceRows.length > 0) {
      const items = el(doc, 'ul', 'sources-rows');
      deviceRows.forEach((spec) => {
        const parsed = sourceTime(client, spec);
        if (parsed === null) return;
        const item = el(doc, 'li', null);
        item.setAttribute('data-source', spec.label);
        item.appendChild(text(doc, 'span', 'sources-row-label', spec.label));
        item.appendChild(text(doc, 'span', 'sources-cell', relative(parsed, opts.now, opts.timeZone)));
        items.appendChild(item);
      });
      if (items.children.length > 0) {
        card.appendChild(items);
      }
    }

    const scopeNote = kind
      ? t('journal.window.sources.devices.scope.kind', [['kind', kind]])
      : t('journal.window.sources.devices.scope.generic');
    card.appendChild(text(doc, 'p', 'sources-device-scope', scopeNote));
    return card;
  }

  function paintDevices(doc, root, clientsEntry, opts) {
    const band = el(doc, 'section', 'sources-devices-band');
    band.setAttribute('aria-labelledby', 'sources-devices-title');

    const head = el(doc, 'div', 'sources-band-head');
    const title = text(doc, 'h2', 'sources-section-title', COPY.devicesHeading);
    title.setAttribute('id', 'sources-devices-title');
    head.appendChild(title);
    head.appendChild(text(doc, 'p', 'sources-section-lede', COPY.devicesLede));
    band.appendChild(head);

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
    const clients = body.clients;
    if (clients.length === 0) {
      band.appendChild(text(doc, 'p', 'sources-empty', COPY.empty));
      band.appendChild(link(doc, 'sources-pair', COPY.pair, NETWORK));
      return band;
    }

    const grid = el(doc, 'div', 'sources-cards sources-device-grid');
    clients.forEach((client) => {
      grid.appendChild(paintDeviceCard(doc, client, opts));
    });
    band.appendChild(grid);
    return band;
  }

  function paintEmailRow(doc, emailEntry, opts) {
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
      const statusText = total > 0
        ? t('journal.window.sources.email.row.scanning', [
          ['checked', f.formatCount(checked)],
          ['total', f.formatCount(total)],
        ])
        : t('journal.window.sources.email.row.scanning.empty');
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
    const checkedMs = parseTime(sync.last_checked_at);
    if (checkedMs !== null) {
      parts.push(t('journal.window.sources.syncs.last.checked', [['when', relative(checkedMs, opts.now, opts.timeZone)]]));
    }

    const leftOut = lo.total > 0
      ? {
        total: lo.total,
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

  function readyPhotosDeviceKind(photosData, clientsEntry) {
    const capable = photosData && Array.isArray(photosData.capable_device_kinds)
      ? photosData.capable_device_kinds
      : null;
    if (capable && capable.length > 0) {
      if (capable.indexOf('iphone') !== -1) return 'iphone';
      if (capable.indexOf('ipad') !== -1) return 'ipad';
    }
    const clients = clientsEntry && clientsEntry.body && Array.isArray(clientsEntry.body.clients)
      ? clientsEntry.body.clients
      : [];
    let foundIpad = false;
    for (let i = 0; i < clients.length; i += 1) {
      const kind = kindWord(clients[i]);
      if (kind === 'iphone') return 'iphone';
      if (kind === 'ipad') foundIpad = true;
    }
    return foundIpad ? 'ipad' : null;
  }

  function paintPhotosRow(doc, photosEntry, clientsEntry, opts) {
    if (photosHidden(photosEntry)) return null;
    const f = frame || global.SolSelectiveSync;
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
      const kind = readyPhotosDeviceKind(data, clientsEntry);
      const statusText = kind
        ? t('journal.window.sources.photos.row.ready.device', [['device_kind', kind]])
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

  function paintPlaudRow(doc, plaudEntry, opts) {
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
        actionLabel: data.attention_code === 'auth'
          ? t('journal.window.sources.syncs.action.sign.in.again')
          : t('journal.window.sources.syncs.action.fix'),
        actionHref: PLAUD_HREF,
        actionTone: 'attn',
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
    if (garminHidden(garminEntry)) return null;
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

  function paintSyncs(doc, plaudEntry, granolaEntry, garminEntry, emailEntry, photosEntry, clientsEntry, opts) {
    const section = el(doc, 'section', 'sources-syncs');
    section.setAttribute('aria-labelledby', 'sources-syncs-title');

    const head = el(doc, 'div', 'sources-band-head');
    const title = text(doc, 'h2', 'sources-syncs-title', COPY.syncsHeading);
    title.setAttribute('id', 'sources-syncs-title');
    head.appendChild(title);
    head.appendChild(text(doc, 'p', 'sources-section-lede', COPY.syncsLede));
    section.appendChild(head);

    const list = el(doc, 'ul', 'sources-sync-list');
    const photosRow = paintPhotosRow(doc, photosEntry, clientsEntry, opts);
    if (photosRow) list.appendChild(photosRow);
    list.appendChild(paintEmailRow(doc, emailEntry, opts));
    list.appendChild(paintGranolaRow(doc, granolaEntry, opts));
    list.appendChild(paintPlaudRow(doc, plaudEntry, opts));
    const garminRow = paintGarminRow(doc, garminEntry, opts);
    if (garminRow) list.appendChild(garminRow);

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
  };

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
      const state = Object.prototype.hasOwnProperty.call(FOLDER_STATES, folder.state) ? folder.state : 'on';
      const item = el(doc, 'li', state === 'needs_attention' ? 'sources-folder-row is-attention' : 'sources-folder-row');
      if (folder.id) item.setAttribute('data-folder-id', String(folder.id));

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

      const kinds = Array.isArray(folder.kinds) ? folder.kinds : [];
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

      const itemsCount = Number(folder.items_count || 0);
      const segmentsCount = Number(folder.segments_count || 0);
      const addedMs = parseTime(folder.last_added_at);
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
        countLine = parts.join(' \u00b7 ');
      }
      item.appendChild(text(doc, 'p', 'sources-folder-counts', countLine));

      const hasBrowse = Boolean(folder.id) && (itemsCount > 0 || segmentsCount > 0);
      const hasBackfill = folder.backfill_active === true;
      if (hasBrowse || hasBackfill) {
        const linksRow = el(doc, 'div', 'sources-folder-links');
        if (hasBrowse) {
          linksRow.appendChild(link(
            doc,
            'sources-folder-browse',
            t('journal.window.sources.folders.browse.link'),
            `/app/items/?scope=folder:${encodeURIComponent(String(folder.id))}`,
          ));
        }
        if (hasBackfill) {
          linksRow.appendChild(link(doc, 'sources-folder-status', t('journal.window.sources.folders.backfill.link'), HEALTH_HREF));
        }
        item.appendChild(linksRow);
      }

      if (state === 'needs_attention') {
        item.appendChild(text(doc, 'p', 'sources-folder-attn', t('journal.window.sources.folders.attention', [['device', deviceLabel || 'this device']])));
      }

      list.appendChild(item);
    });
    section.appendChild(list);
    return section;
  }

  const CONTROLS = [
    'sources-retry',
    'sources-retry-waiting',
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
  ];

  function focusedControl(doc, root) {
    const active = doc.activeElement;
    if (!active || active === root || !root.contains(active)) return active === root ? 'root' : null;
    const classes = (active.className || '').split(/\s+/);
    const name = CONTROLS.find((value) => classes.indexOf(value) !== -1);
    if (name) return name;
    const waitingCls = classes.find((c) => c.startsWith('sources-waiting-action-'));
    return waitingCls || 'root';
  }

  function refocus(doc, root, held) {
    if (!held) return;
    const again = held === 'root' ? null : root.querySelector('.' + held);
    const target = again || root;
    if (doc.activeElement !== target && typeof target.focus === 'function') target.focus();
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
    const clientsOk = !failed(clientsEntry ? clientsEntry.status : 0, clientsEntry && clientsEntry.body);
    const hasPairedDevices = clientsOk && clientsEntry.body.clients.length > 0;
    root.appendChild(paintSwitcher(doc, hasPairedDevices));
    const waitingStrip = paintWaiting(doc, root, unpacked, opts);
    if (waitingStrip) root.appendChild(waitingStrip);
    root.appendChild(paintDevices(doc, root, clientsEntry, opts));
    const foldersBand = paintFolders(doc, unpacked.folders, opts);
    if (foldersBand) root.appendChild(foldersBand);
    root.appendChild(paintSyncs(doc, unpacked.plaud, unpacked.granola, unpacked.garmin, unpacked.email, unpacked.photos, clientsEntry, opts));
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

  async function load(doc, root, opts, isRetry) {
    const ended = () => typeof opts.ended === 'function' && opts.ended();
    const prev = isRetry ? opts.last : null;
    const needClients = !prev || !prev.clients || failed(prev.clients.status, prev.clients.body);
    const needPlaud = !prev || !prev.plaud || syncFailed(prev.plaud);
    const needGranola = !prev || !prev.granola || syncFailed(prev.granola);
    const needGarmin = !prev || !prev.garmin || (!garminHidden(prev.garmin) && syncFailed(prev.garmin));
    const needEmail = !prev || !prev.email || emailFailed(prev.email);
    const needPhotos = !prev || !prev.photos || (!photosHidden(prev.photos) && photosFailed(prev.photos));
    const needFolders = !prev || !prev.folders || (prev.folders.status !== 200 && prev.folders.status !== 404);
    const needImports = !prev || !prev.imports || importsFailed(prev.imports);
    const results = await Promise.all([
      needClients ? fetchEndpoint(opts.fetch, CLIENTS, ended) : Promise.resolve(prev.clients),
      needPlaud ? fetchEndpoint(opts.fetch, PLAUD, ended) : Promise.resolve(prev.plaud),
      needGranola ? fetchEndpoint(opts.fetch, GRANOLA, ended) : Promise.resolve(prev.granola),
      needGarmin ? fetchEndpoint(opts.fetch, GARMIN, ended) : Promise.resolve(prev.garmin),
      needEmail ? fetchEndpoint(opts.fetch, EMAIL, ended) : Promise.resolve(prev.email),
      needPhotos ? fetchEndpoint(opts.fetch, PHOTOS, ended) : Promise.resolve(prev.photos),
      needFolders ? fetchEndpoint(opts.fetch, FOLDERS, ended) : Promise.resolve(prev.folders),
      needImports ? fetchEndpoint(opts.fetch, IMPORTS_WAITING, ended) : Promise.resolve(prev.imports),
    ]);
    if (ended() || results.some((r) => !r)) return null;
    const payload = {
      status: results[0].status,
      body: results[0].body,
      clients: results[0],
      plaud: results[1],
      granola: results[2],
      garmin: results[3],
      email: results[4],
      photos: results[5],
      folders: results[6],
      imports: results[7],
    };
    opts.last = payload;
    render(doc, root, payload, opts);
    if (typeof opts.ready === 'function' && !opts.reported) {
      opts.reported = true;
      opts.ready(readiness(results[0]));
    }
    return payload;
  }

  function stateFor(fetchFn) {
    return {
      now: Date.now(),
      timeZone: Intl.DateTimeFormat().resolvedOptions().timeZone,
      fetch: fetchFn,
      last: null,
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

  function mount(ctx) {
    const doc = global.document;
    const root = doc.getElementById('sources-root');
    if (!root) throw new Error('sources has no root');
    const pathname = (ctx.route && ctx.route.pathname) || (global.location && global.location.pathname) || SOURCES_HREF;
    const slug = detailSlugFor(pathname);
    const sharedFrame = frame || global.SolSelectiveSync;
    if (slug && sharedFrame && typeof sharedFrame.getDetail === 'function') {
      const detail = sharedFrame.getDetail(slug);
      if (detail) {
        return detail.mount(ctx, root, sharedFrame);
      }
    }
    const state = stateFor(ctx.fetch);
    state.ended = () => ctx.disposed;
    state.ready = ctx.ready;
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
    global.SolViews.register('sources', { mount: mount });
  }
})(typeof window !== 'undefined' ? window : globalThis);
