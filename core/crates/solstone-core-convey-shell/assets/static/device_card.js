// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Shared paired-device identity, routing, and 2-column card component used
// across Network (`/app/network/`) and Sources (`/app/sources/`).
(function (global) {
  'use strict';

  const DEVICE_QUIET_GRACE_MS = 2 * 60 * 60 * 1000;
  const NOT_SOURCE_ROWS = { '': true, mobile: true, 'mobile-segment': true, share: true };
  const OWN_CAPTURE_KEYS = ['', 'mobile', 'mobile-segment'];

  function t(id, args) {
    if (global.JournalI18n && typeof global.JournalI18n.render === 'function') {
      return global.JournalI18n.render(id, args || []);
    }
    return id;
  }

  function formatLocale() {
    return (global.JournalI18n && global.JournalI18n.formatLocale) || undefined;
  }

  function stripCidPrefix(cid) {
    return String(cid || '').trim().replace(/^sha256:/i, '');
  }

  function cidShort(cid, len) {
    const n = typeof len === 'number' && len > 0 ? len : 16;
    return stripCidPrefix(cid).toLowerCase().slice(0, n);
  }

  function deviceHref(cid) {
    const slug = cidShort(cid, 16);
    return slug ? '/app/network/devices/' + encodeURIComponent(slug) : '/app/network/';
  }

  // Resolve a `/app/network/devices/{slug}` segment against paired clients.
  // Fails closed (returns null) on empty, non-hex, <6 chars, 0 matches, or
  // ambiguous (>=2) prefix matches.
  function resolveDeviceBySlug(clients, slug) {
    if (!Array.isArray(clients) || !clients.length) return null;
    const raw = String(slug || '').trim();
    if (!raw) return null;
    const exactFull = clients.find((c) => c && (c.cid === raw || stripCidPrefix(c.cid) === raw));
    if (exactFull) return exactFull;
    const hex = stripCidPrefix(raw).toLowerCase();
    if (!/^[0-9a-f]{6,64}$/.test(hex)) return null;
    const exactHex = clients.find((c) => c && stripCidPrefix(c.cid).toLowerCase() === hex);
    if (exactHex) return exactHex;
    const matches = clients.filter((c) => c && stripCidPrefix(c.cid).toLowerCase().startsWith(hex));
    return matches.length === 1 ? matches[0] : null;
  }

  function rawBaseLabel(client) {
    if (!client || typeof client !== 'object') return '';
    if (client.role === 'peer') {
      return t('journal.window.network.window.state.text.another.journal');
    }
    const fields = ['display_label', 'owner_label', 'device_label', 'client_label'];
    for (let i = 0; i < fields.length; i += 1) {
      const value = client[fields[i]];
      if (typeof value === 'string' && value.trim() !== '') return value.trim();
    }
    return '';
  }

  function canonicalLabel(client, allClients) {
    if (!client || typeof client !== 'object') {
      return t('journal.window.health.status.an.unnamed.device');
    }
    if (client.role === 'peer') {
      return t('journal.window.network.window.state.text.another.journal');
    }
    if (typeof client.disambiguated_label === 'string' && client.disambiguated_label.trim() !== '') {
      return client.disambiguated_label.trim();
    }
    const fallback = t('journal.window.health.status.an.unnamed.device');
    const base = rawBaseLabel(client) || fallback;
    if (Array.isArray(allClients) && allClients.length > 1) {
      const target = base.toLowerCase();
      let count = 0;
      for (let i = 0; i < allClients.length; i += 1) {
        const other = allClients[i];
        if (!other || other.role === 'peer') continue;
        const otherBase = (rawBaseLabel(other) || fallback).toLowerCase();
        if (otherBase === target) count += 1;
      }
      if (count > 1) {
        const suffix = cidShort(client.cid || client.cid_short, 6);
        if (suffix) return base + ' (' + suffix + ')';
      }
    }
    return base;
  }

  function kindWord(client) {
    const reported = (client && client.reported) || {};
    const platform = String(reported.platform || '').trim().toLowerCase();
    const type = reported.device_type == null ? '' : String(reported.device_type).trim().toLowerCase();
    if (platform === 'macos') return 'mac';
    if (platform === 'ios' && type === 'phone') return 'iphone';
    if (platform === 'ios' && type === 'tablet') return 'ipad';
    if (platform === 'ipados') return 'ipad';
    if (platform === 'android' && type === 'phone') return 'phone';
    if (platform === 'android' && type === 'tablet') return 'tablet';
    if (platform === 'android') return null;
    if (platform === 'windows' || platform === 'linux') {
      if (type === 'phone') return 'phone';
      if (type === 'tablet') return 'tablet';
      return 'computer';
    }
    if (platform === 'watchos') return 'watch';
    if (type === 'desktop' || type === 'computer') return 'computer';
    if (type === 'phone') return 'phone';
    if (type === 'tablet') return 'tablet';
    if (type === 'watch') return 'watch';
    return null;
  }

  function kindLabel(client) {
    const kind = kindWord(client);
    if (!kind) return '';
    return t('journal.window.sources.devices.kind.label', [['kind', kind]]);
  }

  function hasSecurityAdvisory(client) {
    return Boolean(
      client
      && client.security_advisory
      && typeof client.security_advisory === 'object'
      && typeof client.security_advisory.fixed_in === 'string'
      && client.security_advisory.fixed_in.trim() !== '',
    );
  }

  function hasSourceAttention(client) {
    const delivery = client && client.source_delivery;
    if (!delivery || typeof delivery !== 'object' || Array.isArray(delivery)) return false;
    return Object.values(delivery).some(
      (entry) => entry && typeof entry === 'object' && entry.state === 'needs_attention',
    );
  }

  // Matches the backend's degraded / active-source-rejection definition without
  // tripping on suppressed off-source `ingest_rejection` metadata (F-8).
  function deviceNeedsAttention(client) {
    if (!client || typeof client !== 'object') return false;
    return client.failing === true
      || client.capture_state === 'degraded'
      || hasSourceAttention(client);
  }

  function isPeerDevice(client) {
    return Boolean(client && (client.role === 'peer' || client.kind === 'peer'));
  }

  // Matches `solstone-core-home/src/readers.rs` capture-ineligible CLI check.
  function isCliNoCapture(client) {
    if (!client || typeof client !== 'object') return false;
    if (client.capture_state !== 'no_capture') return false;
    if (client.last_accepted_ingest_at || client.declared_quiet === true) return false;
    if (deviceNeedsAttention(client) || hasSecurityAdvisory(client)) return false;
    const reported = client.reported || {};
    const appId = typeof reported.app_id === 'string' ? reported.app_id.trim() : '';
    const platform = typeof reported.platform === 'string' ? reported.platform.trim() : '';
    const deviceType = typeof reported.device_type === 'string' ? reported.device_type.trim() : '';
    return (appId === 'solstone' && !deviceType) || platform === 'cli';
  }

  function parseMs(value) {
    if (typeof value === 'number' && Number.isFinite(value)) {
      return value > 1e12 ? value : value * 1000;
    }
    if (typeof value !== 'string' || value.trim() === '') return null;
    const parsed = Date.parse(value);
    return Number.isFinite(parsed) ? parsed : null;
  }

  function namedSourceSpecs() {
    return [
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
  }

  function sourceDisplayLabel(key) {
    const raw = String(key || '').trim();
    if (!raw) return '';
    const specs = namedSourceSpecs();
    for (let i = 0; i < specs.length; i += 1) {
      if (specs[i].keys.indexOf(raw) !== -1) return specs[i].label;
    }
    return t('journal.window.sources.source.or.date.unit.label.other');
  }

  // Each kind a device's own capture sent lately, with its own time, or null when
  // the journal doesn't say.
  function recentKinds(row) {
    return row && row.carried_recently && typeof row.carried_recently === 'object' ? row.carried_recently : null;
  }

  // Whether what is listed for a device looks back only so far.
  function listsRecentKinds(client) {
    const rows = (client && client.source_delivery) || {};
    return OWN_CAPTURE_KEYS.some((k) => recentKinds(rows[k]) !== null);
  }

  function sourceBadges(client) {
    const rows = client && client.source_delivery && typeof client.source_delivery === 'object'
      ? client.source_delivery
      : {};
    const specs = namedSourceSpecs();
    const knownKeys = {};
    const out = [];

    const bestForSpec = (spec) => {
      let bestMs = null;
      let attention = false;
      let rejection = null;
      let sent = false;
      const consider = (row) => {
        if (!row || typeof row !== 'object') return;
        const ms = parseMs(row.last_accepted_ingest_at);
        if (ms !== null && (bestMs === null || ms > bestMs)) bestMs = ms;
        if (row.state === 'needs_attention') {
          attention = true;
          if (!rejection && row.ingest_rejection) rejection = row.ingest_rejection;
        }
      };
      spec.keys.forEach((k) => {
        knownKeys[k] = true;
        consider(rows[k]);
      });
      if (spec.carried) {
        OWN_CAPTURE_KEYS.forEach((k) => {
          const row = rows[k];
          const latest = Boolean(row && Array.isArray(row.carried) && row.carried.indexOf(spec.carried) !== -1);
          const recent = recentKinds(row);
          if (recent ? !(spec.carried in recent) : !latest) return;
          sent = true;
          // The row's own time and state are its latest upload's.
          consider(latest ? row : { last_accepted_ingest_at: recent[spec.carried] });
        });
      }
      if (bestMs !== null || attention || sent) {
        out.push({
          key: spec.keys[0],
          label: spec.label,
          lastMs: bestMs,
          needsAttention: attention,
          rejection: rejection,
        });
      }
    };

    specs.forEach(bestForSpec);
    let otherMs = null;
    let otherAttention = false;
    let otherRejection = null;
    Object.keys(rows).sort().forEach((k) => {
      if (NOT_SOURCE_ROWS[k] || knownKeys[k]) return;
      const row = rows[k];
      if (!row || typeof row !== 'object') return;
      const ms = parseMs(row.last_accepted_ingest_at);
      if (ms !== null && (otherMs === null || ms > otherMs)) otherMs = ms;
      if (row.state === 'needs_attention') {
        otherAttention = true;
        if (!otherRejection && row.ingest_rejection) otherRejection = row.ingest_rejection;
      }
    });
    if (otherMs !== null || otherAttention) {
      out.push({
        key: 'other',
        label: t('journal.window.sources.source.or.date.unit.label.other'),
        lastMs: otherMs,
        needsAttention: otherAttention,
        rejection: otherRejection,
      });
    }
    return out;
  }

  function attentionSources(client) {
    const rows = client && client.source_delivery && typeof client.source_delivery === 'object'
      ? client.source_delivery
      : {};
    const labels = [];
    Object.keys(rows).forEach((key) => {
      const row = rows[key];
      if (!row || typeof row !== 'object' || row.state !== 'needs_attention') return;
      if (NOT_SOURCE_ROWS[key]) return;
      const label = sourceDisplayLabel(key);
      if (label && labels.indexOf(label) === -1) labels.push(label);
    });
    return labels;
  }

  function cardinal(n) {
    if (global.JournalI18n && typeof global.JournalI18n.cardinalQuantity === 'function') {
      return global.JournalI18n.cardinalQuantity(n);
    }
    return Number(n);
  }

  function localizedMonths() {
    return [
      t('journal.window.sources.months.label.january'),
      t('journal.window.sources.months.label.february'),
      t('journal.window.sources.months.label.march'),
      t('journal.window.sources.months.label.april'),
      t('journal.window.sources.months.label.may'),
      t('journal.window.sources.months.label.june'),
      t('journal.window.sources.months.label.july'),
      t('journal.window.sources.months.label.august'),
      t('journal.window.sources.months.label.september'),
      t('journal.window.sources.months.label.october'),
      t('journal.window.sources.months.label.november'),
      t('journal.window.sources.months.label.december'),
    ];
  }

  function ymdInZone(ms, timeZone) {
    const fmtOpts = { year: 'numeric', month: '2-digit', day: '2-digit' };
    if (timeZone) fmtOpts.timeZone = timeZone;
    const parts = new Intl.DateTimeFormat('en-US', fmtOpts).formatToParts(new Date(ms));
    const read = (type) => Number(parts.find((part) => part.type === type).value);
    return { y: read('year'), m: read('month'), d: read('day') };
  }

  function prevYmd(y, m, d) {
    const date = new Date(Date.UTC(y, m - 1, d));
    date.setUTCDate(date.getUTCDate() - 1);
    return { y: date.getUTCFullYear(), m: date.getUTCMonth() + 1, d: date.getUTCDate() };
  }

  function formatRelativeAgo(value, nowMs, opts) {
    const then = parseMs(value);
    if (then === null) return '';
    const now = Number.isFinite(nowMs) ? nowMs : Date.now();
    const delta = Math.max(0, now - then);
    if (delta < 60000) {
      return t('journal.window.shared.status.pane.visible.text.just.now');
    }
    const minutes = Math.floor(delta / 60000);
    if (minutes < 60) {
      return t('journal.window.shared.status.pane.age.elapsed.minute', [
        ['quantity', cardinal(minutes)],
        ['count', String(minutes)],
      ]);
    }
    const hours = Math.floor(delta / 3600000);
    if (hours < 24) {
      return t('journal.window.shared.status.pane.age.elapsed.hour', [
        ['quantity', cardinal(hours)],
        ['count', String(hours)],
      ]);
    }
    const tz = opts && opts.timeZone;
    const nowDay = ymdInZone(now, tz);
    const thenDay = ymdInZone(then, tz);
    const prev = prevYmd(nowDay.y, nowDay.m, nowDay.d);
    if (thenDay.y === prev.y && thenDay.m === prev.m && thenDay.d === prev.d) {
      return t('journal.window.date.yesterday');
    }
    try {
      const fmtOpts = thenDay.y === nowDay.y
        ? { month: 'long', day: 'numeric' }
        : { month: 'long', day: 'numeric', year: 'numeric' };
      if (tz) fmtOpts.timeZone = tz;
      return new Intl.DateTimeFormat(formatLocale(), fmtOpts).format(new Date(then));
    } catch (_) {
      const months = localizedMonths();
      const month = months[thenDay.m - 1] || '';
      if (thenDay.y === nowDay.y) return month + ' ' + thenDay.d;
      return month + ' ' + thenDay.d + ', ' + thenDay.y;
    }
  }

  function formatExplicitDate(value, timeZone) {
    const ms = parseMs(value);
    if (ms === null) return '';
    try {
      const locale = formatLocale();
      const opts = { month: 'short', day: 'numeric', year: 'numeric' };
      if (timeZone) opts.timeZone = timeZone;
      return global.JournalI18n.dateInSentence(new Intl.DateTimeFormat(locale, opts).format(new Date(ms)));
    } catch (_) {
      return new Date(ms).toISOString().slice(0, 10);
    }
  }

  function effectiveCaptureElapsedMs(client, nowMs) {
    if (!client || typeof client !== 'object') return null;
    if (typeof client.capture_elapsed_ms === 'number' && Number.isFinite(client.capture_elapsed_ms) && client.capture_elapsed_ms >= 0) {
      return client.capture_elapsed_ms;
    }
    if (client.clock_skew) return null;
    const ms = parseMs(client.last_accepted_ingest_at);
    if (ms === null) return null;
    const now = Number.isFinite(nowMs) ? nowMs : Date.now();
    return Math.max(0, now - ms);
  }

  function deliveryStatusText(client, nowMs) {
    if (!client || typeof client !== 'object') return t('journal.window.network.delivery.unknown');
    if (deviceNeedsAttention(client)) return t('journal.window.network.delivery.failing');
    if (client.capture_state === 'active') return t('journal.window.network.delivery.adding');
    if (client.capture_state === 'unknown') return t('journal.window.network.delivery.unknown');
    if (!client.last_accepted_ingest_at && client.capture_state === 'no_capture') {
      return client.declared_quiet
        ? t('journal.window.health.status.quiet')
        : t('journal.window.network.delivery.never');
    }
    const elapsed = effectiveCaptureElapsedMs(client, nowMs);
    if (elapsed === null) return t('journal.window.network.delivery.earlier');
    if (elapsed < 60000) return t('journal.window.network.delivery.adding');
    if (typeof global.relativeTime === 'function') {
      return global.relativeTime(elapsed, 'journal.window.network.delivery.elapsed');
    }
    return t('journal.window.network.delivery.earlier');
  }

  function deliveryTone(client, nowMs) {
    if (deviceNeedsAttention(client)) return 'danger';
    if (client && client.capture_state === 'active') return 'active';
    const elapsed = effectiveCaptureElapsedMs(client, nowMs);
    if (elapsed !== null && elapsed < 60000) return 'active';
    return 'neutral';
  }

  function securityVersionText(advisory) {
    if (!advisory || !advisory.fixed_in) return '';
    if (typeof advisory.version === 'string' && advisory.version.trim() !== '') {
      return t('journal.window.devices.security.version.running', [
        ['installed', advisory.version.trim()],
        ['fixed_in', advisory.fixed_in.trim()],
      ]);
    }
    return t('journal.window.devices.security.version.target', [
      ['fixed_in', advisory.fixed_in.trim()],
    ]);
  }

  function compareDevices(left, right) {
    const aAttn = deviceNeedsAttention(left) ? 0 : 1;
    const bAttn = deviceNeedsAttention(right) ? 0 : 1;
    if (aAttn !== bAttn) return aAttn - bAttn;
    const aSec = hasSecurityAdvisory(left) ? 0 : 1;
    const bSec = hasSecurityAdvisory(right) ? 0 : 1;
    if (aSec !== bSec) return aSec - bSec;
    const fields = ['last_accepted_ingest_at', 'last_seen_at', 'paired_at'];
    for (let i = 0; i < fields.length; i += 1) {
      const a = parseMs(left && left[fields[i]]);
      const b = parseMs(right && right[fields[i]]);
      if (a !== b) {
        if (a === null) return 1;
        if (b === null) return -1;
        return b - a;
      }
    }
    const la = canonicalLabel(left).toLowerCase();
    const lb = canonicalLabel(right).toLowerCase();
    return la.localeCompare(lb);
  }

  function makeEl(doc, tag, className, textValue) {
    const node = doc.createElement(tag);
    if (className) node.className = className;
    if (textValue !== undefined && textValue !== null) node.textContent = String(textValue);
    return node;
  }

  function renderCard(doc, client, opts) {
    const o = opts || {};
    const mode = o.mode || 'network';
    const nowMs = Number.isFinite(o.nowMs) ? o.nowMs : Date.now();
    const timeZone = o.timeZone;
    const name = typeof o.displayName === 'string' && o.displayName.trim() !== ''
      ? o.displayName.trim()
      : canonicalLabel(client, o.allClients);
    const shortId = cidShort(client && (client.cid || client.cid_short), 16);
    const href = deviceHref(client && (client.cid || client.cid_short));
    const hasSec = hasSecurityAdvisory(client);
    const isAttn = deviceNeedsAttention(client);
    const kind = kindWord(client);
    const kindText = kindLabel(client);
    const badges = Array.isArray(o.sourceBadges) ? o.sourceBadges : sourceBadges(client);

    const cardClasses = ['sol-device-card'];
    if (mode === 'sources') cardClasses.push('sources-card', 'sources-device');
    if (mode === 'network') cardClasses.push('client-card');
    if (isAttn || hasSec) cardClasses.push('is-attention');

    const card = makeEl(doc, 'article', cardClasses.join(' '));
    if (client && client.cid) card.setAttribute('data-cid', client.cid);
    if (shortId) card.setAttribute('data-cid-short', shortId);
    card.setAttribute('data-device', name);
    card.setAttribute('role', 'listitem');

    // Clickable card header linking to Device Detail (44px+ hit target).
    const head = makeEl(doc, 'a', 'sol-device-card-head');
    head.setAttribute('href', href);
    head.setAttribute('data-device-link', shortId || '');
    head.setAttribute('aria-label', t('journal.window.devices.inspect.aria', [['device', name]]));

    const mainWrap = makeEl(doc, 'span', 'sol-device-card-main');
    const idWrap = makeEl(doc, 'span', 'sol-device-card-id');
    const nameEl = makeEl(doc, 'span', mode === 'sources' ? 'sol-device-card-name sources-name' : 'sol-device-card-name client-name', name);
    idWrap.appendChild(nameEl);
    if (kindText) {
      idWrap.appendChild(makeEl(doc, 'span', mode === 'sources' ? 'sol-device-card-kind sources-kind' : 'sol-device-card-kind', kindText));
    }
    mainWrap.appendChild(idWrap);

    const rightWrap = makeEl(doc, 'span', 'sol-device-card-meta');
    if (hasSec) {
      const secPill = makeEl(doc, 'span', 'sol-device-pill sol-device-pill--danger', t('journal.window.devices.security.update.needed'));
      secPill.setAttribute('data-device-security-pill', 'true');
      rightWrap.appendChild(secPill);
    }
    if (isAttn) {
      const attnPill = makeEl(doc, 'span', 'sol-device-pill sol-device-pill--danger ss-pill client-status stale', t('journal.window.network.delivery.failing'));
      attnPill.setAttribute('data-device-attention-pill', 'true');
      attnPill.setAttribute('data-state', 'needs_attention');
      rightWrap.appendChild(attnPill);
    } else if (!hasSec) {
      if (mode === 'sources') {
        const deviceMs = parseMs(client && client.last_accepted_ingest_at);
        const maxSourceMs = badges.reduce((best, b) => (b.lastMs !== null && (best === null || b.lastMs > best) ? b.lastMs : best), null);
        if (deviceMs === null && maxSourceMs === null) {
          const nonePill = makeEl(doc, 'span', 'sol-device-pill sol-device-pill--neutral sources-none', t('journal.window.sources.copy.nothing.nothing.added.yet'));
          rightWrap.appendChild(nonePill);
        } else if (deviceMs !== null && (maxSourceMs === null || deviceMs > maxSourceMs)) {
          const timeEl = makeEl(doc, 'span', 'sol-device-pill sol-device-pill--neutral sources-device-time', formatRelativeAgo(deviceMs, nowMs, { timeZone }));
          rightWrap.appendChild(timeEl);
        }
      } else {
        const tone = deliveryTone(client, nowMs);
        const statusText = deliveryStatusText(client, nowMs);
        const pillClass = tone === 'active'
          ? 'sol-device-pill sol-device-pill--active client-status connected'
          : 'sol-device-pill sol-device-pill--neutral client-status neutral';
        const statusPill = makeEl(doc, 'span', pillClass, statusText);
        statusPill.setAttribute('data-device-status-pill', 'true');
        rightWrap.appendChild(statusPill);
      }
    }
    if (rightWrap.childNodes && rightWrap.childNodes.length > 0 || (rightWrap.children && rightWrap.children.length > 0)) {
      mainWrap.appendChild(rightWrap);
    }
    head.appendChild(mainWrap);
    const chevron = makeEl(doc, 'span', 'sol-device-card-chevron', '\u203A');
    chevron.setAttribute('aria-hidden', 'true');
    head.appendChild(chevron);
    card.appendChild(head);

    if (hasSec) {
      const verLine = securityVersionText(client.security_advisory);
      if (verLine) {
        const p = makeEl(doc, 'p', 'sol-device-card-security-line', verLine);
        p.setAttribute('data-device-security-version', 'true');
        card.appendChild(p);
      }
    }

    if (isAttn) {
      const affected = attentionSources(client);
      const attnText = affected.length > 0
        ? t('journal.window.sources.devices.attention.with.sources', [['sources', global.JournalI18n.list(affected)]])
        : t('journal.window.sources.devices.attention');
      const attnP = makeEl(doc, 'p', 'sol-device-card-attn sources-device-attn', attnText);
      card.appendChild(attnP);
    }

    if (badges.length > 0) {
      const ul = makeEl(doc, 'ul', mode === 'sources' ? 'sol-device-card-sources sources-rows' : 'sol-device-card-sources');
      badges.forEach((b) => {
        const li = makeEl(doc, 'li', b.needsAttention ? 'sol-device-source-row is-attention' : 'sol-device-source-row');
        li.setAttribute('data-source', b.label);
        li.appendChild(makeEl(doc, 'span', 'sol-device-source-label sources-row-label', b.label));
        if (b.lastMs !== null) {
          li.appendChild(makeEl(doc, 'span', 'sol-device-source-time sources-cell', formatRelativeAgo(b.lastMs, nowMs, { timeZone })));
        }
        ul.appendChild(li);
      });
      card.appendChild(ul);
    }

    if (mode === 'sources') {
      const scopeNote = kind
        ? t('journal.window.sources.devices.scope.by.kind', [['kind', kind]])
        : t('journal.window.sources.devices.scope.generic');
      card.appendChild(makeEl(doc, 'p', 'sol-device-card-foot sources-device-scope', scopeNote));
    } else {
      const pairedDate = formatExplicitDate(client && client.paired_at, timeZone);
      const footParts = [];
      if (hasSec && !isAttn) {
        footParts.push(deliveryStatusText(client, nowMs));
      }
      if (pairedDate) {
        footParts.push(t('journal.window.network.paired.day', [['date', pairedDate]]));
      }
      if (footParts.length > 0) {
        card.appendChild(makeEl(doc, 'p', 'sol-device-card-foot client-paired', footParts.join(' \u00b7 ')));
      }
    }

    return card;
  }

  const SolDeviceCard = {
    DEVICE_QUIET_GRACE_MS,
    cidShort,
    deviceHref,
    resolveDeviceBySlug,
    canonicalLabel,
    kindWord,
    kindLabel,
    hasSecurityAdvisory,
    hasSourceAttention,
    deviceNeedsAttention,
    isPeerDevice,
    isCliNoCapture,
    sourceDisplayLabel,
    sourceBadges,
    listsRecentKinds,
    attentionSources,
    formatRelativeAgo,
    formatExplicitDate,
    effectiveCaptureElapsedMs,
    deliveryStatusText,
    deliveryTone,
    securityVersionText,
    compareDevices,
    renderCard,
  };

  global.SolDeviceCard = SolDeviceCard;
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = SolDeviceCard;
  }
})(typeof window !== 'undefined' ? window : globalThis);
