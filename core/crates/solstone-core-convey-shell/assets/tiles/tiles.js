// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';

  const API_LIST = '/app/tiles/api/list';
  const API_IMPORT_FILE = '/app/tiles/api/import/file';
  const API_IMPORT_ATPROTO = '/app/tiles/api/import/atproto';
  const MAX_CAR_UPLOAD_BYTES = 6 * 1024 * 1024;
  const HEX_COLOR_RE = /^#(?:[0-9a-fA-F]{3}|[0-9a-fA-F]{6})$/;
  const TILE_ID_RE = /^tl_[0-9a-f]{24}$/;
  const AT_URI_RE = /^at:\/\/([^/?#]+)\/ing\.dasl\.masl\/([^/?#]+)$/;
  const SVG_NS = 'http://www.w3.org/2000/svg';

  const ICON_PATHS = {
    blocks: [
      ['rect', { width: '7', height: '7', x: '14', y: '3', rx: '1' }],
      ['path', { d: 'M10 21V8a1 1 0 0 0-1-1H4a1 1 0 0 0-1 1v12a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-5a1 1 0 0 0-1-1H3' }],
    ],
    pin: [
      ['path', { d: 'M12 17v5' }],
      ['path', { d: 'M9 10.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24V16a1 1 0 0 0 1 1h12a1 1 0 0 0 1-1v-.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V7a1 1 0 0 1 1-1 2 2 0 0 0 0-4H8a2 2 0 0 0 0 4 1 1 0 0 1 1 1z' }],
    ],
    plus: [
      ['path', { d: 'M5 12h14' }],
      ['path', { d: 'M12 5v14' }],
    ],
    upload: [
      ['path', { d: 'M12 3v12' }],
      ['path', { d: 'm17 8-5-5-5 5' }],
      ['path', { d: 'M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4' }],
    ],
    link: [
      ['path', { d: 'M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71' }],
      ['path', { d: 'M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71' }],
    ],
    'refresh-cw': [
      ['path', { d: 'M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8' }],
      ['path', { d: 'M21 3v5h-5' }],
      ['path', { d: 'M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16' }],
      ['path', { d: 'M8 16H3v5' }],
    ],
    'trash-2': [
      ['path', { d: 'M3 6h18' }],
      ['path', { d: 'M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6' }],
      ['path', { d: 'M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2' }],
      ['line', { x1: '10', x2: '10', y1: '11', y2: '17' }],
      ['line', { x1: '14', x2: '14', y1: '11', y2: '17' }],
    ],
    x: [
      ['path', { d: 'M18 6 6 18' }],
      ['path', { d: 'm6 6 12 12' }],
    ],
    check: [
      ['path', { d: 'M20 6 9 17l-5-5' }],
    ],
    copy: [
      ['rect', { width: '14', height: '14', x: '8', y: '8', rx: '2', ry: '2' }],
      ['path', { d: 'M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2' }],
    ],
    'triangle-alert': [
      ['path', { d: 'm21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3' }],
      ['path', { d: 'M12 9v4' }],
      ['path', { d: 'M12 17h.01' }],
    ],
    'arrow-up-right': [
      ['path', { d: 'M7 7h10v10' }],
      ['path', { d: 'M7 17 17 7' }],
    ],
    ellipsis: [
      ['circle', { cx: '12', cy: '12', r: '1' }],
      ['circle', { cx: '19', cy: '12', r: '1' }],
      ['circle', { cx: '5', cy: '12', r: '1' }],
    ],
    'file-up': [
      ['path', { d: 'M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z' }],
      ['path', { d: 'M14 2v4a2 2 0 0 0 2 2h4' }],
      ['path', { d: 'M12 12v6' }],
      ['path', { d: 'm15 15-3-3-3 3' }],
    ],
  };

  let openSeq = 0;

  function t(id, args) {
    if (!global.JournalI18n || typeof global.JournalI18n.render !== 'function') {
      return id;
    }
    return global.JournalI18n.render(id, args || []);
  }

  function cardinal(count) {
    if (global.JournalI18n && typeof global.JournalI18n.cardinalQuantity === 'function') {
      return global.JournalI18n.cardinalQuantity(count);
    }
    return count === 1 ? 'one' : 'other';
  }

  function el(doc, tag, className, text) {
    const node = doc.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined && text !== null) node.textContent = String(text);
    return node;
  }

  function iconEl(doc, name, size) {
    const shapes = ICON_PATHS[name];
    if (!shapes || typeof doc.createElementNS !== 'function') {
      const fallback = el(doc, 'span', 'tiles-icon-fallback');
      fallback.setAttribute('aria-hidden', 'true');
      return fallback;
    }
    const svg = doc.createElementNS(SVG_NS, 'svg');
    svg.setAttribute('width', String(size || 16));
    svg.setAttribute('height', String(size || 16));
    svg.setAttribute('viewBox', '0 0 24 24');
    svg.setAttribute('fill', 'none');
    svg.setAttribute('stroke', 'currentColor');
    svg.setAttribute('stroke-width', '1.85');
    svg.setAttribute('stroke-linecap', 'round');
    svg.setAttribute('stroke-linejoin', 'round');
    svg.setAttribute('aria-hidden', 'true');
    shapes.forEach(([tag, attrs]) => {
      const child = doc.createElementNS(SVG_NS, tag);
      Object.keys(attrs).forEach((k) => child.setAttribute(k, attrs[k]));
      svg.appendChild(child);
    });
    return svg;
  }

  function validHex(value) {
    return typeof value === 'string' && HEX_COLOR_RE.test(value.trim()) ? value.trim() : null;
  }

  function contrastInk(hex) {
    let raw = hex.slice(1);
    if (raw.length === 3) {
      raw = raw[0] + raw[0] + raw[1] + raw[1] + raw[2] + raw[2];
    }
    const channels = [0, 2, 4].map((offset) => {
      const c = parseInt(raw.slice(offset, offset + 2), 16) / 255;
      return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
    });
    const lum = 0.2126 * channels[0] + 0.7152 * channels[1] + 0.0722 * channels[2];
    const contrastDark = (lum + 0.05) / 0.05;
    const contrastLight = 1.05 / (lum + 0.05);
    return contrastDark >= contrastLight ? '#1A1A1A' : '#FFFFFF';
  }

  function makeChip(doc, pkg, small) {
    const bg = validHex(pkg && pkg.theme_color) || validHex(pkg && pkg.background_color);
    const chip = el(doc, 'span', 'tiles-chip' + (small ? ' is-sm' : '') + (bg ? '' : ' is-fallback'));
    chip.setAttribute('aria-hidden', 'true');
    if (!bg) {
      chip.appendChild(iconEl(doc, 'blocks', small ? 18 : 20));
      return chip;
    }
    const rawName = String((pkg && (pkg.short_name || pkg.name)) || '').trim();
    const first = Array.from(rawName)[0] || '?';
    chip.style.backgroundColor = bg;
    chip.style.color = contrastInk(bg);
    chip.textContent = first.toUpperCase();
    return chip;
  }

  function shortCid(cid) {
    const s = String(cid || '');
    if (s.length <= 16) return s;
    return s.slice(0, 8) + '…' + s.slice(-4);
  }

  function formatBytes(bytes) {
    const n = Number(bytes);
    if (!Number.isFinite(n) || n < 0) return '0 B';
    if (n < 1024) return `${Math.round(n)} B`;
    if (n < 1024 * 1024) {
      const kb = n / 1024;
      return `${kb < 10 ? kb.toFixed(1) : Math.round(kb)} KB`;
    }
    if (n < 1024 * 1024 * 1024) {
      return `${(n / (1024 * 1024)).toFixed(1)} MB`;
    }
    return `${(n / (1024 * 1024 * 1024)).toFixed(1)} GB`;
  }

  function sanitizeAsciiFilename(name) {
    if (typeof name !== 'string' || !name) return '';
    let out = '';
    for (let i = 0; i < name.length && out.length < 180; i += 1) {
      const code = name.charCodeAt(i);
      if (code >= 0x20 && code <= 0x7e && code !== 0x2f && code !== 0x5c) {
        out += name[i];
      }
    }
    return out.trim();
  }

  function isMacDesktopBrowser(nav) {
    if (!nav) return false;
    const uaPlatform = nav.userAgentData && typeof nav.userAgentData.platform === 'string'
      ? nav.userAgentData.platform.toLowerCase()
      : '';
    if (uaPlatform) {
      return uaPlatform === 'macos';
    }
    const touch = Number(nav.maxTouchPoints) || 0;
    if (touch > 1) return false;
    const probe = `${nav.platform || ''} ${nav.userAgent || ''}`;
    return /macintosh|mac os x|macintel|darwin/i.test(probe);
  }

  function isValidAtUri(value) {
    return typeof value === 'string' && AT_URI_RE.test(value.trim());
  }

  function macDeepLinkFor(tileId) {
    if (typeof tileId !== 'string' || !TILE_ID_RE.test(tileId)) return null;
    return `solstone://tile/${tileId}`;
  }

  function originDisplay(origin) {
    if (!origin || typeof origin !== 'object') {
      return { key: 'journal.window.tiles.origin.file', text: t('journal.window.tiles.origin.file') };
    }
    if (origin.kind === 'agent') {
      const label = String(origin.label || '');
      return {
        key: 'journal.window.tiles.origin.agent',
        text: t('journal.window.tiles.origin.agent', [['agent', label]]),
      };
    }
    if (origin.kind === 'owner_file' || origin.kind === 'bundled') {
      if (origin.filename_hint) {
        return {
          key: 'journal.window.tiles.origin.file.named',
          text: t('journal.window.tiles.origin.file.named', [['filename', String(origin.filename_hint)]]),
        };
      }
      return {
        key: 'journal.window.tiles.origin.file',
        text: t('journal.window.tiles.origin.file'),
      };
    }
    if (origin.kind === 'atproto_record') {
      const handle = typeof origin.handle_hint === 'string' ? origin.handle_hint.replace(/^@/, '').trim() : '';
      if (handle) {
        return {
          key: 'journal.window.tiles.origin.atproto.handle',
          text: t('journal.window.tiles.origin.atproto.handle', [['handle', handle]]),
        };
      }
      return {
        key: 'journal.window.tiles.origin.atproto.nohandle',
        text: t('journal.window.tiles.origin.atproto.nohandle'),
      };
    }
    return { key: 'journal.window.tiles.origin.file', text: t('journal.window.tiles.origin.file') };
  }

  function pendingMetaDisplay(tile, pending) {
    const cid = shortCid(pending && pending.package && pending.package.manifest_cid);
    const submitter = typeof pending.submitted_by === 'string' ? pending.submitted_by : '';
    if (submitter && submitter !== 'owner') {
      const agentLabel = tile.origin && tile.origin.kind === 'agent' && tile.origin.label
        ? String(tile.origin.label)
        : submitter;
      return {
        key: 'journal.window.tiles.update.meta.agent',
        text: t('journal.window.tiles.update.meta.agent', [['agent', agentLabel], ['cid', cid]]),
      };
    }
    if (pending.record_cid) {
      return {
        key: 'journal.window.tiles.update.meta.atproto',
        text: t('journal.window.tiles.update.meta.atproto', [['cid', cid]]),
      };
    }
    return {
      key: 'journal.window.tiles.update.meta.file',
      text: t('journal.window.tiles.update.meta.file', [['cid', cid]]),
    };
  }

  function buildRequestOptions(url, opts) {
    const base = Object.assign({ credentials: 'same-origin', cache: 'no-store' }, opts || {});
    if (typeof global.solWindowRequest === 'function') {
      return global.solWindowRequest(url, base);
    }
    return base;
  }

  async function requestEnvelope(url, opts) {
    const reqOpts = buildRequestOptions(url, opts);
    const response = await global.fetch(url, reqOpts);
    let body = null;
    try {
      body = await response.json();
    } catch (_err) {
      body = null;
    }
    return {
      ok: Boolean(response && response.ok),
      status: response ? Number(response.status) : 0,
      body,
    };
  }

  function notifyBadgesRefresh() {
    if (typeof global.dispatchEvent === 'function' && typeof global.CustomEvent === 'function') {
      try {
        global.dispatchEvent(new global.CustomEvent('sol:refresh-shell-badges'));
      } catch (_err) {}
    }
  }

  function tileName(tile) {
    return String((tile && tile.active && tile.active.name) || '');
  }

  function mountTiles(ctx) {
    const doc = global.document;
    const root = doc.getElementById('tiles-root');
    const modalRoot = doc.getElementById('tiles-modal-root');
    if (!root || !modalRoot) throw new Error('tiles view missing root container');

    const state = {
      loading: true,
      loadError: null,
      readOnly: false,
      suggested: [],
      offers: [],
      installed: [],
      expandedId: null,
      highlightId: null,
      checkingId: null,
      busyKeys: new Set(),
      receipt: null,
      cardReceipts: new Map(), // { tone: 'ok'|'calm'|'err', key, text }
      copiedPrompt: -1,
      modal: null, // null | { kind: 'placeholder', tileId, variant } | { kind: 'add', tab, pin, address, file, busy, error, duplicateId } | { kind: 'remove', tileId, busy }
      pendingUpdateFileTileId: null,
      readySent: false,
    };

    const updateFileInput = el(doc, 'input');
    updateFileInput.setAttribute('type', 'file');
    updateFileInput.setAttribute('accept', '.tile,.car,application/vnd.ipld.car,application/octet-stream');
    updateFileInput.setAttribute('hidden', '');
    updateFileInput.setAttribute('data-tiles-update-input', '');
    modalRoot.appendChild(updateFileInput);

    function alive() {
      return !ctx.disposed && !(ctx.signal && ctx.signal.aborted);
    }

    function markReady() {
      if (!state.readySent && typeof ctx.ready === 'function') {
        state.readySent = true;
        ctx.ready('content');
      }
    }

    function findInstalled(tileId) {
      return state.installed.find((item) => item && item.tile_id === tileId) || null;
    }

    function applyReadOnlyIfNeeded(res) {
      if (res && res.status === 405 && res.body && res.body.reason_code === 'read_only') {
        state.readOnly = true;
        return true;
      }
      return false;
    }

    function errorTextFrom(res, fallbackKey) {
      if (res && res.body && typeof res.body.error === 'string' && res.body.error.trim()) {
        return res.body.error;
      }
      if (res && res.status === 413) {
        return t('journal.window.tiles.add.file.too.large');
      }
      return t(fallbackKey || 'journal.window.tiles.load.error.fallback');
    }

    function setReceipt(tone, key, args, rawText) {
      state.receipt = {
        tone,
        key: key || '',
        text: rawText !== undefined ? rawText : t(key, args),
      };
    }

    function setCommittedReceipt(res, tone, key, args) {
      setReceipt(tone, key, args);
      state.receipt.cleanupPending = res.body?.cleanup_pending === true;
    }

    let listSeq = 0;
    let inFlightCount = 0;
    let lastListFinishedAt = 0;
    const REFRESH_THROTTLE_MS = 1000;
    const now = () => (typeof ctx.now === 'function' ? ctx.now() : Date.now());

    async function loadList(options) {
      const showSpinner = Boolean(options && options.initial);
      const background = Boolean(options && options.background);
      const seq = ++listSeq;
      inFlightCount += 1;
      if (showSpinner) {
        state.loading = true;
        state.loadError = null;
        render();
      }
      try {
        const res = await requestEnvelope(API_LIST, {
          method: 'GET',
          signal: ctx.signal,
        });
        if (!alive() || seq !== listSeq) return;
        state.loading = false;
        if (!res.ok || !res.body || !Array.isArray(res.body.suggested) || !Array.isArray(res.body.installed)) {
          if (background) return;
          state.loadError = {
            reasonCode: (res.body && res.body.reason_code) || 'load_failed',
            message: errorTextFrom(res, 'journal.window.tiles.load.error.fallback'),
          };
        } else {
          if (background && (state.modal !== null || state.busyKeys.size > 0)) {
            return;
          }
          state.loadError = null;
          state.suggested = res.body.suggested;
          state.offers = res.body.offers === undefined ? [] : res.body.offers;
          state.installed = res.body.installed;
          state.authoring = res.body.authoring === true;
          if (state.expandedId && !findInstalled(state.expandedId)) {
            state.expandedId = null;
          }
          if (state.modal && state.modal.tileId && !findInstalled(state.modal.tileId)) {
            state.modal = null;
          }
        }
      } catch (_err) {
        if (!alive() || seq !== listSeq) return;
        state.loading = false;
        if (background) return;
        state.loadError = {
          reasonCode: 'network_error',
          message: t('journal.window.tiles.load.error.fallback'),
        };
      } finally {
        inFlightCount = Math.max(0, inFlightCount - 1);
        if (seq === listSeq) {
          lastListFinishedAt = now();
        }
      }
      if (!alive() || seq !== listSeq) return;
      render();
      markReady();
    }

    function refreshIfIdle() {
      if (!alive() || state.loading || inFlightCount > 0 || state.modal !== null || state.busyKeys.size > 0) {
        return;
      }
      if (now() - lastListFinishedAt < REFRESH_THROTTLE_MS) {
        return;
      }
      loadList({ background: true });
    }

    async function runBusy(key, fn) {
      if (state.busyKeys.has(key)) return;
      state.busyKeys.add(key);
      render();
      try {
        await fn();
      } finally {
        state.busyKeys.delete(key);
        if (alive()) render();
      }
    }

    async function chooseSuggestion(item, isOffer, action, pin) {
      const id = isOffer ? item.id : item.tile_id;
      const pkg = isOffer ? item : item.active;
      const path = isOffer
        ? `/app/tiles/api/offers/${encodeURIComponent(id)}`
        : `/app/tiles/api/tiles/${encodeURIComponent(id)}/${action === 'add' ? 'approve' : 'dismiss'}`;
      const body = { manifest_cid: pkg.manifest_cid };
      if (isOffer) body.action = action;
      if (action === 'add') body.pin = pin;
      await runBusy(`choose:${id}`, async () => {
        state.cardReceipts.delete(id);
        try {
          const res = await requestEnvelope(path, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(body),
          });
          if (!alive() || applyReadOnlyIfNeeded(res)) return;
          if (!res.ok) {
            if (res.body?.reason_code === 'invalid_state') await loadList();
            const msg = errorTextFrom(res);
            state.cardReceipts.set(id, msg);
            setReceipt('err', res.body?.reason_code || '', null, msg);
            return;
          }
          if (action === 'dismiss') {
            setCommittedReceipt(res, 'calm', isOffer
              ? 'journal.window.tiles.offers.dismissed'
              : 'journal.window.tiles.suggested.receipt.dismissed');
          } else {
            const key = pin
              ? 'journal.window.tiles.suggested.receipt.added.pinned'
              : 'journal.window.tiles.suggested.receipt.added';
            setReceipt('ok', key, [['name', pkg.name]]);
          }
          await loadList();
          if (!isOffer || action === 'add') notifyBadgesRefresh();
        } catch (_err) {
          if (alive()) {
            const msg = t('journal.window.tiles.load.error.fallback');
            state.cardReceipts.set(id, msg);
            setReceipt('err', 'journal.window.tiles.load.error.fallback');
          }
        }
      });
    }

    async function handleTogglePin(tile) {
      const wantPin = !(tile.state && tile.state.pinned);
      const name = tileName(tile);
      await runBusy(`pin:${tile.tile_id}`, async () => {
        try {
          const res = await requestEnvelope(
            `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}/pin`,
            {
              method: 'PUT',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ pinned: wantPin }),
            },
          );
          if (!alive()) return;
          if (applyReadOnlyIfNeeded(res)) return;
          if (!res.ok) {
            setReceipt('err', (res.body && res.body.reason_code) || '', null, errorTextFrom(res));
            return;
          }
          const key = wantPin
            ? 'journal.window.tiles.receipt.pinned'
            : 'journal.window.tiles.receipt.unpinned';
          setReceipt('calm', key, [['name', name]]);
          await loadList();
        } catch (_err) {
          if (alive()) setReceipt('err', 'journal.window.tiles.load.error.fallback');
        }
      });
    }

    async function handleApplyUpdate(tile) {
      const name = tileName(tile);
      await runBusy(`upd-apply:${tile.tile_id}`, async () => {
        try {
          const res = await requestEnvelope(
            `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}/update/approve`,
            {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ manifest_cid: tile.pending.package.manifest_cid }),
            },
          );
          if (!alive()) return;
          if (applyReadOnlyIfNeeded(res)) return;
          if (!res.ok) {
            if (res.body?.reason_code === 'invalid_state') await loadList();
            setReceipt('err', (res.body && res.body.reason_code) || '', null, errorTextFrom(res));
            return;
          }
          setCommittedReceipt(res, 'ok', 'journal.window.tiles.update.receipt.applied', [['name', name]]);
          await loadList();
          notifyBadgesRefresh();
        } catch (_err) {
          if (alive()) setReceipt('err', 'journal.window.tiles.load.error.fallback');
        }
      });
    }

    async function handleDismissUpdate(tile) {
      const name = tileName(tile);
      await runBusy(`upd-dismiss:${tile.tile_id}`, async () => {
        try {
          const res = await requestEnvelope(
            `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}/update/dismiss`,
            {
              method: 'POST',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ manifest_cid: tile.pending.package.manifest_cid }),
            },
          );
          if (!alive()) return;
          if (applyReadOnlyIfNeeded(res)) return;
          if (!res.ok) {
            if (res.body?.reason_code === 'invalid_state') await loadList();
            setReceipt('err', (res.body && res.body.reason_code) || '', null, errorTextFrom(res));
            return;
          }
          setCommittedReceipt(res, 'calm', 'journal.window.tiles.update.receipt.dismissed', [['name', name]]);
          await loadList();
          notifyBadgesRefresh();
        } catch (_err) {
          if (alive()) setReceipt('err', 'journal.window.tiles.load.error.fallback');
        }
      });
    }

    async function handleCheckUpdate(tile) {
      const name = tileName(tile);
      state.checkingId = tile.tile_id;
      await runBusy(`upd-check:${tile.tile_id}`, async () => {
        try {
          const res = await requestEnvelope(
            `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}/update/check`,
            { method: 'POST' },
          );
          if (!alive()) return;
          if (applyReadOnlyIfNeeded(res)) return;
          if (!res.ok) {
            setReceipt('err', (res.body && res.body.reason_code) || '', null, errorTextFrom(res));
            return;
          }
          if (res.body && res.body.updated) {
            setCommittedReceipt(res, 'calm', 'journal.window.tiles.receipt.update.found', [['name', name]]);
          } else {
            setReceipt('calm', 'journal.window.tiles.receipt.up.to.date', [['name', name]]);
          }
          await loadList();
          notifyBadgesRefresh();
        } catch (_err) {
          if (alive()) setReceipt('err', 'journal.window.tiles.load.error.fallback');
        } finally {
          state.checkingId = null;
        }
      });
    }

    async function handleUploadUpdateFile(tile, file) {
      if (!tile || !file) return;
      if (Number(file.size) > MAX_CAR_UPLOAD_BYTES) {
        setReceipt('err', 'journal.window.tiles.add.file.too.large');
        render();
        return;
      }
      const name = tileName(tile);
      await runBusy(`upd-file:${tile.tile_id}`, async () => {
        try {
          const headers = { 'Content-Type': 'application/vnd.ipld.car' };
          const res = await requestEnvelope(
            `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}/update/file`,
            {
              method: 'POST',
              headers,
              body: file,
            },
          );
          if (!alive()) return;
          if (applyReadOnlyIfNeeded(res)) return;
          if (!res.ok) {
            setReceipt('err', (res.body && res.body.reason_code) || '', null, errorTextFrom(res));
            return;
          }
          if (res.body && res.body.status === 'unchanged') {
            setReceipt('calm', 'journal.window.tiles.receipt.up.to.date', [['name', name]]);
          } else {
            setCommittedReceipt(res, 'calm', 'journal.window.tiles.update.file.loaded', [['name', name]]);
          }
          await loadList();
          notifyBadgesRefresh();
        } catch (_err) {
          if (alive()) setReceipt('err', 'journal.window.tiles.load.error.fallback');
        }
      });
    }

    async function handleConfirmRemove(tile) {
      const name = tileName(tile);
      if (state.modal && state.modal.kind === 'remove') {
        state.modal.busy = true;
        renderModal();
      }
      await runBusy(`remove:${tile.tile_id}`, async () => {
        try {
          const res = await requestEnvelope(
            `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}`,
            { method: 'DELETE' },
          );
          if (!alive()) return;
          if (applyReadOnlyIfNeeded(res)) {
            state.modal = null;
            return;
          }
          if (!res.ok) {
            state.modal = null;
            setReceipt('err', (res.body && res.body.reason_code) || '', null, errorTextFrom(res));
            return;
          }
          state.modal = null;
          if (state.expandedId === tile.tile_id) state.expandedId = null;
          setCommittedReceipt(res, 'calm', 'journal.window.tiles.remove.receipt', [['name', name]]);
          await loadList();
          notifyBadgesRefresh();
        } catch (_err) {
          if (alive()) {
            state.modal = null;
            setReceipt('err', 'journal.window.tiles.load.error.fallback');
          }
        }
      });
    }

    async function handleSubmitAdd() {
      const m = state.modal;
      if (!m || m.kind !== 'add' || m.busy) return;
      m.error = '';
      m.errorCode = '';
      m.duplicateId = null;

      if (m.tab === 'file') {
        if (!m.file) {
          m.error = t('journal.window.tiles.add.file.missing');
          m.errorCode = 'missing_file';
          renderModal();
          return;
        }
        if (Number(m.file.size) > MAX_CAR_UPLOAD_BYTES) {
          m.error = t('journal.window.tiles.add.file.too.large');
          m.errorCode = 'file_too_large';
          renderModal();
          return;
        }
        m.busy = true;
        renderModal();
        try {
          const headers = { 'Content-Type': 'application/vnd.ipld.car' };
          const safeName = sanitizeAsciiFilename(m.file.name);
          if (safeName) headers['X-Tile-Filename'] = safeName;
          const url = m.pin ? `${API_IMPORT_FILE}?pin=true` : API_IMPORT_FILE;
          const res = await requestEnvelope(url, {
            method: 'POST',
            headers,
            body: m.file,
          });
          if (!alive()) return;
          if (applyReadOnlyIfNeeded(res)) {
            state.modal = null;
            render();
            return;
          }
          if (!res.ok) {
            m.busy = false;
            m.error = errorTextFrom(res);
            m.errorCode = (res.body && res.body.reason_code) || 'import_failed';
            if (res.status === 409 && res.body && res.body.meta && res.body.meta.existing_tile_id) {
              m.duplicateId = String(res.body.meta.existing_tile_id);
            }
            renderModal();
            return;
          }
          const rec = (res.body && res.body.tile) || res.body;
          const addedName = tileName(rec) || safeName;
          const pin = Boolean(m.pin);
          state.modal = null;
          setReceipt(
            'ok',
            pin ? 'journal.window.tiles.add.receipt.pinned' : 'journal.window.tiles.add.receipt',
            [['name', addedName]],
          );
          await loadList();
          notifyBadgesRefresh();
        } catch (_err) {
          if (!alive()) return;
          m.busy = false;
          m.error = t('journal.window.tiles.load.error.fallback');
          m.errorCode = 'network_error';
          renderModal();
        }
        return;
      }

      const uri = String(m.address || '').trim();
      if (!isValidAtUri(uri)) {
        m.error = t('journal.window.tiles.add.address.invalid');
        m.errorCode = 'invalid_at_uri';
        renderModal();
        return;
      }
      m.busy = true;
      renderModal();
      try {
        const res = await requestEnvelope(API_IMPORT_ATPROTO, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ uri, pin: Boolean(m.pin) }),
        });
        if (!alive()) return;
        if (applyReadOnlyIfNeeded(res)) {
          state.modal = null;
          render();
          return;
        }
        if (!res.ok) {
          m.busy = false;
          m.error = errorTextFrom(res);
          m.errorCode = (res.body && res.body.reason_code) || 'import_failed';
          if (res.status === 409 && res.body && res.body.meta && res.body.meta.existing_tile_id) {
            m.duplicateId = String(res.body.meta.existing_tile_id);
          }
          renderModal();
          return;
        }
        const rec = (res.body && res.body.tile) || res.body;
        const addedName = tileName(rec) || uri;
        const pin = Boolean(m.pin);
        state.modal = null;
        setReceipt(
          'ok',
          pin ? 'journal.window.tiles.add.receipt.pinned' : 'journal.window.tiles.add.receipt',
          [['name', addedName]],
        );
        await loadList();
        notifyBadgesRefresh();
      } catch (_err) {
        if (!alive()) return;
        m.busy = false;
        m.error = t('journal.window.tiles.load.error.fallback');
        m.errorCode = 'network_error';
        renderModal();
      }
    }

    async function handleOpenTile(tile) {
      if (!tile || state.readOnly) return;
      const contract = global.solstoneTileContract || null;
      const capName = (contract && contract.capability) || 'solstoneJournalHost';
      const host = global[capName];
      const hasHost = Boolean(host && typeof host.send === 'function');
      const framed = Boolean(contract && contract.topFrameOnly && global.top && global.self && global.top !== global.self);

      if (!hasHost) {
        state.modal = { kind: 'placeholder', tileId: tile.tile_id, variant: 'browser' };
        renderModal();
        return;
      }

      const openType = (contract && contract.open) || 'tile.open';
      const resultType = (contract && contract.result) || 'tile.result';
      const unsupportedType = (contract && contract.unsupported) || 'unsupported';
      const advertised = Array.isArray(host.types) && host.types.includes(openType);

      if (framed || !advertised) {
        state.modal = { kind: 'placeholder', tileId: tile.tile_id, variant: 'unsupported' };
        renderModal();
        return;
      }

      const reqId = `tile-${++openSeq}-${Date.now()}`;
      await runBusy(`open:${tile.tile_id}`, async () => {
        try {
          const reply = await Promise.resolve(host.send({
            type: openType,
            id: reqId,
            tileId: tile.tile_id,
          }));
          if (!alive()) return;
          if (reply && reply.id !== undefined && reply.id !== reqId) {
            state.modal = { kind: 'placeholder', tileId: tile.tile_id, variant: 'unavailable' };
            return;
          }
          if (
            reply
            && (reply.type === unsupportedType
              || (reply.type === resultType && reply.status === 'unsupported'))
          ) {
            state.modal = { kind: 'placeholder', tileId: tile.tile_id, variant: 'unsupported' };
            return;
          }
          if (reply && reply.type === resultType && reply.status === 'opened') {
            state.modal = null;
            setReceipt('ok', 'journal.window.tiles.receipt.opened', [['name', tileName(tile)]]);
            return;
          }
          if (reply && reply.type === resultType && reply.status === 'unavailable') {
            const variant = reply.reason === 'journal_offline' ? 'offline' : 'unavailable';
            state.modal = { kind: 'placeholder', tileId: tile.tile_id, variant };
            return;
          }
          state.modal = { kind: 'placeholder', tileId: tile.tile_id, variant: 'unavailable' };
        } catch (err) {
          if (!alive()) return;
          const isTypeErr = err instanceof TypeError || (err && err.name === 'TypeError');
          state.modal = {
            kind: 'placeholder',
            tileId: tile.tile_id,
            variant: isTypeErr ? 'unsupported' : 'unavailable',
          };
        }
      });
    }

    function openAddModal(tab) {
      if (state.readOnly) return;
      state.modal = {
        kind: 'add',
        tab: tab === 'address' ? 'address' : 'file',
        pin: false,
        address: '',
        file: null,
        busy: false,
        error: '',
        errorCode: '',
        duplicateId: null,
      };
      renderModal();
    }

    function renderWasmHint(key) {
      const hint = el(doc, 'span', 'tiles-wasm');
      hint.setAttribute('data-wasm-hint', '');
      hint.setAttribute('data-i18n-key', key);
      hint.appendChild(iconEl(doc, 'triangle-alert', 14));
      hint.appendChild(el(doc, 'span', null, t(key)));
      return hint;
    }

    function renderButton(opts) {
      const btn = el(doc, 'button', 'tiles-btn' + (opts.variant ? ' ' + opts.variant : ''));
      btn.setAttribute('type', 'button');
      if (opts.dataAttr) {
        Object.keys(opts.dataAttr).forEach((k) => btn.setAttribute(k, opts.dataAttr[k]));
      }
      if (opts.key) btn.setAttribute('data-i18n-key', opts.key);
      if (opts.ariaLabel) btn.setAttribute('aria-label', opts.ariaLabel);
      if (opts.ariaPressed !== undefined) btn.setAttribute('aria-pressed', String(Boolean(opts.ariaPressed)));
      if (opts.ariaExpanded !== undefined) btn.setAttribute('aria-expanded', String(Boolean(opts.ariaExpanded)));
      if (opts.disabled) btn.disabled = true;
      if (opts.icon) btn.appendChild(iconEl(doc, opts.icon, opts.iconSize || 16));
      if (opts.label !== undefined && opts.label !== null) {
        btn.appendChild(el(doc, 'span', null, opts.label));
      }
      if (opts.onClick) btn.addEventListener('click', opts.onClick);
      return btn;
    }

    function renderSuggestedBand(isOffer = false) {
      const items = isOffer ? state.offers : state.suggested;
      const section = isOffer ? 'offers' : 'suggested';
      const headingKey = isOffer ? 'journal.window.tiles.offers.heading' : 'journal.window.tiles.suggested.heading';
      const noteKey = isOffer ? 'journal.window.tiles.offers.note' : 'journal.window.tiles.suggested.note';
      const sec = el(doc, 'section', isOffer ? 'tiles-section' : 'tiles-suggested');
      sec.setAttribute(`data-tiles-${section}`, '');
      sec.setAttribute('aria-labelledby', `tiles-${section}-heading`);

      const head = el(doc, 'div', 'tiles-section-head');
      const h2 = el(doc, 'h2', null, t(headingKey));
      h2.setAttribute('id', `tiles-${section}-heading`);
      h2.setAttribute('data-i18n-key', headingKey);
      head.appendChild(h2);
      if (!isOffer) {
        const count = items.length;
        head.appendChild(el(doc, 'span', 'tiles-section-count', t('journal.window.tiles.suggested.count', [
          ['quantity', cardinal(count)],
          ['count', String(count)],
        ])));
      }
      sec.appendChild(head);

      const note = el(doc, 'p', 'tiles-section-note', t(noteKey));
      note.setAttribute('data-i18n-key', noteKey);
      sec.appendChild(note);

      const list = el(doc, 'div', 'tiles-suggested-list');
      items.forEach((tile) => {
        const id = isOffer ? tile.id : tile.tile_id;
        const idAttr = isOffer ? 'data-offer-id' : 'data-tile-id';
        const pkg = isOffer ? tile : tile.active;
        const item = el(doc, 'article', 'tiles-suggested-item');
        item.setAttribute(idAttr, id);
        item.setAttribute('data-tile-state', isOffer ? 'offer' : 'suggested');

        const left = el(doc, 'div', 'tiles-row-left');
        left.appendChild(makeChip(doc, pkg, false));
        const meta = el(doc, 'div', 'tiles-meta');
        meta.appendChild(el(doc, 'strong', 'tiles-title', pkg.name || ''));
        if (!isOffer || tile.uri) {
          const originKey = isOffer ? 'journal.window.tiles.offers.public' : 'journal.window.tiles.suggested.meta';
          const args = isOffer ? [] : [['agent', String(tile.origin?.label || '')]];
          const originLine = el(doc, 'span', 'tiles-origin', t(originKey, args));
          originLine.setAttribute('data-i18n-key', originKey);
          meta.appendChild(originLine);
        }
        if (pkg.description) {
          meta.appendChild(el(doc, 'span', 'tiles-desc', pkg.description));
        }
        if (pkg.has_wasm_asset) {
          meta.appendChild(renderWasmHint('journal.window.tiles.wasm.hint'));
        }
        left.appendChild(meta);
        item.appendChild(left);

        const busy = state.readOnly || state.busyKeys.has(`choose:${id}`);
        const actions = el(doc, 'div', 'tiles-actions');
        actions.setAttribute('role', 'group');
        actions.setAttribute('aria-label', pkg.name);
        actions.appendChild(renderButton({
          variant: 'is-primary is-compact is-grow',
          label: t('journal.window.tiles.suggested.action.add'),
          key: 'journal.window.tiles.suggested.action.add',
          dataAttr: { 'data-action': 'approve', [idAttr]: id },
          disabled: busy,
          onClick: () => chooseSuggestion(tile, isOffer, 'add', false),
        }));
        actions.appendChild(renderButton({
          variant: 'is-compact',
          label: t('journal.window.tiles.suggested.action.add.pin'),
          key: 'journal.window.tiles.suggested.action.add.pin',
          dataAttr: { 'data-action': 'approve-pin', [idAttr]: id },
          disabled: busy,
          onClick: () => chooseSuggestion(tile, isOffer, 'add', true),
        }));
        actions.appendChild(renderButton({
          variant: 'is-quiet is-compact',
          label: t('journal.window.tiles.suggested.action.dismiss'),
          key: 'journal.window.tiles.suggested.action.dismiss',
          dataAttr: { 'data-action': 'dismiss-suggested', [idAttr]: id },
          disabled: busy,
          onClick: () => chooseSuggestion(tile, isOffer, 'dismiss'),
        }));
        item.appendChild(actions);
        const cardErr = state.cardReceipts.get(id);
        if (cardErr) {
          const errEl = el(doc, 'p', 'tiles-card-receipt', cardErr);
          errEl.setAttribute('data-tiles-card-receipt', id);
          item.appendChild(errEl);
        }
        list.appendChild(item);
      });
      sec.appendChild(list);
      return sec;
    }

    function renderInstalledList() {
      const sec = el(doc, 'section', 'tiles-section');
      sec.setAttribute('data-tiles-installed', '');
      sec.setAttribute('aria-labelledby', 'tiles-added-heading');

      const head = el(doc, 'div', 'tiles-section-head');
      const h2 = el(doc, 'h2', null, t('journal.window.tiles.added.heading'));
      h2.setAttribute('id', 'tiles-added-heading');
      h2.setAttribute('data-i18n-key', 'journal.window.tiles.added.heading');
      const count = state.installed.length;
      head.appendChild(h2);
      head.appendChild(el(doc, 'span', 'tiles-section-count', t('journal.window.tiles.added.count', [
        ['quantity', cardinal(count)],
        ['count', String(count)],
      ])));
      sec.appendChild(head);

      const list = el(doc, 'div', 'tiles-list');
      state.installed.forEach((tile) => {
        const pkg = tile.active || {};
        const pinned = Boolean(tile.state && tile.state.pinned);
        const expanded = state.expandedId === tile.tile_id;
        const highlighted = state.highlightId === tile.tile_id;
        const row = el(doc, 'article', 'tiles-row' + (highlighted ? ' is-highlight' : ''));
        row.setAttribute('data-tile-id', tile.tile_id);
        row.setAttribute('data-tile-state', 'installed');
        row.setAttribute('data-pinned', String(pinned));

        const main = el(doc, 'div', 'tiles-row-main');
        const left = el(doc, 'div', 'tiles-row-left');
        left.appendChild(makeChip(doc, pkg, false));

        const meta = el(doc, 'div', 'tiles-meta');
        meta.appendChild(el(doc, 'strong', 'tiles-title', pkg.name || ''));
        const orig = originDisplay(tile.origin);
        const origEl = el(doc, 'span', 'tiles-origin', orig.text);
        origEl.setAttribute('data-i18n-key', orig.key);
        meta.appendChild(origEl);
        if (pkg.has_wasm_asset) {
          meta.appendChild(renderWasmHint('journal.window.tiles.wasm.hint'));
        }
        left.appendChild(meta);
        main.appendChild(left);

        const actions = el(doc, 'div', 'tiles-actions');
        actions.appendChild(renderButton({
          variant: 'is-compact is-grow',
          label: t('journal.window.tiles.action.open'),
          key: 'journal.window.tiles.action.open',
          dataAttr: { 'data-action': 'open', 'data-tile-id': tile.tile_id },
          disabled: state.readOnly || state.busyKeys.has(`open:${tile.tile_id}`),
          onClick: () => handleOpenTile(tile),
        }));
        const pinKey = pinned ? 'journal.window.tiles.action.pinned' : 'journal.window.tiles.action.pin';
        const pinAriaKey = pinned ? 'journal.window.tiles.action.unpin.aria' : 'journal.window.tiles.action.pin.aria';
        actions.appendChild(renderButton({
          variant: 'is-compact' + (pinned ? ' is-pinned' : ''),
          icon: 'pin',
          iconSize: 15,
          label: t(pinKey),
          key: pinKey,
          ariaPressed: pinned,
          ariaLabel: t(pinAriaKey, [['name', tileName(tile)]]),
          dataAttr: { 'data-action': 'pin', 'data-tile-id': tile.tile_id },
          disabled: state.readOnly || state.busyKeys.has(`pin:${tile.tile_id}`),
          onClick: () => handleTogglePin(tile),
        }));
        actions.appendChild(renderButton({
          variant: 'is-quiet is-icon',
          icon: 'ellipsis',
          iconSize: 17,
          ariaExpanded: expanded,
          ariaLabel: t('journal.window.tiles.action.more.aria', [['name', tileName(tile)]]),
          dataAttr: { 'data-action': 'details', 'data-tile-id': tile.tile_id },
          onClick: () => {
            state.expandedId = expanded ? null : tile.tile_id;
            render();
          },
        }));
        main.appendChild(actions);
        row.appendChild(main);

        if (tile.pending && tile.pending.package) {
          const upd = el(doc, 'div', 'tiles-update-band');
          upd.setAttribute('data-pending-update', tile.tile_id);
          const copy = el(doc, 'div', 'tiles-update-copy');
          const title = el(doc, 'strong', null, t('journal.window.tiles.update.banner'));
          title.setAttribute('data-i18n-key', 'journal.window.tiles.update.banner');
          copy.appendChild(title);
          const pMeta = pendingMetaDisplay(tile, tile.pending);
          const pMetaEl = el(doc, 'span', 'tiles-update-meta', pMeta.text);
          pMetaEl.setAttribute('data-i18n-key', pMeta.key);
          copy.appendChild(pMetaEl);
          if (tile.pending.package.has_wasm_asset) {
            copy.appendChild(renderWasmHint('journal.window.tiles.update.wasm.hint'));
          }
          upd.appendChild(copy);

          const updBusy = state.readOnly
            || state.busyKeys.has(`upd-apply:${tile.tile_id}`)
            || state.busyKeys.has(`upd-dismiss:${tile.tile_id}`);
          const updActions = el(doc, 'div', 'tiles-actions');
          updActions.appendChild(renderButton({
            variant: 'is-primary is-compact',
            label: t('journal.window.tiles.update.action.apply'),
            key: 'journal.window.tiles.update.action.apply',
            dataAttr: { 'data-action': 'update-approve', 'data-tile-id': tile.tile_id },
            disabled: updBusy,
            onClick: () => handleApplyUpdate(tile),
          }));
          updActions.appendChild(renderButton({
            variant: 'is-compact',
            label: t('journal.window.tiles.update.action.dismiss'),
            key: 'journal.window.tiles.update.action.dismiss',
            dataAttr: { 'data-action': 'update-dismiss', 'data-tile-id': tile.tile_id },
            disabled: updBusy,
            onClick: () => handleDismissUpdate(tile),
          }));
          upd.appendChild(updActions);
          row.appendChild(upd);
        }

        if (expanded) {
          const det = el(doc, 'div', 'tiles-details');
          det.setAttribute('data-tile-details', tile.tile_id);
          if (pkg.description) {
            det.appendChild(el(doc, 'div', null, pkg.description));
          }
          const kv = el(doc, 'div', 'tiles-detail-kv');
          const addSep = () => {
            const sep = el(doc, 'span', 'tiles-detail-sep', '\u00b7');
            sep.setAttribute('aria-hidden', 'true');
            kv.appendChild(sep);
          };
          kv.appendChild(el(doc, 'span', null, formatBytes(pkg.total_bytes)));
          if (tile.origin && tile.origin.kind === 'atproto_record' && tile.origin.uri) {
            addSep();
            kv.appendChild(el(doc, 'span', null, t('journal.window.tiles.detail.address', [['uri', String(tile.origin.uri)]])));
          }
          det.appendChild(kv);

          const roNote = el(doc, 'div', null, t('journal.window.tiles.detail.readonly'));
          roNote.setAttribute('data-i18n-key', 'journal.window.tiles.detail.readonly');
          det.appendChild(roNote);

          if (pkg.manifest_cid) {
            const techFold = el(doc, 'details', 'tiles-fold tiles-tech-fold');
            const techSummary = el(doc, 'summary', null, t('journal.window.shell.technical.details'));
            techSummary.setAttribute('data-i18n-key', 'journal.window.shell.technical.details');
            techFold.appendChild(techSummary);
            const techBody = el(doc, 'div', 'tiles-fold-body');
            techBody.appendChild(el(doc, 'span', null, t('journal.window.tiles.detail.version', [['cid', shortCid(pkg.manifest_cid)]])));
            techFold.appendChild(techBody);
            det.appendChild(techFold);
          }

          const dActions = el(doc, 'div', 'tiles-detail-actions');
          const dLeft = el(doc, 'div', 'tiles-detail-actions-left');
          if (tile.origin && tile.origin.kind === 'atproto_record') {
            const checking = state.checkingId === tile.tile_id;
            const chkKey = checking
              ? 'journal.window.tiles.action.checking.update'
              : 'journal.window.tiles.action.check.update';
            dLeft.appendChild(renderButton({
              variant: 'is-compact',
              icon: 'refresh-cw',
              iconSize: 15,
              label: t(chkKey),
              key: chkKey,
              dataAttr: { 'data-action': 'update-check', 'data-tile-id': tile.tile_id },
              disabled: state.readOnly || checking || state.busyKeys.has(`upd-check:${tile.tile_id}`),
              onClick: () => handleCheckUpdate(tile),
            }));
          } else {
            dLeft.appendChild(renderButton({
              variant: 'is-compact',
              icon: 'file-up',
              iconSize: 15,
              label: t('journal.window.tiles.action.update.file'),
              key: 'journal.window.tiles.action.update.file',
              dataAttr: { 'data-action': 'update-file', 'data-tile-id': tile.tile_id },
              disabled: state.readOnly || state.busyKeys.has(`upd-file:${tile.tile_id}`),
              onClick: () => {
                state.pendingUpdateFileTileId = tile.tile_id;
                updateFileInput.value = '';
                if (typeof updateFileInput.click === 'function') updateFileInput.click();
              },
            }));
          }
          dActions.appendChild(dLeft);
          dActions.appendChild(renderButton({
            variant: 'is-danger-quiet is-compact',
            icon: 'trash-2',
            iconSize: 15,
            label: t('journal.window.tiles.action.remove'),
            key: 'journal.window.tiles.action.remove',
            dataAttr: { 'data-action': 'remove', 'data-tile-id': tile.tile_id },
            disabled: state.readOnly,
            onClick: () => {
              state.modal = { kind: 'remove', tileId: tile.tile_id, busy: false };
              renderModal();
            },
          }));
          det.appendChild(dActions);
          row.appendChild(det);
        }

        list.appendChild(row);
      });
      sec.appendChild(list);
      return sec;
    }

    function renderEmptyState() {
      const frag = [];
      const block = el(doc, 'section', 'tiles-empty');
      block.setAttribute('data-tiles-empty', '');
      const h2 = el(doc, 'h2', null, t('journal.window.tiles.empty.heading'));
      h2.setAttribute('data-i18n-key', 'journal.window.tiles.empty.heading');
      block.appendChild(h2);
      if (state.authoring) {
        const p = el(doc, 'p', null, t('journal.window.tiles.empty.body'));
        p.setAttribute('data-i18n-key', 'journal.window.tiles.empty.body');
        block.appendChild(p);
      }
      const cta = el(doc, 'div', 'tiles-empty-cta');
      cta.appendChild(renderButton({
        variant: 'is-primary',
        icon: 'upload',
        label: t('journal.window.tiles.add.file.button'),
        key: 'journal.window.tiles.add.file.button',
        dataAttr: { 'data-action': 'open-add-file' },
        disabled: state.readOnly,
        onClick: () => openAddModal('file'),
      }));
      cta.appendChild(renderButton({
        icon: 'link',
        label: t('journal.window.tiles.add.tab.address'),
        key: 'journal.window.tiles.add.tab.address',
        dataAttr: { 'data-action': 'open-add-address' },
        disabled: state.readOnly,
        onClick: () => openAddModal('address'),
      }));
      block.appendChild(cta);
      frag.push(block);

      if (!state.authoring) return frag;
      const starter = el(doc, 'section', 'tiles-starter');
      const sh = el(doc, 'h3', null, t('journal.window.tiles.starter.heading'));
      sh.setAttribute('data-i18n-key', 'journal.window.tiles.starter.heading');
      starter.appendChild(sh);
      const sList = el(doc, 'div', 'tiles-starter-list');
      [
        'journal.window.tiles.starter.prompt.people',
        'journal.window.tiles.starter.prompt.sleep',
        'journal.window.tiles.starter.prompt.places',
      ].forEach((promptKey, idx) => {
        const promptText = t(promptKey);
        const sRow = el(doc, 'div', 'tiles-starter-row');
        const span = el(doc, 'span', null, promptText);
        span.setAttribute('data-i18n-key', promptKey);
        sRow.appendChild(span);
        const copied = state.copiedPrompt === idx;
        const btnKey = copied ? 'journal.window.tiles.action.copied' : 'journal.window.tiles.action.copy.prompt';
        sRow.appendChild(renderButton({
          variant: 'is-compact',
          icon: copied ? 'check' : 'copy',
          iconSize: 15,
          label: t(btnKey),
          key: btnKey,
          dataAttr: { 'data-copy-prompt': String(idx) },
          onClick: () => {
            const plain = promptText.replace(/^"|"$/g, '');
            if (global.navigator && global.navigator.clipboard && typeof global.navigator.clipboard.writeText === 'function') {
              Promise.resolve(global.navigator.clipboard.writeText(plain))
                .then(() => {
                  state.copiedPrompt = idx;
                  render();
                })
                .catch(() => {});
            }
          },
        }));
        sList.appendChild(sRow);
      });
      starter.appendChild(sList);
      frag.push(starter);
      return frag;
    }

    function renderModal() {
      // Preserve the hidden file update input inside modalRoot.
      while (modalRoot.firstChild) {
        modalRoot.removeChild(modalRoot.firstChild);
      }
      modalRoot.appendChild(updateFileInput);

      const m = state.modal;
      if (!m) return;

      const backdrop = el(doc, 'div', 'tiles-backdrop');
      backdrop.setAttribute('data-modal-backdrop', '');
      backdrop.addEventListener('click', (event) => {
        if (event.target === backdrop && !m.busy) {
          state.modal = null;
          renderModal();
        }
      });

      const card = el(doc, 'div', 'tiles-modal-card');
      card.setAttribute('role', 'dialog');
      card.setAttribute('aria-modal', 'true');
      card.setAttribute('data-modal-kind', m.kind);

      const closeBtn = el(doc, 'button', 'tiles-modal-close');
      closeBtn.setAttribute('type', 'button');
      closeBtn.setAttribute('aria-label', t('journal.window.tiles.action.close'));
      closeBtn.setAttribute('data-modal-close', '');
      if (m.busy) closeBtn.disabled = true;
      closeBtn.appendChild(iconEl(doc, 'x', 19));
      closeBtn.addEventListener('click', () => {
        if (m.busy) return;
        state.modal = null;
        renderModal();
      });

      if (m.kind === 'placeholder') {
        const tile = findInstalled(m.tileId);
        if (!tile) { state.modal = null; return; }
        const pinned = Boolean(tile.state && tile.state.pinned);
        const variant = m.variant || 'browser';
        card.setAttribute('data-placeholder-variant', variant);
        card.setAttribute('aria-labelledby', 'tiles-ph-heading');

        let headKey = 'journal.window.tiles.placeholder.browser.heading';
        let bodyKey = 'journal.window.tiles.placeholder.browser.body';
        let headArgs = [];
        let bodyArgs = [];
        if (variant === 'unsupported') {
          headKey = 'journal.window.tiles.placeholder.unsupported.heading';
          bodyKey = 'journal.window.tiles.placeholder.unsupported.body';
          bodyArgs = [['name', tileName(tile)]];
        } else if (variant === 'offline') {
          headKey = 'journal.window.tiles.placeholder.unavailable.heading';
          headArgs = [['name', tileName(tile)]];
          bodyKey = 'journal.window.tiles.placeholder.offline.body';
        } else if (variant === 'unavailable') {
          headKey = 'journal.window.tiles.placeholder.unavailable.heading';
          headArgs = [['name', tileName(tile)]];
          bodyKey = 'journal.window.tiles.placeholder.unavailable.body';
        }

        const head = el(doc, 'div', 'tiles-modal-head');
        const h2 = el(doc, 'h2', null, t(headKey, headArgs));
        h2.setAttribute('id', 'tiles-ph-heading');
        h2.setAttribute('data-i18n-key', headKey);
        head.appendChild(h2);
        head.appendChild(closeBtn);
        card.appendChild(head);

        const context = el(doc, 'div', 'tiles-modal-context');
        context.appendChild(makeChip(doc, tile.active || {}, true));
        const cMeta = el(doc, 'div', 'tiles-meta');
        cMeta.appendChild(el(doc, 'strong', 'tiles-title', tileName(tile)));
        cMeta.appendChild(el(doc, 'span', 'tiles-origin', originDisplay(tile.origin).text));
        context.appendChild(cMeta);
        card.appendChild(context);

        const bodyEl = el(doc, 'p', 'tiles-modal-body', t(bodyKey, bodyArgs));
        bodyEl.setAttribute('data-i18n-key', bodyKey);
        card.appendChild(bodyEl);

        if (variant === 'browser' && isMacDesktopBrowser(global.navigator)) {
          const href = macDeepLinkFor(tile.tile_id);
          if (href) {
            const pActions = el(doc, 'div', 'tiles-modal-actions');
            // Intentionally omits data-solstone-outside because external-navigation
            // only admits http: and https: URLs.
            const link = el(doc, 'a', 'tiles-btn is-primary');
            link.setAttribute('href', href);
            link.setAttribute('data-mac-open-link', href);
            link.setAttribute('data-i18n-key', 'journal.window.tiles.placeholder.browser.open.mac');
            link.appendChild(iconEl(doc, 'arrow-up-right', 16));
            link.appendChild(el(doc, 'span', null, t('journal.window.tiles.placeholder.browser.open.mac')));
            pActions.appendChild(link);
            card.appendChild(pActions);
          }
        } else if (variant === 'unavailable' || variant === 'offline') {
          const pActions = el(doc, 'div', 'tiles-modal-actions');
          pActions.appendChild(renderButton({
            variant: 'is-primary',
            label: t('journal.window.tiles.action.retry'),
            key: 'journal.window.tiles.action.retry',
            dataAttr: { 'data-action': 'retry-open', 'data-tile-id': tile.tile_id },
            disabled: state.readOnly || state.busyKeys.has(`open:${tile.tile_id}`),
            onClick: () => handleOpenTile(tile),
          }));
          card.appendChild(pActions);
        }

        if (variant === 'browser') {
          const details = el(doc, 'details', 'tiles-fold');
          const summary = el(doc, 'summary', null, t('journal.window.tiles.placeholder.browser.why.summary'));
          summary.setAttribute('data-i18n-key', 'journal.window.tiles.placeholder.browser.why.summary');
          const foldBody = el(doc, 'div', 'tiles-fold-body', t('journal.window.tiles.placeholder.browser.why.body'));
          foldBody.setAttribute('data-i18n-key', 'journal.window.tiles.placeholder.browser.why.body');
          details.appendChild(summary);
          details.appendChild(foldBody);
          card.appendChild(details);
        }

        const spread = el(doc, 'div', 'tiles-modal-spread');
        const pinKey = pinned ? 'journal.window.tiles.action.pinned' : 'journal.window.tiles.action.pin';
        spread.appendChild(renderButton({
          variant: 'is-compact' + (pinned ? ' is-pinned' : ''),
          icon: 'pin',
          iconSize: 15,
          label: t(pinKey),
          key: pinKey,
          ariaPressed: pinned,
          dataAttr: { 'data-action': 'placeholder-pin', 'data-tile-id': tile.tile_id },
          disabled: state.readOnly || state.busyKeys.has(`pin:${tile.tile_id}`),
          onClick: () => handleTogglePin(tile),
        }));
        spread.appendChild(renderButton({
          variant: 'is-danger-quiet is-compact',
          icon: 'trash-2',
          iconSize: 15,
          label: t('journal.window.tiles.placeholder.remove'),
          key: 'journal.window.tiles.placeholder.remove',
          dataAttr: { 'data-action': 'placeholder-remove', 'data-tile-id': tile.tile_id },
          disabled: state.readOnly,
          onClick: () => {
            state.modal = { kind: 'remove', tileId: tile.tile_id, busy: false };
            renderModal();
          },
        }));
        card.appendChild(spread);
      } else if (m.kind === 'add') {
        card.setAttribute('aria-labelledby', 'tiles-add-heading');
        const head = el(doc, 'div', 'tiles-modal-head');
        const h2 = el(doc, 'h2', null, t('journal.window.tiles.add.heading'));
        h2.setAttribute('id', 'tiles-add-heading');
        h2.setAttribute('data-i18n-key', 'journal.window.tiles.add.heading');
        head.appendChild(h2);
        head.appendChild(closeBtn);
        card.appendChild(head);

        const intro = el(doc, 'p', 'tiles-modal-body', t('journal.window.tiles.add.intro'));
        intro.setAttribute('data-i18n-key', 'journal.window.tiles.add.intro');
        card.appendChild(intro);

        const tabBar = el(doc, 'div', 'tiles-tabs');
        tabBar.setAttribute('role', 'tablist');
        tabBar.setAttribute('aria-label', t('journal.window.tiles.add.tabs.aria'));
        [
          ['file', 'journal.window.tiles.add.tab.file'],
          ['address', 'journal.window.tiles.add.tab.address'],
        ].forEach(([tabId, labelKey]) => {
          const tabBtn = el(doc, 'button', 'tiles-tab', t(labelKey));
          tabBtn.setAttribute('type', 'button');
          tabBtn.setAttribute('role', 'tab');
          tabBtn.setAttribute('aria-selected', String(m.tab === tabId));
          tabBtn.setAttribute('data-add-tab', tabId);
          tabBtn.setAttribute('data-i18n-key', labelKey);
          if (m.busy) tabBtn.disabled = true;
          tabBtn.addEventListener('click', () => {
            if (m.busy) return;
            m.tab = tabId;
            m.error = '';
            m.errorCode = '';
            m.duplicateId = null;
            renderModal();
          });
          tabBar.appendChild(tabBtn);
        });
        card.appendChild(tabBar);

        if (m.tab === 'file') {
          const drop = el(doc, 'div', 'tiles-dropzone');
          drop.setAttribute('data-tile-dropzone', '');
          const fileInput = el(doc, 'input');
          fileInput.setAttribute('type', 'file');
          fileInput.setAttribute('id', 'tiles-file-input');
          fileInput.setAttribute('accept', '.tile,.car,application/vnd.ipld.car,application/octet-stream');
          fileInput.setAttribute('hidden', '');
          fileInput.addEventListener('change', () => {
            const chosen = fileInput.files && fileInput.files[0];
            if (!chosen) return;
            m.file = chosen;
            m.duplicateId = null;
            if (Number(chosen.size) > MAX_CAR_UPLOAD_BYTES) {
              m.error = t('journal.window.tiles.add.file.too.large');
              m.errorCode = 'file_too_large';
            } else {
              m.error = '';
              m.errorCode = '';
            }
            renderModal();
          });
          drop.addEventListener('dragover', (event) => {
            event.preventDefault();
            drop.className = 'tiles-dropzone is-over';
          });
          drop.addEventListener('dragleave', () => {
            drop.className = 'tiles-dropzone';
          });
          drop.addEventListener('drop', (event) => {
            event.preventDefault();
            drop.className = 'tiles-dropzone';
            const chosen = event.dataTransfer && event.dataTransfer.files && event.dataTransfer.files[0];
            if (!chosen) return;
            m.file = chosen;
            m.duplicateId = null;
            if (Number(chosen.size) > MAX_CAR_UPLOAD_BYTES) {
              m.error = t('journal.window.tiles.add.file.too.large');
              m.errorCode = 'file_too_large';
            } else {
              m.error = '';
              m.errorCode = '';
            }
            renderModal();
          });
          drop.appendChild(fileInput);
          drop.appendChild(renderButton({
            icon: 'upload',
            label: t('journal.window.tiles.add.file.button'),
            key: 'journal.window.tiles.add.file.button',
            dataAttr: { 'data-action': 'pick-file' },
            disabled: m.busy,
            onClick: () => {
              if (typeof fileInput.click === 'function') fileInput.click();
            },
          }));
          const hintKey = m.file
            ? 'journal.window.tiles.add.file.selected'
            : 'journal.window.tiles.add.file.drop';
          const hintText = m.file
            ? t(hintKey, [['filename', String(m.file.name || '')], ['size', formatBytes(m.file.size)]])
            : t(hintKey);
          const hintEl = el(doc, 'p', 'tiles-dropzone-hint', hintText);
          hintEl.setAttribute('data-i18n-key', hintKey);
          drop.appendChild(hintEl);
          card.appendChild(drop);
        } else {
          const wrap = el(doc, 'div');
          const lbl = el(doc, 'label', 'tiles-field-label', t('journal.window.tiles.add.address.label'));
          lbl.setAttribute('for', 'tiles-at-input');
          lbl.setAttribute('data-i18n-key', 'journal.window.tiles.add.address.label');
          wrap.appendChild(lbl);

          const input = el(doc, 'input', 'tiles-input');
          input.setAttribute('type', 'text');
          input.setAttribute('id', 'tiles-at-input');
          input.setAttribute('placeholder', t('journal.window.tiles.add.address.placeholder'));
          input.setAttribute('autocomplete', 'off');
          input.setAttribute('spellcheck', 'false');
          input.value = m.address || '';
          if (m.busy) input.disabled = true;
          input.addEventListener('input', () => {
            m.address = input.value;
          });
          input.addEventListener('keydown', (event) => {
            if (event.key === 'Enter') {
              event.preventDefault();
              handleSubmitAdd();
            }
          });
          wrap.appendChild(input);

          const help = el(doc, 'p', 'tiles-field-help', t('journal.window.tiles.add.address.helper'));
          help.setAttribute('data-i18n-key', 'journal.window.tiles.add.address.helper');
          wrap.appendChild(help);
          card.appendChild(wrap);
        }

        const checkLbl = el(doc, 'label', 'tiles-check');
        const check = el(doc, 'input');
        check.setAttribute('type', 'checkbox');
        check.setAttribute('id', 'tiles-add-pin');
        check.checked = Boolean(m.pin);
        if (m.busy) check.disabled = true;
        check.addEventListener('change', () => {
          m.pin = Boolean(check.checked);
        });
        checkLbl.appendChild(check);
        const checkSpan = el(doc, 'span', null, t('journal.window.tiles.add.pin.checkbox'));
        checkSpan.setAttribute('data-i18n-key', 'journal.window.tiles.add.pin.checkbox');
        checkLbl.appendChild(checkSpan);
        card.appendChild(checkLbl);

        if (m.error) {
          const errBand = el(doc, 'div', 'tiles-band is-err is-stack');
          errBand.setAttribute('role', 'alert');
          errBand.setAttribute('data-add-error', m.errorCode || 'error');
          const msgWrap = el(doc, 'span');
          msgWrap.appendChild(el(doc, 'strong', null, t('journal.window.tiles.add.error.heading') + ' '));
          msgWrap.appendChild(el(doc, 'span', null, m.error));
          errBand.appendChild(msgWrap);
          if (m.duplicateId) {
            const targetId = m.duplicateId;
            errBand.appendChild(renderButton({
              variant: 'is-compact',
              label: t('journal.window.tiles.add.duplicate.jump'),
              key: 'journal.window.tiles.add.duplicate.jump',
              dataAttr: { 'data-action': 'jump-duplicate', 'data-tile-id': targetId },
              onClick: () => {
                state.modal = null;
                state.highlightId = targetId;
                state.expandedId = targetId;
                render();
                const row = Array.from(root.querySelectorAll('[data-tile-id]')).find(
                  (node) => node.getAttribute('data-tile-id') === targetId,
                );
                if (row && typeof row.scrollIntoView === 'function') {
                  row.scrollIntoView({ behavior: 'smooth', block: 'center' });
                }
              },
            }));
          }
          card.appendChild(errBand);
        }

        const actions = el(doc, 'div', 'tiles-modal-actions');
        const submitKey = m.tab === 'file'
          ? (m.busy ? 'journal.window.tiles.add.file.submitting' : 'journal.window.tiles.add.file.submit')
          : (m.busy ? 'journal.window.tiles.add.address.submitting' : 'journal.window.tiles.add.address.submit');
        actions.appendChild(renderButton({
          variant: 'is-primary',
          label: t(submitKey),
          key: submitKey,
          dataAttr: { 'data-action': 'submit-add' },
          disabled: m.busy,
          onClick: handleSubmitAdd,
        }));
        actions.appendChild(renderButton({
          variant: 'is-quiet',
          label: t('journal.window.tiles.action.cancel'),
          key: 'journal.window.tiles.action.cancel',
          dataAttr: { 'data-action': 'cancel-add' },
          disabled: m.busy,
          onClick: () => {
            state.modal = null;
            renderModal();
          },
        }));
        card.appendChild(actions);
      } else if (m.kind === 'remove') {
        const tile = findInstalled(m.tileId);
        if (!tile) { state.modal = null; return; }
        card.setAttribute('aria-labelledby', 'tiles-rm-heading');
        const head = el(doc, 'div', 'tiles-modal-head');
        const h2 = el(doc, 'h2', null, t('journal.window.tiles.remove.heading'));
        h2.setAttribute('id', 'tiles-rm-heading');
        h2.setAttribute('data-i18n-key', 'journal.window.tiles.remove.heading');
        head.appendChild(h2);
        head.appendChild(closeBtn);
        card.appendChild(head);

        const body = el(doc, 'p', 'tiles-modal-body', t('journal.window.tiles.remove.body', [['name', tileName(tile)]]));
        body.setAttribute('data-i18n-key', 'journal.window.tiles.remove.body');
        card.appendChild(body);

        const actions = el(doc, 'div', 'tiles-modal-actions');
        actions.appendChild(renderButton({
          variant: 'is-danger',
          label: t('journal.window.tiles.remove.confirm'),
          key: 'journal.window.tiles.remove.confirm',
          dataAttr: { 'data-action': 'confirm-remove', 'data-tile-id': tile.tile_id },
          disabled: Boolean(m.busy),
          onClick: () => handleConfirmRemove(tile),
        }));
        actions.appendChild(renderButton({
          label: t('journal.window.tiles.remove.keep'),
          key: 'journal.window.tiles.remove.keep',
          dataAttr: { 'data-action': 'keep-tile' },
          disabled: Boolean(m.busy),
          onClick: () => {
            state.modal = null;
            renderModal();
          },
        }));
        card.appendChild(actions);
      }

      backdrop.appendChild(card);
      modalRoot.appendChild(backdrop);
    }

    function render() {
      while (root.firstChild) {
        root.removeChild(root.firstChild);
      }

      const showSuggested = !state.loading && !state.loadError && state.suggested.length > 0;
      const showInstalled = !state.loading && !state.loadError && state.installed.length > 0;
      const isEmpty = !state.loading && !state.loadError && !showSuggested && !showInstalled && state.offers?.length === 0;

      const head = el(doc, 'header', 'tiles-head');
      const headText = el(doc, 'div');
      const h1 = el(doc, 'h1', null, t('journal.window.tiles.heading'));
      h1.setAttribute('data-i18n-key', 'journal.window.tiles.heading');
      headText.appendChild(h1);
      const lede = el(doc, 'p', 'tiles-lede', t('journal.window.tiles.lede'));
      lede.setAttribute('data-i18n-key', 'journal.window.tiles.lede');
      headText.appendChild(lede);
      head.appendChild(headText);
      head.appendChild(renderButton({
        variant: (!state.loading && !state.loadError && !isEmpty && !showSuggested) ? 'is-primary' : '',
        icon: 'plus',
        label: t('journal.window.tiles.action.add'),
        key: 'journal.window.tiles.action.add',
        dataAttr: { 'data-action': 'open-add' },
        disabled: state.readOnly || state.loading,
        onClick: () => openAddModal('file'),
      }));
      root.appendChild(head);

      if (state.readOnly) {
        const roBand = el(doc, 'div', 'tiles-band');
        roBand.setAttribute('role', 'status');
        roBand.setAttribute('data-tiles-readonly', '');
        const span = el(doc, 'span', null, t('journal.window.tiles.readonly.banner'));
        span.setAttribute('data-i18n-key', 'journal.window.tiles.readonly.banner');
        roBand.appendChild(span);
        root.appendChild(roBand);
      }

      if (state.receipt) {
        const band = el(doc, 'div', 'tiles-band is-' + state.receipt.tone);
        band.setAttribute('role', state.receipt.tone === 'err' ? 'alert' : 'status');
        band.setAttribute('aria-live', 'polite');
        band.setAttribute('data-tiles-receipt', state.receipt.key || state.receipt.tone);
        band.appendChild(el(doc, 'span', null, state.receipt.text));
        if (state.receipt.cleanupPending) {
          const warning = el(doc, 'span', null, t('journal.window.settings.settings.feedback.cleanup.failed'));
          warning.setAttribute('role', 'alert');
          warning.setAttribute('data-tiles-cleanup-warning', 'true');
          band.appendChild(warning);
        }
        const dismissBtn = el(doc, 'button', 'tiles-band-close');
        dismissBtn.setAttribute('type', 'button');
        dismissBtn.setAttribute('aria-label', t('journal.window.tiles.action.close'));
        dismissBtn.appendChild(iconEl(doc, 'x', 16));
        dismissBtn.addEventListener('click', () => {
          state.receipt = null;
          state.cardReceipts.clear();
          render();
        });
        band.appendChild(dismissBtn);
        root.appendChild(band);
      }

      if (state.loading) {
        const loadingEl = el(doc, 'p', 'tiles-loading', t('journal.window.tiles.loading'));
        loadingEl.setAttribute('data-tiles-loading', '');
        loadingEl.setAttribute('data-i18n-key', 'journal.window.tiles.loading');
        root.appendChild(loadingEl);
      } else if (state.loadError) {
        const err = el(doc, 'div', 'tiles-band is-err is-stack');
        err.setAttribute('role', 'alert');
        err.setAttribute('data-tiles-load-error', state.loadError.reasonCode);
        const h = el(doc, 'strong', null, t('journal.window.tiles.load.error.heading'));
        h.setAttribute('data-i18n-key', 'journal.window.tiles.load.error.heading');
        err.appendChild(h);
        err.appendChild(el(doc, 'span', null, state.loadError.message));
        err.appendChild(renderButton({
          icon: 'refresh-cw',
          iconSize: 15,
          label: t('journal.window.tiles.action.retry'),
          key: 'journal.window.tiles.action.retry',
          dataAttr: { 'data-action': 'retry-load' },
          onClick: () => loadList({ initial: true }),
        }));
        root.appendChild(err);
      } else if (isEmpty) {
        renderEmptyState().forEach((node) => root.appendChild(node));
      } else {
        if (showSuggested) root.appendChild(renderSuggestedBand());
        if (showInstalled) root.appendChild(renderInstalledList());
        if (state.offers === null) {
          const error = el(doc, 'div', 'tiles-band is-err');
          error.setAttribute('role', 'alert');
          error.appendChild(el(doc, 'span', null, t('journal.window.tiles.offers.unavailable')));
          error.appendChild(renderButton({
            label: t('journal.window.tiles.action.retry'),
            key: 'journal.window.tiles.action.retry',
            dataAttr: { 'data-action': 'retry-offers' },
            onClick: () => loadList({ initial: true }),
          }));
          root.appendChild(error);
        } else if (state.offers.length) {
          root.appendChild(renderSuggestedBand(true));
        }
      }

      const foot = el(doc, 'p', 'tiles-foot', t('journal.window.tiles.standard.note'));
      foot.setAttribute('data-i18n-key', 'journal.window.tiles.standard.note');
      root.appendChild(foot);

      renderModal();
    }

    ctx.on(updateFileInput, 'change', () => {
      const targetId = state.pendingUpdateFileTileId;
      state.pendingUpdateFileTileId = null;
      const chosen = updateFileInput.files && updateFileInput.files[0];
      const tile = targetId ? findInstalled(targetId) : null;
      if (tile && chosen) {
        handleUploadUpdateFile(tile, chosen);
      }
    });

    ctx.on(doc, 'keydown', (event) => {
      if (event.key === 'Escape' && state.modal && !state.modal.busy) {
        state.modal = null;
        renderModal();
      }
    });

    ctx.on(doc, 'visibilitychange', () => {
      if (!doc.hidden) {
        refreshIfIdle();
      }
    });

    if (typeof global.addEventListener === 'function') {
      ctx.on(global, 'focus', () => {
        refreshIfIdle();
      });
      ctx.on(global, 'pageshow', (event) => {
        if (event && event.persisted) {
          refreshIfIdle();
        }
      });
    }

    if (ctx.signal && typeof ctx.on === 'function') {
      ctx.on(ctx.signal, 'abort', () => {
        state.modal = null;
        while (modalRoot.firstChild) {
          modalRoot.removeChild(modalRoot.firstChild);
        }
      });
    }

    const initialLoad = loadList({ initial: true });
    global.__tilesReady = initialLoad;
  }

  global.__SolTilesTestHooks = {
    validHex,
    contrastInk,
    sanitizeAsciiFilename,
    isMacDesktopBrowser,
    isValidAtUri,
    macDeepLinkFor,
    shortCid,
    formatBytes,
    MAX_CAR_UPLOAD_BYTES,
  };

  if (global.SolViews && typeof global.SolViews.register === 'function') {
    global.SolViews.register('tiles', { mount: mountTiles });
  }
})(typeof window !== 'undefined' ? window : globalThis);
