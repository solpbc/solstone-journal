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
    if (n < 1000) return `${Math.round(n)} B`;
    if (n < 1e6) {
      const kb = n / 1000;
      return `${kb < 10 ? window.JournalI18n.decimal(kb, 1) : Math.round(kb)} KB`;
    }
    if (n < 1e9) {
      return `${window.JournalI18n.decimal(n / 1e6, 1)} MB`;
    }
    return `${window.JournalI18n.decimal(n / 1e9, 1)} GB`;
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

  // The app's side of the window. A web browser has none, and can't open a tile.
  function tileHost() {
    const contract = global.solstoneTileContract || null;
    const host = global[(contract && contract.capability) || 'solstoneJournalHost'];
    return host && typeof host.send === 'function' ? host : null;
  }

  // Native Solstone apps intercept file drops over the whole journal view for
  // general import, so the page's own .tile dropzone can't receive drops there.
  function importDropHost() {
    const contract = global.solstoneImportContract || null;
    if (!contract || !contract.capability || !contract.drop || !contract.pick) return null;
    const host = global[contract.capability];
    if (!host || typeof host.send !== 'function') return null;
    if (host.version !== contract.version) return null;
    if (!Array.isArray(host.types) || !host.types.includes(contract.pick)) return null;
    return { contract, host };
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

  // Answered before the library is written. `store_unavailable` isn't one: it
  // can follow the write itself.
  const REFUSED_WITH_5XX = ['library_quota_exceeded', 'registry_corrupt', 'did_resolution_failed', 'pds_fetch_failed'];
  function isRefusal(error) {
    const status = Number(error && error.status) || 0;
    const reason = (error && error.reasonCode) || '';
    if (status === 405 || status === 413) return true;
    // Access that has ended says nothing about this change.
    if (!reason || status === 401 || status === 403) return false;
    return (status >= 400 && status < 500) || REFUSED_WITH_5XX.includes(reason);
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
      dismissed: [], // offers the owner has put aside
      dismissedOpen: false,
      installed: [],
      expandedId: ctx.place?.expanded || null,
      highlightId: null,
      checkingId: null,
      busyKeys: new Set(),
      receipt: null,
      copiedPrompt: -1,
      modal: ctx.place?.add ? newAdd(ctx.place.add) : null, // null | { kind: 'placeholder', tileId, variant } | { kind: 'add', tab, pin, address, file, busy, error, about, duplicateId } | { kind: 'remove', tileId, busy }
      pendingUpdateFileTileId: null,
      drawn: false, // the library has been read at least once
      doubts: new Map(), // by subject, the changes nothing has settled yet: { shown, receipt, name, text, key }
      readySent: false,
    };

    const updateFileInput = el(doc, 'input');
    updateFileInput.setAttribute('type', 'file');
    updateFileInput.setAttribute('accept', '.tile,.car,application/vnd.ipld.car,application/octet-stream');
    updateFileInput.setAttribute('hidden', '');
    updateFileInput.setAttribute('data-tiles-update-input', '');
    modalRoot.appendChild(updateFileInput);

    // The open row, and how a tile was being added. A file can't be kept, so the owner
    // is asked before a chosen one goes. What is being sent goes on without the page.
    // An address nobody could confirm was sent, so it isn't kept either, and a
    // question about removing a tile ends with the page.
    const adding = () => (state.modal?.kind === 'add' && !state.modal.busy ? state.modal : null);
    ctx.keep({
      save() {
        let m = adding();
        if (m?.tab === 'address' && state.doubts.has(`add:${addIntent(m)}`)) m = null;
        return {
          state: { expanded: state.expandedId, add: m && { tab: m.tab, pin: m.pin, address: m.address } },
          unfinished: Boolean(m?.address.trim()),
        };
      },
      blocks: () => Boolean(adding()?.file),
    });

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

    function isReadOnly(error) {
      return error.status === 405 && error.reasonCode === 'read_only';
    }

    function errorTextFrom(error) {
      if (error && error.explained) return error.serverMessage;
      if (error && error.status === 413) return t('journal.window.tiles.add.file.too.large');
      return t('journal.window.tiles.load.error.fallback');
    }

    function setReceipt(tone, key, args, rawText) {
      state.receipt = {
        tone,
        key: key || '',
        text: rawText !== undefined ? rawText : t(key, args),
      };
    }

    // What went right leaves by itself, as it lies over the page. What went
    // wrong, and what the owner is on, stays.
    function putAwayLater(receipt) {
      ctx.setTimeout(() => {
        if (state.receipt !== receipt || receipt.cleanupPending) return;
        const node = root.querySelector('[data-tiles-receipt-now]');
        if (node && typeof node.matches === 'function' && node.matches(':hover, :focus-within')) {
          putAwayLater(receipt);
          return;
        }
        state.receipt = null;
        if (node && node.parentNode) node.parentNode.removeChild(node);
      }, RECEIPT_MS);
    }

    function setCommittedReceipt(answer, tone, key, args) {
      setReceipt(tone, key, args);
      state.receipt.cleanupPending = answer?.cleanup_pending === true;
    }

    const RECEIPT_MS = 8000;
    let listSeq = 0;
    let inFlightCount = 0;
    let lastListFinishedAt = 0;
    const REFRESH_THROTTLE_MS = 1000;
    const now = () => (typeof ctx.now === 'function' ? ctx.now() : Date.now());

    // Reads the library into the page. Rejects as `ctx.read` does. False when
    // something the owner has open means it isn't drawn. One overtaken by a
    // newer read ends as that one does.
    let newestRead = null;
    function readList(background, returned = false) {
      newestRead = readOnce(background, returned);
      return newestRead;
    }

    async function readOnce(background, returned) {
      const seq = ++listSeq;
      inFlightCount += 1;
      try {
        const body = await ctx.read(API_LIST, { fresh: true });
        if (!alive()) return false;
        if (seq !== listSeq) return newestRead;
        if (!body || !Array.isArray(body.suggested) || !Array.isArray(body.installed)) throw new Error('tiles list');
        if (returned && inUse()) {
          owesRead = true;
          return false;
        }
        if (background && !returned && (state.modal !== null || state.busyKeys.size > 0)) return false;
        owesRead = false;
        state.drawn = true;
        state.loadError = null;
        state.suggested = body.suggested;
        state.offers = body.offers === undefined ? [] : body.offers;
        state.dismissed = body.dismissed_offers || [];
        if (!state.dismissed.length) state.dismissedOpen = false;
        state.installed = body.installed;
        state.authoring = body.authoring === true;
        if (state.expandedId && !findInstalled(state.expandedId)) state.expandedId = null;
        if (state.modal && state.modal.tileId && !findInstalled(state.modal.tileId)) state.modal = null;
        // One that landed after its own check.
        state.doubts.forEach((doubt, subject) => {
          if (!doubt.shown || !doubt.shown(state)) return;
          state.doubts.delete(subject);
          doubt.receipt();
          global.SolWrites.settled(ctx, subject);
        });
        return true;
      } catch (error) {
        if (seq !== listSeq) return newestRead;
        throw error;
      } finally {
        inFlightCount = Math.max(0, inFlightCount - 1);
        if (seq === listSeq) lastListFinishedAt = now();
      }
    }

    // True once the page shows the library as just read.
    async function loadList(options) {
      const background = Boolean(options && options.background);
      if (options && options.initial) {
        state.loading = true;
        state.loadError = null;
        render();
      }
      let fresh = false;
      try {
        fresh = await readList(background, options?.returned);
        if (!fresh) return false;
      } catch (error) {
        if (!alive() || background) return false;
        // No answer says nothing about the library already on the page.
        if (!state.drawn || global.readOutcome(error) !== 'transient') {
          state.loadError = {
            reasonCode: (error && error.reasonCode) || (error && error.status ? 'load_failed' : 'network_error'),
            message: errorTextFrom(error),
          };
        }
      }
      state.loading = false;
      render();
      markReady();
      return fresh;
    }

    // Sends one change and says what became of it: true once the journal
    // holds it. `what` names it for the write helper. `shown` tells whether a
    // library as read shows it, `receipt` says it is done, `failed` says it
    // isn't, with the journal's reason and, if it can't tell, the doubt. `name`
    // is what the owner calls it. `already` tells whether the library shows
    // it once the journal has refused this, where that alone can say so.
    async function change(what, url, options, { shown, already = shown, receipt, failed, name }) {
      // Told by a read alone, or found to be done by an earlier press.
      async function draw(result) {
        if (!alive() || result.state === 'dropped') return false;
        const doubtful = () => {
          const text = global.SolWrites.unsettledText('unconfirmed');
          const doubt = { shown, receipt, name, text, key: result.error?.reasonCode || 'err' };
          state.doubts.set(what.subject, doubt);
          failed(text, result.error, doubt);
          return false;
        };
        if (result.state === 'unconfirmed') return doubtful();
        if (['saved', 'refused'].includes(result.state)) state.doubts.delete(what.subject);
        if (result.state === 'saved') {
          receipt(result.value);
          if (result.value) await loadList();
          notifyBadgesRefresh();
          return true;
        }
        if (result.state === 'refused') {
          if (isReadOnly(result.error)) {
            state.readOnly = true;
            return false;
          }
          // What the owner asked for may already be so, from another window or
          // from a first copy of this change: a browser may send one twice.
          if (already && ['invalid_state', 'tile_not_found', 'duplicate_tile'].includes(result.error.reasonCode)) {
            const fresh = await loadList();
            if (!alive()) return false;
            if (!fresh) return doubtful();
            if (already(state, result.error)) {
              receipt();
              return true;
            }
          }
          failed(errorTextFrom(result.error), result.error);
          return false;
        }
        if (result.state === 'denied') {
          failed(errorTextFrom(result.error), result.error);
          return false;
        }
        failed(global.SolWrites.unsettledText(result.state), result.error);
        return false;
      }

      return draw(await global.SolWrites.settle(ctx, {
        ...what,
        send: () => ctx.read(url, { ...options, noAuthRedirect: true }),
        refused: isRefusal,
        check: shown && (async () => (await readList()) && state),
        shown: shown && ((read) => read !== false && shown(read)),
        late: async (result) => {
          await draw(result);
          if (alive()) render();
        },
      }));
    }

    // A doubt has a band of its own, which stays until that change is settled.
    function failedReceipt(text, error, doubt) {
      if (doubt) {
        doubt.band = true;
        state.receipt = null;
        return;
      }
      setReceipt('err', (error && error.reasonCode) || '', null, text);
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

    // Back in use, after a lock too: the library is read again, once no change is
    // out and no question is open. The add dialog keeps its own fields.
    const inUse = () => state.busyKeys.size > 0
      || (state.modal !== null && (state.modal.kind !== 'add' || state.modal.busy === true));
    let owesRead = false;
    let away = false;
    function readAgain() {
      away = false;
      owesRead = inUse();
      if (alive() && !owesRead) loadList({ background: !state.loading, returned: true });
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

    const JSON_HEADERS = { 'Content-Type': 'application/json' };
    const CAR_HEADERS = { 'Content-Type': 'application/vnd.ipld.car' };
    const installedIn = (list, id) => list.installed.find((tile) => tile.tile_id === id);
    const holding = (list, cid) => list.installed.find((tile) => tile.active && tile.active.manifest_cid === cid);
    const isPinned = (tile) => Boolean(tile && tile.state && tile.state.pinned);

    async function chooseSuggestion(item, isOffer, action, pin) {
      const id = isOffer ? item.id : item.tile_id;
      const pkg = isOffer ? item : item.active;
      const path = isOffer
        ? `/app/tiles/api/offers/${encodeURIComponent(id)}`
        : `/app/tiles/api/tiles/${encodeURIComponent(id)}/${action === 'add' ? 'approve' : 'dismiss'}`;
      const body = { manifest_cid: pkg.manifest_cid };
      if (isOffer) body.action = action;
      if (action === 'add') body.pin = pin;
      const key = `choose:${id}`;
      const pressed = doc.activeElement;
      const position = choiceButtons(isOffer, action).indexOf(pressed);
      const wasOnIt = position >= 0 || pressed?.getAttribute('data-action') === 'undo-dismiss';
      const stillListed = (list) => (isOffer
        ? !Array.isArray(list.offers) || list.offers.some((offer) => offer.id === id)
        : list.suggested.some((tile) => tile.tile_id === id));
      await runBusy(key, async () => {
        const what = { subject: key, kind: 'choose', intent: JSON.stringify(body) };
        await change(what, path, { method: 'POST', headers: JSON_HEADERS, body: what.intent }, {
          shown: (list) => {
            if (action === 'restore') return Array.isArray(list.offers) && stillListed(list);
            const held = holding(list, pkg.manifest_cid);
            return !stillListed(list) && (action === 'add' ? Boolean(held) && (!pin || isPinned(held)) : !held);
          },
          receipt: (answer) => {
            if (action === 'dismiss') {
              setCommittedReceipt(answer, 'calm', isOffer
                ? 'journal.window.tiles.offers.dismissed'
                : 'journal.window.tiles.suggested.receipt.dismissed');
              // An agent's suggestion is gone from the journal once it is dismissed.
              if (isOffer) state.receipt.undo = item;
            } else if (action === 'restore') {
              setReceipt('calm', 'journal.window.tiles.offers.restored', [['name', pkg.name]]);
            } else {
              setReceipt('ok', pin
                ? 'journal.window.tiles.suggested.receipt.added.pinned'
                : 'journal.window.tiles.suggested.receipt.added', [['name', pkg.name]]);
            }
          },
          failed: failedReceipt,
          name: pkg.name,
        });
      });
      if (wasOnIt && alive() && !state.modal && (!doc.activeElement || doc.activeElement === doc.body)) {
        focusAfterChoice(id, isOffer, action, position);
      }
    }

    // The dismiss buttons of the offers or of the agents' suggestions, or those that
    // bring an offer back.
    const choiceButtons = (isOffer, action) => {
      const name = { dismiss: 'dismiss-suggested', restore: 'restore-offer' }[action];
      return Array.from(root.querySelectorAll(`[data-action="${name}"]`))
        .filter((button) => button.hasAttribute(isOffer ? 'data-offer-id' : 'data-tile-id'));
    };

    // The button that was pressed went with its row. The owner goes on from the same
    // place in that list. With nothing left there, or after "undo", it is the tile that
    // came back, or the list a dismissed one is in.
    function focusAfterChoice(id, isOffer, action, position) {
      const left = position < 0 ? [] : choiceButtons(isOffer, action);
      const back = choiceButtons(true, 'dismiss').find((button) => button.getAttribute('data-offer-id') === id);
      const fold = isOffer && root.querySelector('[data-tiles-dismissed-summary]');
      (left[Math.min(position, left.length - 1)] || back || fold || root).focus();
    }

    async function handleTogglePin(tile) {
      const wantPin = !(tile.state && tile.state.pinned);
      const name = tileName(tile);
      const key = `pin:${tile.tile_id}`;
      const what = { subject: key, repeatable: true, intent: String(wantPin) };
      await runBusy(key, () => change(what, `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}/pin`, {
        method: 'PUT', headers: JSON_HEADERS, body: JSON.stringify({ pinned: wantPin }),
      }, {
        shown: (list) => {
          const held = installedIn(list, tile.tile_id);
          return Boolean(held) && Boolean(held.state?.pinned) === wantPin;
        },
        receipt: () => setReceipt('calm', wantPin
          ? 'journal.window.tiles.receipt.pinned'
          : 'journal.window.tiles.receipt.unpinned', [['name', name]]),
        failed: failedReceipt,
        name,
      }));
    }

    async function chooseUpdate(tile, action) {
      const name = tileName(tile);
      const cid = tile.pending.package.manifest_cid;
      const key = `upd-${action}:${tile.tile_id}`;
      const what = { subject: `update:${tile.tile_id}`, kind: 'update', intent: `${action} ${cid}` };
      await runBusy(key, () => change(what, `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}/update/${action}`, {
        method: 'POST', headers: JSON_HEADERS, body: JSON.stringify({ manifest_cid: cid }),
      }, {
        shown: (list) => {
          const held = installedIn(list, tile.tile_id);
          return Boolean(held) && !held.pending && (held.active.manifest_cid === cid) === (action === 'approve');
        },
        receipt: (answer) => (action === 'approve'
          ? setCommittedReceipt(answer, 'ok', 'journal.window.tiles.update.receipt.applied', [['name', name]])
          : setCommittedReceipt(answer, 'calm', 'journal.window.tiles.update.receipt.dismissed', [['name', name]])),
        failed: failedReceipt,
        name,
      }));
    }

    const handleApplyUpdate = (tile) => chooseUpdate(tile, 'approve');
    const handleDismissUpdate = (tile) => chooseUpdate(tile, 'dismiss');

    async function handleCheckUpdate(tile) {
      const name = tileName(tile);
      const key = `upd-check:${tile.tile_id}`;
      const before = tile.pending ? tile.pending.package.manifest_cid : '';
      state.checkingId = tile.tile_id;
      await runBusy(key, async () => {
        try {
          const what = { subject: key, kind: 'check', intent: before };
          await change(what, `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}/update/check`, { method: 'POST' }, {
            // A newer version waiting that wasn't there before. Only the answer
            // itself can say there was nothing newer.
            shown: (list) => {
              const pending = installedIn(list, tile.tile_id)?.pending;
              return Boolean(pending) && pending.package.manifest_cid !== before;
            },
            receipt: (answer) => {
              if (answer && !answer.updated) setReceipt('calm', 'journal.window.tiles.receipt.up.to.date', [['name', name]]);
              else setCommittedReceipt(answer, 'calm', 'journal.window.tiles.receipt.update.found', [['name', name]]);
            },
            failed: failedReceipt,
            name,
          });
        } finally {
          state.checkingId = null;
        }
      });
    }

    const fileIntent = (file) => `${file.name} ${file.size} ${file.lastModified}`;

    async function handleUploadUpdateFile(tile, file) {
      if (!tile || !file) return;
      if (Number(file.size) > MAX_CAR_UPLOAD_BYTES) {
        setReceipt('err', 'journal.window.tiles.add.file.too.large');
        render();
        return;
      }
      const name = tileName(tile);
      const key = `upd-file:${tile.tile_id}`;
      // No `shown`: a waiting version doesn't say whether it is this file.
      const what = { subject: key, kind: 'update-file', intent: fileIntent(file) };
      await runBusy(key, () => change(what, `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}/update/file`, {
        method: 'POST', headers: CAR_HEADERS, body: file,
      }, {
        receipt: (answer) => {
          if (answer && answer.status === 'unchanged') setReceipt('calm', 'journal.window.tiles.receipt.up.to.date', [['name', name]]);
          else setCommittedReceipt(answer, 'calm', 'journal.window.tiles.update.file.loaded', [['name', name]]);
        },
        failed: failedReceipt,
        name,
      }));
    }

    async function handleConfirmRemove(tile) {
      const name = tileName(tile);
      // The owner may have opened another dialog by the time this is settled.
      const closeQuestion = () => {
        if (state.modal && state.modal.kind === 'remove' && state.modal.tileId === tile.tile_id) state.modal = null;
      };
      if (state.modal && state.modal.kind === 'remove') {
        state.modal.busy = true;
        renderModal();
      }
      const key = `remove:${tile.tile_id}`;
      await runBusy(key, async () => {
        const what = { subject: key, kind: 'remove', intent: 'remove' };
        await change(what, `/app/tiles/api/tiles/${encodeURIComponent(tile.tile_id)}`, { method: 'DELETE' }, {
          shown: (list) => !installedIn(list, tile.tile_id),
          receipt: (answer) => {
            closeQuestion();
            if (state.expandedId === tile.tile_id) state.expandedId = null;
            setCommittedReceipt(answer, 'calm', 'journal.window.tiles.remove.receipt', [['name', name]]);
          },
          failed: failedReceipt,
          name,
        });
        closeQuestion();
      });
    }

    // What the add dialog would send as it stands.
    const addIntent = (m) => (m.tab === 'file'
      ? m.file ? `${fileIntent(m.file)} ${Boolean(m.pin)}` : ''
      : JSON.stringify({ uri: String(m.address || '').trim(), pin: Boolean(m.pin) }));

    const fromAddress = (list, uri) => {
      const [, , who, , rkey] = uri.split('/');
      return list.installed.filter(({ origin }) => origin?.kind === 'atproto_record' && origin.rkey === rkey
        && (origin.did === who || String(origin.handle_hint || '').toLowerCase() === who.toLowerCase()));
    };

    async function handleSubmitAdd() {
      const m = state.modal;
      if (!m || m.kind !== 'add' || m.busy) return;
      const intent = addIntent(m);
      const mine = () => state.modal === m && addIntent(m) === intent;
      m.error = '';
      m.errorCode = '';
      m.duplicateId = null;
      const fail = (code, text) => {
        m.busy = false;
        m.error = text;
        m.errorCode = code;
        m.about = intent;
        renderModal();
      };

      const known = new Set(state.installed.concat(state.suggested).map((tile) => tile.tile_id));
      const pin = Boolean(m.pin);
      let url;
      let options;
      let fallbackName;
      let address = '';
      let shown;
      let already;
      let found = null;
      if (m.tab === 'file') {
        if (!m.file) {
          fail('missing_file', t('journal.window.tiles.add.file.missing'));
          return;
        }
        if (Number(m.file.size) > MAX_CAR_UPLOAD_BYTES) {
          fail('file_too_large', t('journal.window.tiles.add.file.too.large'));
          return;
        }
        fallbackName = sanitizeAsciiFilename(m.file.name);
        const headers = { ...CAR_HEADERS };
        if (fallbackName) headers['X-Tile-Filename'] = fallbackName;
        url = pin ? `${API_IMPORT_FILE}?pin=true` : API_IMPORT_FILE;
        options = { method: 'POST', headers, body: m.file };
        // No `shown`: another file can have the same name. Only the journal can
        // say that it holds this one, and under which id.
        already = (list, error) => {
          found = installedIn(list, error?.payload?.meta?.existing_tile_id);
          return Boolean(found) && !known.has(found.tile_id) && (!pin || isPinned(found));
        };
      } else {
        const uri = String(m.address || '').trim();
        if (!isValidAtUri(uri)) {
          fail('invalid_at_uri', t('journal.window.tiles.add.address.invalid'));
          return;
        }
        address = uri;
        fallbackName = uri;
        url = API_IMPORT_ATPROTO;
        options = { method: 'POST', headers: JSON_HEADERS, body: intent };
        // The one this added: not here before, and from the same address. A handle
        // the journal knows by another name leaves it open.
        shown = (list) => {
          found = fromAddress(list, uri).find((tile) => !known.has(tile.tile_id)) || null;
          return Boolean(found) && (!pin || isPinned(found));
        };
      }

      m.busy = true;
      renderModal();
      await change({ subject: `add:${intent}`, kind: 'add', intent }, url, options, {
        shown,
        already,
        receipt: (answer) => {
          // An earlier press can have added it, and this one only found it.
          if (!answer && !found && address) [found = null] = fromAddress(state, address);
          const name = tileName((answer && answer.tile) || answer || found) || fallbackName;
          // The dialog may be gone, or hold the next one the owner is adding.
          if (mine()) state.modal = null;
          else if (state.modal === m && m.about === intent) {
            m.error = '';
            m.errorCode = '';
            const line = modalRoot.querySelector('[data-add-error]');
            if (line) line.parentNode.removeChild(line);
          }
          setReceipt('ok', (answer ? pin : isPinned(found))
            ? 'journal.window.tiles.add.receipt.pinned'
            : 'journal.window.tiles.add.receipt', [['name', name]]);
        },
        name: fallbackName,
        failed: (text, error, doubt) => {
          if (!mine()) {
            failedReceipt(text, error, doubt);
            return;
          }
          const existing = error && error.status === 409 && error.payload && error.payload.meta && error.payload.meta.existing_tile_id;
          if (existing) m.duplicateId = String(existing);
          fail((error && error.reasonCode) || (error && error.status ? 'import_failed' : 'network_error'), text);
        },
      });
      if (!alive()) return;
      m.busy = false;
      if (state.readOnly && state.modal === m) state.modal = null;
      render();
    }

    async function handleOpenTile(tile) {
      if (!tile || state.readOnly) return;
      const contract = global.solstoneTileContract || null;
      const host = tileHost();
      const framed = Boolean(contract && contract.topFrameOnly && global.top && global.self && global.top !== global.self);

      if (!host) return;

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
      const before = state.modal;
      const show = (modal) => {
        if (state.modal === before) state.modal = modal;
      };
      await runBusy(`open:${tile.tile_id}`, async () => {
        try {
          const reply = await Promise.resolve(host.send({
            type: openType,
            id: reqId,
            tileId: tile.tile_id,
          }));
          if (!alive()) return;
          if (reply && reply.id !== undefined && reply.id !== reqId) {
            show({ kind: 'placeholder', tileId: tile.tile_id, variant: 'unavailable' });
            return;
          }
          if (
            reply
            && (reply.type === unsupportedType
              || (reply.type === resultType && reply.status === 'unsupported'))
          ) {
            show({ kind: 'placeholder', tileId: tile.tile_id, variant: 'unsupported' });
            return;
          }
          if (reply && reply.type === resultType && reply.status === 'opened') {
            show(null);
            setReceipt('ok', 'journal.window.tiles.receipt.opened', [['name', tileName(tile)]]);
            return;
          }
          if (reply && reply.type === resultType && reply.status === 'unavailable') {
            const variant = reply.reason === 'journal_offline' ? 'offline' : 'unavailable';
            show({ kind: 'placeholder', tileId: tile.tile_id, variant });
            return;
          }
          show({ kind: 'placeholder', tileId: tile.tile_id, variant: 'unavailable' });
        } catch (err) {
          if (!alive()) return;
          const isTypeErr = err instanceof TypeError || (err && err.name === 'TypeError');
          show({
            kind: 'placeholder',
            tileId: tile.tile_id,
            variant: isTypeErr ? 'unsupported' : 'unavailable',
          });
        }
      });
    }

    function newAdd({ tab, pin = false, address = '' }) {
      return {
        kind: 'add',
        tab: tab === 'address' ? 'address' : 'file',
        pin,
        address,
        file: null,
        busy: false,
        error: '',
        errorCode: '',
        duplicateId: null,
      };
    }

    function openAddModal(tab) {
      if (state.readOnly) return;
      state.modal = newAdd({ tab });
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

    // In a browser on a Mac, the app can be asked to open the tile.
    function renderMacOpenLink(tile) {
      if (tileHost() || !isMacDesktopBrowser(global.navigator)) return null;
      const href = macDeepLinkFor(tile.tile_id);
      if (!href) return null;
      // Intentionally omits data-solstone-outside because external-navigation
      // only admits http: and https: URLs.
      const link = el(doc, 'a', 'tiles-btn is-compact');
      link.setAttribute('href', href);
      link.setAttribute('data-mac-open-link', href);
      link.setAttribute('data-i18n-key', 'journal.window.tiles.placeholder.browser.open.mac');
      link.appendChild(iconEl(doc, 'arrow-up-right', 16));
      link.appendChild(el(doc, 'span', null, t('journal.window.tiles.placeholder.browser.open.mac')));
      return link;
    }

    function renderButton(opts) {
      const btn = el(doc, 'button', 'tiles-btn' + (opts.variant ? ' ' + opts.variant : ''));
      btn.setAttribute('type', 'button');
      if (opts.dataAttr) {
        Object.keys(opts.dataAttr).forEach((k) => btn.setAttribute(k, opts.dataAttr[k]));
        if (opts.dataAttr['data-action']) btn.setAttribute('data-place-part', opts.dataAttr['data-action']);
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

      const drawRow = (tile, dismissed) => {
        const id = isOffer ? tile.id : tile.tile_id;
        const idAttr = isOffer ? 'data-offer-id' : 'data-tile-id';
        const pkg = isOffer ? tile : tile.active;
        const item = el(doc, 'article', 'tiles-suggested-item');
        item.setAttribute(idAttr, id);
        item.setAttribute('data-place', id);
        item.setAttribute('data-tile-state', dismissed ? 'dismissed' : isOffer ? 'offer' : 'suggested');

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
        item.appendChild(actions);
        if (dismissed) {
          actions.appendChild(renderButton({
            variant: 'is-compact',
            label: t('journal.window.tiles.offers.action.restore'),
            key: 'journal.window.tiles.offers.action.restore',
            ariaLabel: t('journal.window.tiles.offers.action.restore.named', [['name', pkg.name]]),
            dataAttr: { 'data-action': 'restore-offer', [idAttr]: id },
            disabled: busy,
            onClick: () => chooseSuggestion(tile, isOffer, 'restore'),
          }));
          return item;
        }
        actions.appendChild(renderButton({
          variant: 'is-primary is-compact is-grow',
          label: t('journal.window.tiles.suggested.action.add'),
          key: 'journal.window.tiles.suggested.action.add',
          ariaLabel: t('journal.window.tiles.suggested.action.add.named', [['name', pkg.name]]),
          dataAttr: { 'data-action': 'approve', [idAttr]: id },
          disabled: busy,
          onClick: () => chooseSuggestion(tile, isOffer, 'add', false),
        }));
        actions.appendChild(renderButton({
          variant: 'is-compact',
          label: t('journal.window.tiles.suggested.action.add.pin'),
          key: 'journal.window.tiles.suggested.action.add.pin',
          ariaLabel: t('journal.window.tiles.suggested.action.add.pin.named', [['name', pkg.name]]),
          dataAttr: { 'data-action': 'approve-pin', [idAttr]: id },
          disabled: busy,
          onClick: () => chooseSuggestion(tile, isOffer, 'add', true),
        }));
        actions.appendChild(renderButton({
          variant: 'is-quiet is-compact',
          label: t('journal.window.tiles.suggested.action.dismiss'),
          key: 'journal.window.tiles.suggested.action.dismiss',
          ariaLabel: t('journal.window.tiles.suggested.action.dismiss.named', [['name', pkg.name]]),
          dataAttr: { 'data-action': 'dismiss-suggested', [idAttr]: id },
          disabled: busy,
          onClick: () => chooseSuggestion(tile, isOffer, 'dismiss'),
        }));
        return item;
      };

      if (items.length) {
        const note = el(doc, 'p', 'tiles-section-note', t(noteKey));
        note.setAttribute('data-i18n-key', noteKey);
        sec.appendChild(note);
        const list = el(doc, 'div', 'tiles-suggested-list');
        items.forEach((tile) => list.appendChild(drawRow(tile, false)));
        sec.appendChild(list);
      }
      if (isOffer && state.dismissed.length) {
        const fold = el(doc, 'details', 'tiles-fold');
        fold.setAttribute('data-tiles-dismissed', '');
        if (state.dismissedOpen) fold.setAttribute('open', '');
        fold.addEventListener('toggle', () => { state.dismissedOpen = fold.open; });
        const summary = el(doc, 'summary', null, t('journal.window.tiles.offers.dismissed.heading'));
        summary.setAttribute('data-i18n-key', 'journal.window.tiles.offers.dismissed.heading');
        summary.setAttribute('data-tiles-dismissed-summary', '');
        fold.appendChild(summary);
        const list = el(doc, 'div', 'tiles-suggested-list');
        state.dismissed.forEach((tile) => list.appendChild(drawRow(tile, true)));
        fold.appendChild(list);
        sec.appendChild(fold);
      }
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
        row.setAttribute('data-place', tile.tile_id);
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
        if (tileHost()) {
          actions.appendChild(renderButton({
            variant: 'is-compact is-grow',
            label: t('journal.window.tiles.action.open'),
            key: 'journal.window.tiles.action.open',
            dataAttr: { 'data-action': 'open', 'data-tile-id': tile.tile_id },
            disabled: state.readOnly || state.busyKeys.has(`open:${tile.tile_id}`),
            onClick: () => handleOpenTile(tile),
          }));
        }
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
            || state.busyKeys.has(`upd-approve:${tile.tile_id}`)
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
          const macLink = renderMacOpenLink(tile);
          if (macLink) dLeft.appendChild(macLink);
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

    let drawnModal = null;
    function renderModal() {
      // Preserve the hidden file update input inside modalRoot.
      while (modalRoot.firstChild) {
        modalRoot.removeChild(modalRoot.firstChild);
      }
      modalRoot.appendChild(updateFileInput);

      const m = state.modal;
      drawnModal = m;
      if (owesRead && !inUse()) readAgain();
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
        const variant = m.variant;
        card.setAttribute('data-placeholder-variant', variant);
        card.setAttribute('aria-labelledby', 'tiles-ph-heading');

        let headKey = 'journal.window.tiles.placeholder.unavailable.heading';
        let headArgs = [['name', tileName(tile)]];
        let bodyKey = 'journal.window.tiles.placeholder.unavailable.body';
        let bodyArgs = [];
        if (variant === 'unsupported') {
          headKey = 'journal.window.tiles.placeholder.unsupported.heading';
          headArgs = [];
          bodyKey = 'journal.window.tiles.placeholder.unsupported.body';
          bodyArgs = [['name', tileName(tile)]];
        } else if (variant === 'offline') {
          bodyKey = 'journal.window.tiles.placeholder.offline.body';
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

        if (variant === 'unavailable' || variant === 'offline') {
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
            m.dropBlocked = false;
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
            if (!chosen || m.busy) return;
            m.file = chosen;
            m.dropBlocked = false;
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
            if (!chosen || m.busy) return;
            m.file = chosen;
            m.dropBlocked = false;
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
          if (!m.file && !importDropHost()) {
            const dropEl = el(doc, 'p', 'tiles-dropzone-hint tiles-dropzone-drop', t('journal.window.tiles.add.file.drop'));
            dropEl.setAttribute('data-i18n-key', 'journal.window.tiles.add.file.drop');
            drop.appendChild(dropEl);
          }
          const hintKey = m.file
            ? 'journal.window.tiles.add.file.selected'
            : 'journal.window.tiles.add.file.limits';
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

        if (m.dropBlocked && !m.file && !m.error) {
          const dropBand = el(doc, 'div', 'tiles-band');
          dropBand.setAttribute('role', 'status');
          dropBand.setAttribute('data-add-drop-blocked', 'true');
          const msg = el(doc, 'span', null, t('journal.window.tiles.add.file.missing'));
          msg.setAttribute('data-i18n-key', 'journal.window.tiles.add.file.missing');
          dropBand.appendChild(msg);
          card.appendChild(dropBand);
        }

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

    function closeButton(onClose) {
      const button = el(doc, 'button', 'tiles-band-close');
      button.setAttribute('type', 'button');
      button.setAttribute('aria-label', t('journal.window.tiles.action.close'));
      button.appendChild(iconEl(doc, 'x', 16));
      button.addEventListener('click', () => {
        onClose();
        render();
      });
      return button;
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
      const h1 = el(doc, 'h1', 'page-title', t('journal.window.tiles.heading'));
      h1.setAttribute('data-i18n-key', 'journal.window.tiles.heading');
      headText.appendChild(h1);
      const ledeKey = tileHost() ? 'journal.window.tiles.lede' : 'journal.window.tiles.lede.browser';
      const lede = el(doc, 'p', 'tiles-lede', t(ledeKey));
      lede.setAttribute('data-i18n-key', ledeKey);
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

      // At the bottom of the window, over the page: a message among the tiles
      // would push them down, and put another one's button under the finger.
      const notices = el(doc, 'div', 'tiles-notices');

      if (state.receipt) {
        const band = el(doc, 'div', 'tiles-band is-' + state.receipt.tone);
        band.setAttribute('role', state.receipt.tone === 'err' ? 'alert' : 'status');
        band.setAttribute('aria-live', 'polite');
        band.setAttribute('data-tiles-receipt', state.receipt.key || state.receipt.tone);
        band.setAttribute('data-tiles-receipt-now', '');
        // Its time starts when it can first be read: the list is read before that.
        if (state.receipt.tone !== 'err' && !state.receipt.shown) {
          state.receipt.shown = true;
          putAwayLater(state.receipt);
        }
        const words = el(doc, 'span');
        words.appendChild(el(doc, 'span', null, state.receipt.text));
        if (state.receipt.cleanupPending) {
          const warning = el(doc, 'span', 'tiles-band-warning', t('journal.window.settings.settings.feedback.cleanup.failed'));
          warning.setAttribute('role', 'alert');
          warning.setAttribute('data-tiles-cleanup-warning', 'true');
          words.appendChild(warning);
        }
        band.appendChild(words);
        const { undo } = state.receipt;
        if (undo) {
          band.appendChild(renderButton({
            variant: 'is-compact',
            label: t('journal.window.home.action.undo'),
            key: 'journal.window.home.action.undo',
            dataAttr: { 'data-action': 'undo-dismiss', 'data-offer-id': undo.id },
            disabled: state.readOnly || state.busyKeys.has(`choose:${undo.id}`),
            onClick: () => chooseSuggestion(undo, true, 'restore'),
          }));
        }
        band.appendChild(closeButton(() => {
          state.receipt = null;
        }));
        notices.appendChild(band);
      }

      state.doubts.forEach((doubt) => {
        if (!doubt.band) return;
        const band = el(doc, 'div', 'tiles-band is-err');
        band.setAttribute('role', 'alert');
        band.setAttribute('data-tiles-receipt', doubt.key);
        const words = el(doc, 'span');
        if (doubt.name) words.appendChild(el(doc, 'strong', null, doubt.name + ' '));
        words.appendChild(el(doc, 'span', null, doubt.text));
        band.appendChild(words);
        band.appendChild(closeButton(() => {
          doubt.band = false;
        }));
        notices.appendChild(band);
      });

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
      } else {
        if (isEmpty) renderEmptyState().forEach((node) => root.appendChild(node));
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
        } else if (state.offers.length || state.dismissed.length) {
          root.appendChild(renderSuggestedBand(true));
        }
      }

      const foot = el(doc, 'p', 'tiles-foot', t('journal.window.tiles.standard.note'));
      foot.setAttribute('data-i18n-key', 'journal.window.tiles.standard.note');
      root.appendChild(foot);
      if (notices.firstChild) root.appendChild(notices);

      // What is being typed or chosen stays in its own fields. Every change to
      // the add dialog draws it itself.
      if (state.modal && state.modal.kind === 'add' && state.modal === drawnModal) return;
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

    ctx.onReturn(readAgain);
    ctx.on(doc, 'visibilitychange', () => {
      if (doc.hidden) away = true;
    });

    if (typeof global.addEventListener === 'function') {
      const dropEvent = global.solstoneImportContract && global.solstoneImportContract.drop;
      if (dropEvent) {
        ctx.on(global, dropEvent, (event) => {
          if (!event || event.defaultPrevented) return;
          if (global.solDashboardLock?.covered === true || doc.documentElement?.hasAttribute?.('data-dashboard-covered')) return;
          if (!state.modal || state.modal.kind !== 'add') return;
          if (typeof event.preventDefault === 'function') event.preventDefault();
          if (state.modal.busy) return;
          if (state.modal.tab !== 'file') state.modal.tab = 'file';
          if (!state.modal.file) {
            state.modal.dropBlocked = true;
            state.modal.error = '';
            state.modal.errorCode = '';
            state.modal.duplicateId = null;
          }
          renderModal();
          const pickBtn = modalRoot.querySelector('[data-action="pick-file"]');
          if (pickBtn && typeof pickBtn.focus === 'function') pickBtn.focus();
        });
      }
      // From another window beside this one. The return reads by itself.
      ctx.on(global, 'focus', () => {
        if (!away) refreshIfIdle();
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
    global.SolViews.register('tiles', {
      needs: async (_route, read) => { await read(API_LIST); },
      mount: mountTiles,
    });
  }
})(typeof window !== 'undefined' ? window : globalThis);
