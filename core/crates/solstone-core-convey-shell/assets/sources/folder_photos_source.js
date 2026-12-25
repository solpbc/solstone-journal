// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// `/app/sources/folders/{folder_id}?device_cid=...` detail view on the shared
// selective-sync frame (`SolSelectiveSync`). Handles ready-to-set-up, metadata
// scan, before-anything-syncs interpretation + range + originals choice,
// bringing-in progress, steady state + widen range + settings, pause/resume,
// turn off, needs-attention, orthogonal recognized-export notice, and the
// reviewable photos card.

(function (global) {
  'use strict';

  const SOURCES_HREF = '/app/sources/';
  const HEALTH_HREF = '/app/health/';
  const ITEMS_PHOTOS_HREF = '/app/items/?kind=photos';
  const POLL_MS = 2000;
  const REVIEW_PAGE_SIZE = 25;

  const REASON_SPECS = [
    ['undated', 'journal.window.sources.folders.photos.reason.undated'],
    ['uncertain', 'journal.window.sources.folders.photos.reason.uncertain'],
    ['rejected', 'journal.window.sources.folders.photos.reason.rejected'],
    ['near_duplicates', 'journal.window.sources.folders.photos.reason.near.duplicates'],
    ['videos', 'journal.window.sources.folders.photos.reason.videos'],
    ['saved_and_shared', 'journal.window.sources.folders.photos.reason.saved.shared'],
    ['busy_moments', 'journal.window.sources.folders.photos.reason.busy.moments'],
    ['screenshots', 'journal.window.sources.folders.photos.reason.screenshots'],
    ['noise', 'journal.window.sources.folders.photos.reason.noise'],
  ];

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function cardinal(n) {
    const val = Math.max(0, Math.trunc(Number(n) || 0));
    return typeof global.JournalI18n.cardinalQuantity === 'function'
      ? global.JournalI18n.cardinalQuantity(val)
      : val;
  }

  function parseQuery(search) {
    const out = {};
    const raw = String(search || '').replace(/^\?/, '');
    if (!raw) return out;
    const pairs = raw.split('&');
    for (let i = 0; i < pairs.length; i += 1) {
      if (!pairs[i]) continue;
      const idx = pairs[i].indexOf('=');
      const rawKey = idx >= 0 ? pairs[i].slice(0, idx) : pairs[i];
      const rawVal = idx >= 0 ? pairs[i].slice(idx + 1) : '';
      let key = rawKey;
      let val = rawVal;
      try { key = decodeURIComponent(rawKey.replace(/\+/g, ' ')); } catch (_) {}
      try { val = decodeURIComponent(rawVal.replace(/\+/g, ' ')); } catch (_) {}
      out[key] = val;
    }
    return out;
  }

  function parseRouteFolderId(pathname) {
    const match = /^\/app\/sources\/folders\/([^/]+)\/?$/.exec(String(pathname || ''));
    if (!match) return '';
    try {
      return decodeURIComponent(match[1]);
    } catch (_) {
      return match[1];
    }
  }

  function dashboardOf(snap) {
    return (snap && snap.dashboard && typeof snap.dashboard === 'object') ? snap.dashboard : {};
  }

  function resolvedDeviceCid(snap, queryCid) {
    const fromCol = snap && snap.collection && typeof snap.collection.device_cid === 'string'
      ? snap.collection.device_cid.trim()
      : '';
    if (fromCol) return fromCol;
    return String(queryCid || '').trim();
  }

  function resolvedDeviceLabel(snap, queryCid) {
    const dash = dashboardOf(snap);
    if (typeof dash.device_label === 'string' && dash.device_label.trim()) {
      return dash.device_label.trim();
    }
    const cid = resolvedDeviceCid(snap, queryCid);
    const devs = snap && Array.isArray(snap.device_attention) ? snap.device_attention : [];
    for (let i = 0; i < devs.length; i += 1) {
      const name = devs[i] && typeof devs[i].name === 'string' ? devs[i].name.trim() : '';
      if (name && name !== cid) return name;
    }
    return '';
  }

  function deviceIsOffline(snap) {
    const devs = snap && Array.isArray(snap.device_attention) ? snap.device_attention : [];
    return devs.length > 0 && devs.every((d) => d && d.connected === false);
  }

  function reviewableCountsOf(snap) {
    const dash = dashboardOf(snap);
    if (dash.reviewable_counts && typeof dash.reviewable_counts === 'object') {
      return {
        undated: Math.max(0, Number(dash.reviewable_counts.undated || 0)),
        uncertain: Math.max(0, Number(dash.reviewable_counts.uncertain || 0)),
        left_out: Math.max(0, Number(dash.reviewable_counts.left_out || 0)),
      };
    }
    const counts = (snap && snap.counts) || {};
    const reasons = counts.left_out_reasons || {};
    return {
      undated: Math.max(0, Number(reasons.undated || 0)),
      uncertain: Math.max(0, Number(reasons.uncertain || 0)),
      left_out: Math.max(0, Number(counts.left_out || 0)),
    };
  }

  function leftOutRows(counts) {
    const reasons = (counts && counts.left_out_reasons) || {};
    const out = [];
    REASON_SPECS.forEach((spec) => {
      const count = Number(reasons[spec[0]] || 0);
      if (count > 0) {
        out.push({ key: spec[0], label: t(spec[1]), count: count });
      }
    });
    return out;
  }

  function attentionCopy(snap, deviceLabel) {
    const code = String((snap && snap.attention && snap.attention.code) || (snap && snap.substate) || '').trim();
    let baseKey = 'journal.window.sources.folders.photos.attn.generic';
    if (code === 'grant_lost') baseKey = 'journal.window.sources.folders.photos.attn.grant.lost';
    else if (code === 'volume_offline') baseKey = 'journal.window.sources.folders.photos.attn.volume.offline';
    else if (code === 'access_limited') baseKey = 'journal.window.sources.folders.photos.attn.access.limited';
    else if (code === 'folder_missing') baseKey = 'journal.window.sources.folders.photos.attn.folder.missing';
    return deviceLabel
      ? t(baseKey, [['device', deviceLabel]])
      : t(baseKey + '.nodevice');
  }

  function availabilityParts(avail, frame) {
    if (!avail || typeof avail !== 'object') return [];
    const parts = [];
    const pushSimple = (val, key) => {
      const n = Math.max(0, Number(val || 0));
      if (n > 0) parts.push(t(key, [['count', frame.formatCount(n)]]));
    };
    pushSimple(avail.cloud_only, 'journal.window.sources.folders.photos.avail.cloud.only');
    pushSimple(avail.offline_referenced, 'journal.window.sources.folders.photos.avail.offline');
    pushSimple(avail.unavailable, 'journal.window.sources.folders.photos.avail.unavailable');
    pushSimple(avail.cloud_waiting, 'journal.window.sources.folders.photos.avail.cloud.waiting');
    const unsup = Math.max(0, Number(avail.unsupported_original || 0));
    if (unsup > 0) {
      parts.push(t('journal.window.sources.folders.photos.avail.unsupported.original', [
        ['quantity', cardinal(unsup)],
        ['count', frame.formatCount(unsup)],
      ]));
    }
    return parts;
  }

  function reviewMetaLine(cand, timeZone, frame) {
    const parts = [];
    if (cand && cand.captured_at) {
      const formatted = frame.formatFullDate(cand.captured_at, timeZone);
      if (formatted) parts.push(formatted);
    } else {
      parts.push(t('journal.window.sources.folders.photos.review.meta.nodate'));
    }
    if (cand && cand.owner_marked === true) {
      parts.push(t('journal.window.sources.folders.photos.review.meta.marked'));
    }
    const av = String((cand && cand.availability) || '').trim();
    if (av === 'cloud_only') {
      parts.push(t('journal.window.sources.folders.photos.review.meta.cloud.only'));
    } else if (av === 'offline_referenced') {
      parts.push(t('journal.window.sources.folders.photos.review.meta.offline'));
    } else if (av === 'unavailable') {
      parts.push(t('journal.window.sources.folders.photos.review.meta.unavailable'));
    }
    return parts.join('\u00a0\u00b7 ');
  }

  function mount(ctx, root, frame, routeInfo) {
    const doc = global.document;
    const ended = () => !!ctx.disposed;
    const nowFn = typeof ctx.now === 'function' ? ctx.now : () => Date.now();
    const timeZone = ctx.timeZone || Intl.DateTimeFormat().resolvedOptions().timeZone;
    const ownPath = (ctx.route && ctx.route.pathname) || (global.location && global.location.pathname) || '';

    function readRouteFromWindow(initialMatched) {
      const livePath = (global.location && global.location.pathname) || ownPath;
      const folderId = (initialMatched && initialMatched.folderId) || parseRouteFolderId(livePath);
      const query = parseQuery(global.location && global.location.search);
      return {
        pathname: livePath,
        folderId: folderId,
        deviceCid: String(query.device_cid || '').trim(),
        action: String(query.action || '').trim().toLowerCase(),
      };
    }

    function createCollectionState(route) {
      return {
        folderId: route.folderId,
        routeDeviceCid: route.deviceCid,
        deviceCid: route.deviceCid,
        initialAction: route.action,
        actionHandled: false,
        snap: null,
        disabled: false,
        ambiguous: false,
        loadFailed: false,
        busy: false,
        updatingInterpretation: false,
        interpGen: 0,
        errorMsg: '',
        errorTone: 'err',
        originalsSaved: false,
        // Choose form state
        selectedInterpretation: 'mixed',
        selectedRange: '1y',
        chooseKeepOriginals: false,
        // Widen inline chooser state
        widenOpen: false,
        widenRange: 'all',
        // Reviewable photos state
        reviewTab: '',
        reviewItems: [],
        reviewVisibleCount: REVIEW_PAGE_SIZE,
        reviewLoadedTab: '',
        reviewLoading: false,
        reviewFailed: false,
        reviewCollapsedOpen: false,
        reviewFeedback: '',
        reviewBusyId: '',
        reviewReloadDeferred: false,
        // Request generation, polling, folds & modal
        reqGen: 0,
        reviewReqGen: 0,
        behind: false,
        stopPoll: null,
        lastSnapKey: '',
        paintDeferred: false,
        activeModal: null,
        openFolds: new Set(),
      };
    }

    function draftStorageKey(s) {
      return 'solstone.folderPhotos.chooseDraft.' + String(s.deviceCid || s.routeDeviceCid || '') + '.' + String(s.folderId || '');
    }
    function readChooseDraft(s) {
      try {
        const storage = global.sessionStorage;
        if (!storage || typeof storage.getItem !== 'function') return null;
        const raw = storage.getItem(draftStorageKey(s));
        if (!raw) return null;
        const parsed = JSON.parse(raw);
        if (!parsed || typeof parsed !== 'object') return null;
        const range = typeof parsed.range === 'string' && frame.RANGE_ORDER.indexOf(parsed.range) !== -1
          ? parsed.range
          : null;
        const keepOriginals = typeof parsed.keepOriginals === 'boolean' ? parsed.keepOriginals : null;
        return range === null && keepOriginals === null ? null : { range, keepOriginals };
      } catch (_) {
        return null;
      }
    }
    function saveChooseDraft(s) {
      try {
        const storage = global.sessionStorage;
        if (!storage || typeof storage.setItem !== 'function') return;
        storage.setItem(draftStorageKey(s), JSON.stringify({
          range: s.selectedRange,
          keepOriginals: Boolean(s.chooseKeepOriginals),
        }));
      } catch (_) {}
    }
    function clearChooseDraft(s) {
      try {
        const storage = global.sessionStorage;
        if (!storage || typeof storage.removeItem !== 'function') return;
        storage.removeItem(draftStorageKey(s));
      } catch (_) {}
    }

    let reported = '';
    let state = createCollectionState(readRouteFromWindow(routeInfo));

    // Two of these can be of one folder: the owner can leave it and come back.
    const folderKey = (s) => (s.deviceCid || s.routeDeviceCid) + '/' + s.folderId;

    function reportReady(kind) {
      // Content after a first load that failed: the view hasn't failed any more.
      if ((reported && reported !== 'error') || reported === kind || typeof ctx.ready !== 'function') return;
      reported = kind;
      ctx.ready(kind);
    }

    function clearPoll() {
      if (state.stopPoll) state.stopPoll();
      state.stopPoll = null;
    }

    function closeModal() {
      if (state.activeModal) {
        state.activeModal.close(false);
        state.activeModal = null;
      }
    }

    function flushDeferredPaint() {
      if (state.paintDeferred && !state.activeModal) {
        state.paintDeferred = false;
        paint();
      }
    }

    function repaint() {
      if (state.activeModal) state.paintDeferred = true;
      else paint();
    }

    function schedulePollIfNeeded() {
      const sub = state.snap && state.snap.substate;
      if (ended() || (sub !== 'scanning' && sub !== 'bringing_in')) clearPoll();
      else state.stopPoll ||= frame.pollWith(ctx, () => fetchStatus(true), POLL_MS);
    }

    function statusUrl(s) {
      const base = '/app/sources/api/folders/' + encodeURIComponent(s.folderId) + '/photos/status';
      return s.deviceCid ? base + '?device_cid=' + encodeURIComponent(s.deviceCid) : base;
    }

    function configureUrl(s) {
      return '/app/sources/api/folders/' + encodeURIComponent(s.folderId) + '/photos/configure';
    }

    function reviewUrl(s, bucket) {
      const base = '/app/sources/api/folders/' + encodeURIComponent(s.folderId) + '/photos/review';
      const params = [];
      const cid = resolvedDeviceCid(s.snap, s.deviceCid);
      if (cid) params.push('device_cid=' + encodeURIComponent(cid));
      if (bucket) params.push('bucket=' + encodeURIComponent(bucket));
      return params.length > 0 ? base + '?' + params.join('&') : base;
    }

    const readFresh = (url) => ctx.read(url, { fresh: true });
    // What is there right before a change goes. It is answered also when the
    // owner has left, so that the press ends in words.
    const readNow = (url) => global.SolWrites.page().read(url, { fresh: true, scope: 'shell' });

    const isDisabled = (error) => error.status === 404 && error.reasonCode === 'folder_photos_disabled';

    function enterDisabledState() {
      clearPoll();
      closeModal();
      clearChooseDraft(state);
      state.disabled = true;
      state.ambiguous = false;
      state.snap = null;
      state.lastSnapKey = '';
      state.loadFailed = false;
      state.errorMsg = '';
      paint();
      reportReady('empty');
    }

    function enterAmbiguousState() {
      clearPoll();
      closeModal();
      state.ambiguous = true;
      state.disabled = false;
      state.snap = null;
      state.lastSnapKey = '';
      state.loadFailed = false;
      state.errorMsg = '';
      paint();
      reportReady('error');
    }

    function reviewTabsFor(snap) {
      const rc = reviewableCountsOf(snap);
      const tabs = [];
      if (rc.undated > 0) {
        tabs.push({
          bucket: 'undated',
          label: t('journal.window.sources.folders.photos.review.tab.undated', [['count', frame.formatCount(rc.undated)]]),
          count: rc.undated,
        });
      }
      if (rc.uncertain > 0) {
        tabs.push({
          bucket: 'uncertain',
          label: t('journal.window.sources.folders.photos.review.tab.uncertain', [['count', frame.formatCount(rc.uncertain)]]),
          count: rc.uncertain,
        });
      }
      if (rc.left_out > 0) {
        tabs.push({
          bucket: 'left_out',
          label: t('journal.window.sources.folders.photos.review.tab.all', [['count', frame.formatCount(rc.left_out)]]),
          count: rc.left_out,
        });
      }
      return tabs;
    }

    function shouldShowReviewCard(snap) {
      if (!snap || snap.state === 'off') return false;
      if (snap.state === 'ready_to_set_up') return false;
      if (snap.substate === 'scanning' || snap.substate === 'scan_paused') return false;
      const rc = reviewableCountsOf(snap);
      return rc.undated > 0 || rc.uncertain > 0 || rc.left_out > 0;
    }

    function reviewCardStartsCollapsed(snap) {
      const rc = reviewableCountsOf(snap);
      return rc.undated === 0 && rc.uncertain === 0 && rc.left_out > 0;
    }

    async function fetchReview(bucket, resetLimit) {
      const s = state;
      if (!bucket || !s.snap) return;
      const gen = ++s.reviewReqGen;
      s.reviewLoading = true;
      s.reviewFailed = false;
      if (s.reviewLoadedTab !== bucket) s.reviewItems = [];
      if (resetLimit) s.reviewVisibleCount = REVIEW_PAGE_SIZE;
      repaint();
      const body = await readFresh(reviewUrl(s, bucket)).catch(() => null);
      if (ended() || state !== s || gen !== s.reviewReqGen) return;
      s.reviewLoading = false;
      if (body && Array.isArray(body.candidates)) {
        s.reviewItems = body.candidates;
        s.reviewLoadedTab = bucket;
      } else {
        s.reviewFailed = true;
      }
      repaint();
    }

    function syncReviewState(snap, forceReload) {
      if (!shouldShowReviewCard(snap)) {
        state.reviewItems = [];
        state.reviewLoadedTab = '';
        state.reviewTab = '';
        return;
      }
      const tabs = reviewTabsFor(snap);
      if (tabs.length === 0) return;
      const valid = tabs.some((tb) => tb.bucket === state.reviewTab);
      if (!valid) {
        state.reviewTab = tabs[0].bucket;
        state.reviewLoadedTab = '';
        state.reviewVisibleCount = REVIEW_PAGE_SIZE;
      }
      const collapsed = reviewCardStartsCollapsed(snap) && !state.reviewCollapsedOpen;
      if (!collapsed && (forceReload || state.reviewLoadedTab !== state.reviewTab)) {
        fetchReview(state.reviewTab, false);
      }
    }

    function applyStatus(snap, opts) {
      const fromPoll = Boolean(opts && opts.fromPoll);
      const prevSub = state.snap ? state.snap.substate : null;
      const prevRev = state.snap ? state.snap.selection_revision : null;
      const nextKey = JSON.stringify(snap);
      const changed = nextKey !== state.lastSnapKey || state.loadFailed || state.disabled || state.ambiguous;
      state.lastSnapKey = nextKey;
      const dash = dashboardOf(snap);
      state.snap = snap;
      state.disabled = false;
      state.ambiguous = false;
      state.loadFailed = false;
      if (snap && snap.collection && snap.collection.device_cid && !state.deviceCid) {
        state.deviceCid = snap.collection.device_cid;
      }
      if (snap && snap.substate === 'choose' && prevSub !== 'choose') {
        const draft = readChooseDraft(state);
        state.selectedInterpretation = snap.interpretation || 'mixed';
        state.selectedRange = (draft && draft.range) || (dash.has_legacy_folder_activity ? 'none' : '1y');
        state.chooseKeepOriginals = draft && draft.keepOriginals !== null
          ? draft.keepOriginals
          : Boolean(snap.keep_originals);
        state.widenOpen = false;
      } else if (snap && snap.substate === 'choose' && snap.interpretation && !state.updatingInterpretation) {
        state.selectedInterpretation = snap.interpretation;
      } else if (snap && snap.substate !== 'choose') {
        clearChooseDraft(state);
      }
      if (snap && (snap.state === 'off' || snap.substate === 'scanning' || snap.substate === 'scan_paused')) {
        state.widenOpen = false;
      }
      let focusChooseRange = false;
      if (!state.actionHandled && state.initialAction === 'history' && snap) {
        if (snap.substate === 'choose') {
          state.actionHandled = true;
          focusChooseRange = true;
        } else if ((snap.state === 'on' || snap.state === 'paused') && frame.hasUncoveredWidenRange(snap.history_estimates)) {
          state.actionHandled = true;
          state.widenOpen = true;
          state.widenRange = frame.firstUncoveredRange(snap.history_estimates);
        }
      }
      if (!fromPoll || changed) repaint();
      schedulePollIfNeeded();
      const revChanged = Boolean(opts && opts.forceReviewReload)
        || (snap && snap.selection_revision !== prevRev);
      if (!state.activeModal) {
        state.reviewReloadDeferred = false;
        syncReviewState(snap, revChanged);
      } else if (revChanged) {
        state.reviewReloadDeferred = true;
      }
      if (focusChooseRange && !state.activeModal) {
        const rangeInput = root.querySelector('input[name="folder-photos-range"]:checked')
          || root.querySelector('input[name="folder-photos-range"]');
        if (rangeInput && typeof rangeInput.focus === 'function') rangeInput.focus();
      }
    }

    async function fetchStatus(fromPoll) {
      const s = state;
      if (!s.folderId) {
        enterAmbiguousState();
        return;
      }
      if (fromPoll && (s.busy || s.updatingInterpretation)) return;
      const gen = s.reqGen + 1;
      try {
        await readStatus(s, { forceReviewReload: !fromPoll, fromPoll });
      } catch (error) {
        if (ended() || state !== s || gen !== s.reqGen || s.disabled) return;
        if (error.status === 400) {
          enterAmbiguousState();
          return;
        }
        // It says nothing about what is already on the page.
        if (s.snap) {
          schedulePollIfNeeded();
          return;
        }
        s.loadFailed = true;
        paint();
        reportReady('error');
      }
    }

    // Reads a folder's status, and draws it if that folder is on the page and
    // nothing newer is. Rejects as `ctx.read` does.
    async function readStatus(s, opts) {
      const gen = ++s.reqGen;
      const newest = () => !ended() && state === s && gen === s.reqGen;
      let snap;
      try {
        snap = await readFresh(statusUrl(s));
      } catch (error) {
        if (isDisabled(error) && newest()) enterDisabledState();
        throw error;
      }
      if (!snap || typeof snap.state !== 'string') throw new Error('folder photos status');
      if (!newest()) return snap;
      applyStatus(snap, opts);
      reportReady('content');
      changesOf(s).seen(snap);
      return snap;
    }

    // What the page has of the folder that `s` is of.
    const onPage = (s) => (folderKey(s) === folderKey(state) ? state : s);

    const changesByFolder = new Map();
    function changesOf(s) {
      const key = folderKey(s);
      if (!changesByFolder.has(key)) {
        changesByFolder.set(key, frame.sourceChanges(ctx, {
          readSaved: () => readStatus(onPage(s), { fromPoll: true }),
          words(error) {
            if (error.status === 405) return t('journal.window.sources.folders.photos.error.readonly');
            if (error.status === 409) return t('journal.window.sources.folders.photos.error.restore');
            return error.status === 400 || error.reasonCode === 'owner_required'
              ? t('journal.window.sources.folders.photos.error.action')
              : '';
          },
        }));
      }
      return changesByFolder.get(key);
    }

    // A reply that something newer had overtaken wasn't drawn: read what is
    // saved by now, once no other change is out.
    function catchUp(s) {
      if (state !== s || !s.behind || s.busy || s.updatingInterpretation) return;
      s.behind = false;
      fetchStatus(true);
    }

    // Sends one change of the folder that is on the page. `done` is what else
    // to draw once it is made, `ends` lets go of a control of its own.
    async function configure(payload, {
      setting, live = false, keepSavedReceipt = false, close = null, ends = () => {}, done = () => {}, ...rest
    }) {
      const s = state;
      const name = (s.snap && s.snap.display_name) || s.folderId;
      const where = global.location.pathname + global.location.search;
      const gen = ++s.reqGen;
      const body = Object.assign({}, payload);
      const cid = resolvedDeviceCid(s.snap, s.deviceCid);
      if (cid) body.device_cid = cid;

      if (live) {
        s.interpGen = gen;
        s.updatingInterpretation = true;
      } else {
        s.busy = true;
      }
      s.errorMsg = '';
      if (!keepSavedReceipt) s.originalsSaved = false;
      if (!close) paint();

      await changesOf(s).send({
        subject: 'folder photos ' + folderKey(s) + ' ' + setting,
        url: configureUrl(s),
        body,
        refused: [400, 405, 'journal_write_failed', 'folder_photos_disabled'],
        ends() {
          if (!live) s.busy = false;
          else if (s.interpGen === gen) s.updatingInterpretation = false;
          ends();
          if (!close) return;
          close(false);
          if (s.activeModal && s.activeModal.close === close) s.activeModal = null;
        },
        saved(answer, { newest, stands, read }) {
          if (typeof frame.notifyBadgesRefresh === 'function') frame.notifyBadgesRefresh();
          const now = onPage(s);
          if (now !== state) return;
          if (newest) now.errorMsg = '';
          if (now === s && stands) done();
          if (read) {
            repaint();
          } else if (answer === now.snap || (now === s && gen === s.reqGen && typeof answer.state === 'string')) {
            applyStatus(answer, { forceReviewReload: true });
          } else {
            now.behind = true;
            repaint();
            catchUp(now);
          }
        },
        failed(text, error, how) {
          const now = onPage(s);
          if (now !== state) {
            global.AppServices.notifications.show({ icon: 'triangle-alert', title: text, message: name, action: where });
            return;
          }
          if (error && isDisabled(error)) {
            enterDisabledState();
            return;
          }
          now.errorTone = how === 'refused' && (error.status === 405 || error.status === 409) ? 'warn' : 'err';
          now.errorMsg = text;
          now.lastSnapKey = '';
          if (live && !now.updatingInterpretation) {
            now.selectedInterpretation = (now.snap && now.snap.interpretation) || 'mixed';
          }
          repaint();
          schedulePollIfNeeded();
        },
        ...rest,
      });
      catchUp(s);
    }

    // ---- User Actions ----

    function selectChooseInterpretation(nextKind) {
      if (state.busy) return;
      if (nextKind === state.selectedInterpretation && state.snap && state.snap.interpretation === nextKind) {
        return;
      }
      state.selectedInterpretation = nextKind;
      configure({ interpretation: nextKind }, {
        setting: 'interpretation',
        repeatable: true,
        live: true,
        shown: (snap) => snap.interpretation === nextKind,
      });
    }

    function submitChoose() {
      if (state.busy || state.updatingInterpretation) return;
      const s = state;
      const range = s.selectedRange;
      const keep = s.chooseKeepOriginals;
      const kind = s.selectedInterpretation;
      configure({ interpretation: kind, keep_originals: keep, range }, {
        setting: 'range',
        kind: 'folder-choose',
        shown: (snap) => snap.substate !== 'choose'
          && dashboardOf(snap).chosen_range === range
          && snap.interpretation === kind
          && Boolean(snap.keep_originals) === keep,
        done() {
          clearChooseDraft(s);
          s.reviewFeedback = '';
        },
      });
    }

    function submitWiden() {
      if (state.busy) return;
      const s = state;
      const range = s.widenRange;
      configure({ widen_range: range }, {
        setting: 'range',
        kind: 'folder-widen',
        shown: dashboardOf(s.snap).chosen_range === range ? undefined : (snap) => dashboardOf(snap).chosen_range === range,
        done() {
          if (s.widenRange === range) s.widenOpen = false;
        },
      });
    }

    function togglePause(paused) {
      if (state.busy) return;
      configure({ paused }, {
        setting: 'paused',
        repeatable: true,
        shown: (snap) => (snap.state === 'paused') === paused,
      });
    }

    function toggleKeepOriginalsSteady(checked) {
      if (state.busy) return;
      const s = state;
      configure({ keep_originals: checked }, {
        setting: 'originals',
        repeatable: true,
        keepSavedReceipt: true,
        shown: (snap) => Boolean(snap.keep_originals) === checked,
        done() { s.originalsSaved = true; },
      });
    }

    function askChangeInterpretationSteady(nextKind) {
      const s = state;
      if (!s.snap || s.snap.interpretation === nextKind || s.busy) return;
      closeModal();
      const dev = resolvedDeviceLabel(s.snap, s.deviceCid);
      const bodyText = nextKind === 'personal_photo_collection'
        ? (dev
          ? t('journal.window.sources.folders.photos.kind.modal.to.personal', [['device', dev]])
          : t('journal.window.sources.folders.photos.kind.modal.to.personal.nodevice'))
        : t('journal.window.sources.folders.photos.kind.modal.to.mixed');
      const modal = frame.openConfirmModal(doc, ctx, root, {
        id: 'change-folder-kind',
        title: t('journal.window.sources.folders.photos.kind.modal.title'),
        body: bodyText,
        cancelLabel: t('journal.window.sources.folders.photos.kind.modal.cancel'),
        confirmLabel: t('journal.window.sources.folders.photos.kind.modal.confirm'),
        danger: false,
        onCancel: () => {
          if (ended() || state !== s) return;
          if (s.activeModal === modal) s.activeModal = null;
          const reloadReview = s.reviewReloadDeferred;
          s.reviewReloadDeferred = false;
          s.paintDeferred = false;
          paint();
          if (s.snap) syncReviewState(s.snap, reloadReview);
        },
        onConfirm: async (close) => {
          if (ended() || state !== s) {
            close(false);
            return;
          }
          await configure({ interpretation: nextKind }, {
            setting: 'interpretation',
            repeatable: true,
            close,
            shown: (snap) => snap.interpretation === nextKind,
          });
        },
      });
      s.activeModal = modal;
    }

    function askTurnOff() {
      const s = state;
      if (s.busy) return;
      closeModal();
      const dash = dashboardOf(s.snap);
      const dev = resolvedDeviceLabel(s.snap, s.deviceCid);
      const bodyNodes = [
        frame.text(doc, 'p', null, t('journal.window.sources.folders.photos.turnoff.modal.body.one')),
        frame.text(doc, 'p', null, t('journal.window.sources.folders.photos.turnoff.modal.body.two')),
      ];
      if (dash.is_mixed_file_folder === true) {
        bodyNodes.push(frame.text(doc, 'p', null, t('journal.window.sources.folders.photos.turnoff.modal.body.mixed')));
      }
      bodyNodes.push(frame.text(
        doc,
        'p',
        null,
        dev
          ? t('journal.window.sources.folders.photos.turnoff.modal.body.reenable', [['device', dev]])
          : t('journal.window.sources.folders.photos.turnoff.modal.body.reenable.nodevice'),
      ));
      const modal = frame.openConfirmModal(doc, ctx, root, {
        id: 'turn-off-folder-photos',
        title: t('journal.window.sources.folders.photos.turnoff.modal.title'),
        bodyNodes: bodyNodes,
        cancelLabel: t('journal.window.sources.folders.photos.turnoff.modal.cancel'),
        confirmLabel: t('journal.window.sources.folders.photos.action.turn.off'),
        danger: true,
        onCancel: () => {
          if (ended() || state !== s) return;
          if (s.activeModal === modal) s.activeModal = null;
          const reloadReview = s.reviewReloadDeferred;
          s.reviewReloadDeferred = false;
          flushDeferredPaint();
          if (s.snap) syncReviewState(s.snap, reloadReview);
        },
        onConfirm: async (close) => {
          if (ended() || state !== s) {
            close(false);
            return;
          }
          await configure({ turn_off: true }, {
            setting: 'on',
            kind: 'folder-turn-off',
            close,
            shown: (snap) => snap.state === 'off' || snap.state === 'ready_to_set_up',
            done() {
              s.widenOpen = false;
              s.reviewFeedback = '';
            },
          });
        },
      });
      s.activeModal = modal;
    }

    // The photos left out when a status was read, for an earlier press as well.
    const leftOutBy = new WeakMap();

    async function includeReviewCandidate(candId) {
      const s = state;
      if (!candId || s.busy || s.reviewBusyId) return;
      s.reviewBusyId = candId;
      s.reviewFeedback = '';
      const curState = s.snap && s.snap.state;
      const curSub = s.snap && s.snap.substate;
      // It leaves this list when it is added, and also when the folder no longer
      // has it or is turned off. The photos an owner added are counted.
      const look = async (review, status) => {
        const [{ candidates }, snap] = await Promise.all([review, status]);
        leftOutBy.set(snap, candidates);
        return snap;
      };
      const listed = (snap) => leftOutBy.get(snap).some((one) => one.candidate_id === candId);
      const added = (snap) => Number((dashboardOf(snap).extra_kept_by_range || {}).none || 0);
      await configure({ keep_candidate_ids: [candId] }, {
        setting: 'photo ' + candId,
        kind: 'folder-photo-keep',
        first: () => look(readNow(reviewUrl(s, 'left_out')), readNow(statusUrl(s))),
        check: () => look(readFresh(reviewUrl(s, 'left_out')), readStatus(s, { fromPoll: true })),
        shown: (now, before) => !listed(now) && added(now) > added(before),
        ends() {
          if (s.reviewBusyId === candId) s.reviewBusyId = '';
        },
        done() {
          s.reviewItems = s.reviewItems.filter((one) => one.candidate_id !== candId);
          if (curSub === 'choose') {
            s.reviewFeedback = t('journal.window.sources.folders.photos.review.included.choose');
          } else if (curState === 'paused') {
            s.reviewFeedback = t('journal.window.sources.folders.photos.review.included.paused');
          } else {
            s.reviewFeedback = t('journal.window.sources.folders.photos.review.included.active');
          }
        },
      });
    }

    // ---- Shared Sub-Renderers ----

    function renderRecognizedExportNotice(snap) {
      const exp = snap && snap.recognized_export;
      if (!exp || typeof exp !== 'object') return null;
      const kind = String(exp.kind || '').toLowerCase();
      const msgKey = kind.indexOf('takeout') !== -1
        ? 'journal.window.sources.folders.photos.export.takeout'
        : 'journal.window.sources.folders.photos.export.generic';
      const box = frame.renderNotice(doc, { text: t(msgKey) });
      box.setAttribute('data-recognized-export', String(exp.kind || 'export'));
      return box;
    }

    function renderEstimateSection(est, opts) {
      const isNone = opts.isNone === true;
      const isDelta = opts.isDelta === true;
      const heading = isDelta
        ? t('journal.window.sources.selective.estimate.delta.heading')
        : t('journal.window.sources.selective.estimate.heading');

      let units;
      let segSubText;
      const photosN = isNone ? 0 : (isDelta ? Number(est.delta_photos || 0) : Number(est.photos || 0));
      if (isNone) {
        units = [
          t('journal.window.sources.folders.photos.estimate.zero.photos'),
          t('journal.window.sources.folders.photos.estimate.zero.days'),
          t('journal.window.sources.folders.photos.estimate.zero.thoughts'),
        ];
        segSubText = t('journal.window.sources.folders.photos.estimate.zero.segments');
      } else {
        const segsN = isDelta ? Number(est.delta_segments || 0) : Number(est.segments || 0);
        const daysN = isDelta ? Number(est.delta_days || 0) : Number(est.days || 0);
        const thoughtsN = isDelta ? Number(est.delta_thoughts || 0) : Number(est.thoughts || 0);
        units = [
          t(
            isDelta
              ? 'journal.window.sources.folders.photos.estimate.more.photos'
              : 'journal.window.sources.folders.photos.estimate.photos',
            [['quantity', cardinal(photosN)], ['count', frame.formatCount(photosN)]],
          ),
          t(
            isDelta
              ? 'journal.window.sources.selective.estimate.more.days'
              : 'journal.window.sources.selective.estimate.days',
            [['quantity', cardinal(daysN)], ['count', frame.formatCount(daysN)]],
          ),
          t(
            'journal.window.sources.selective.estimate.thoughts',
            [['quantity', cardinal(thoughtsN)], ['count', frame.formatCount(thoughtsN)]],
          ),
        ];
        segSubText = t(
          isDelta
            ? 'journal.window.sources.selective.estimate.new.segments'
            : 'journal.window.sources.selective.estimate.segments',
          [['quantity', cardinal(segsN)], ['count', frame.formatCount(segsN)]],
        );
      }

      const glossNodes = [];
      if (isDelta) {
        glossNodes.push(frame.text(doc, 'span', null, t('journal.window.sources.folders.photos.widen.estimate.gloss')));
      } else {
        glossNodes.push(frame.text(doc, 'span', null, t('journal.window.sources.folders.photos.estimate.gloss.one')));
        if (!isNone && photosN > 0) {
          glossNodes.push(frame.text(doc, 'span', null, t('journal.window.sources.folders.photos.estimate.gloss.two')));
        }
      }

      const band = frame.renderEstimateBand(doc, {
        heading: heading,
        isZero: false,
        units: units,
        glossNodes: glossNodes,
      });
      const firstBox = band.querySelector('.ss-est-unit');
      if (firstBox && segSubText) {
        firstBox.appendChild(frame.text(doc, 'span', 'fp-est-sub', segSubText, { 'data-estimate-segments': 'true' }));
      }
      if (opts.thinkingReady === false) {
        band.appendChild(frame.renderNotice(doc, {
          text: t('journal.window.sources.folders.photos.estimate.no.thinking'),
        }));
      }
      return band;
    }

    function renderLeftOutSection(counts) {
      const total = Number((counts && counts.left_out) || 0);
      if (total <= 0) return null;
      return frame.renderLeftOutDisclosure(doc, {
        foldId: 'left-out',
        open: state.openFolds.has('left-out'),
        onToggle: (isOpen) => {
          if (isOpen) state.openFolds.add('left-out');
          else state.openFolds.delete('left-out');
        },
        summary: t('journal.window.sources.folders.photos.leftout.summary', [
          ['quantity', cardinal(total)],
          ['count', frame.formatCount(total)],
        ]),
        items: leftOutRows(counts),
        note: t('journal.window.sources.folders.photos.leftout.note'),
      });
    }

    function renderFactsSection(snap) {
      const dash = dashboardOf(snap);
      const counts = snap.counts || {};
      const dev = resolvedDeviceLabel(snap, state.deviceCid);
      const rows = [];

      const inJournal = Math.max(0, Number(counts.in_journal || 0));
      rows.push({
        key: 'in_journal',
        label: t('journal.window.sources.folders.photos.fact.in.journal'),
        value: t('journal.window.sources.folders.photos.estimate.photos', [
          ['quantity', cardinal(inJournal)],
          ['count', frame.formatCount(inJournal)],
        ]),
      });

      const selected = Math.max(0, Number(counts.selected || 0));
      if (selected > 0 || dash.chosen_range) {
        rows.push({
          key: 'chosen',
          label: t('journal.window.sources.folders.photos.fact.chosen'),
          value: t('journal.window.sources.folders.photos.estimate.photos', [
            ['quantity', cardinal(selected)],
            ['count', frame.formatCount(selected)],
          ]),
        });
      }

      if (dash.chosen_range) {
        let rangeVal;
        if (dash.chosen_range === 'none') {
          rangeVal = t('journal.window.sources.folders.photos.fact.range.today');
        } else if (dash.range_start_at) {
          const startStr = frame.formatFullDate(dash.range_start_at, timeZone);
          rangeVal = startStr
            ? t('journal.window.sources.folders.photos.fact.range.since', [['start', startStr]])
            : frame.rangeLabel(dash.chosen_range);
        } else {
          rangeVal = frame.rangeLabel(dash.chosen_range);
        }
        rows.push({
          key: 'range',
          label: t('journal.window.sources.folders.photos.fact.range'),
          value: rangeVal,
        });
      }

      if (dev) {
        rows.push({
          key: 'device',
          label: t('journal.window.sources.folders.photos.fact.device'),
          value: dev,
        });
      }

      const nowMs = nowFn();
      const addedMs = frame.parseIsoMs(dash.last_upload_at);
      if (addedMs !== null) {
        rows.push({
          key: 'last_added',
          label: t('journal.window.sources.folders.photos.fact.last.added'),
          value: frame.relativeTime(addedMs, nowMs, timeZone),
        });
      }
      const checkedMs = frame.parseIsoMs(dash.last_scan_at);
      if (checkedMs !== null) {
        rows.push({
          key: 'last_checked',
          label: t('journal.window.sources.folders.photos.fact.last.checked'),
          value: frame.relativeTime(checkedMs, nowMs, timeZone),
        });
      }

      const originals = Math.max(0, Number(counts.selected_originals || 0));
      if (originals > 0) {
        rows.push({
          key: 'originals',
          label: t('journal.window.sources.folders.photos.fact.originals'),
          value: t('journal.window.sources.folders.photos.fact.originals.value', [
            ['quantity', cardinal(originals)],
            ['count', frame.formatCount(originals)],
          ]),
        });
      }

      const dups = Math.max(0, Number(dash.duplicates_matched || 0));
      if (dups > 0) {
        rows.push({
          key: 'duplicates',
          label: t('journal.window.sources.folders.photos.fact.duplicates'),
          value: t('journal.window.sources.folders.photos.fact.duplicates.value', [
            ['quantity', cardinal(dups)],
            ['count', frame.formatCount(dups)],
          ]),
          sub: t('journal.window.sources.folders.photos.fact.duplicates.sub'),
        });
      }

      const av = dash.availability_breakdown || {};
      const avSum = Math.max(0, Number(av.cloud_only || 0))
        + Math.max(0, Number(av.offline_referenced || 0))
        + Math.max(0, Number(av.unavailable || 0))
        + Math.max(0, Number(av.cloud_waiting || 0))
        + Math.max(0, Number(av.unsupported_original || 0));
      const unavailTotal = Math.max(Math.max(0, Number(counts.unavailable || 0)), avSum);
      if (unavailTotal > 0) {
        const parts = availabilityParts(av, frame);
        rows.push({
          key: 'unavailable',
          label: t('journal.window.sources.folders.photos.fact.unavailable'),
          value: t('journal.window.sources.folders.photos.fact.unavailable.value', [
            ['quantity', cardinal(unavailTotal)],
            ['count', frame.formatCount(unavailTotal)],
          ]),
          sub: parts.length > 0 ? parts.join('\u00a0\u00b7 ') : '',
        });
      }

      const trashed = Math.max(0, Number(counts.moved_to_trash_by_owner || 0));
      if (trashed > 0) {
        rows.push({
          key: 'trashed',
          label: t('journal.window.sources.folders.photos.fact.trashed'),
          value: t('journal.window.sources.folders.photos.fact.trashed.value', [
            ['quantity', cardinal(trashed)],
            ['count', frame.formatCount(trashed)],
          ]),
        });
      }

      return frame.renderFactsList(doc, rows);
    }

    function renderKindSelector(opts) {
      const fieldset = frame.el(doc, 'fieldset', 'fp-kind-fieldset');
      fieldset.appendChild(frame.text(doc, 'legend', null, opts.heading));
      if (opts.intro) {
        fieldset.appendChild(frame.text(doc, 'p', 'ss-detail-lede', opts.intro));
      }
      const list = frame.el(doc, 'div', 'ss-choice-list');
      const items = [
        {
          value: 'mixed',
          title: t('journal.window.sources.folders.photos.kind.mixed.title'),
          desc: t('journal.window.sources.folders.photos.kind.mixed.desc'),
        },
        {
          value: 'personal_photo_collection',
          title: t('journal.window.sources.folders.photos.kind.personal.title'),
          desc: t('journal.window.sources.folders.photos.kind.personal.desc'),
        },
      ];
      items.forEach((opt) => {
        const selected = opts.selected === opt.value;
        const label = frame.el(doc, 'label', selected ? 'ss-choice-row sel' : 'ss-choice-row', {
          'data-kind-option': opt.value,
        });
        const left = frame.el(doc, 'span', 'ss-choice-row-l');
        const input = frame.el(doc, 'input', null, {
          type: 'radio',
          name: opts.name,
          value: opt.value,
        });
        input.checked = selected;
        if (selected) input.setAttribute('checked', 'checked');
        if (opts.disabled) {
          input.disabled = true;
          input.setAttribute('disabled', 'disabled');
        }
        input.addEventListener('change', () => {
          if (!opts.disabled && typeof opts.onChange === 'function') opts.onChange(opt.value);
        });
        left.appendChild(input);
        const copy = frame.el(doc, 'span', null);
        copy.appendChild(frame.text(doc, 'span', 'ss-choice-row-t', opt.title));
        copy.appendChild(frame.text(doc, 'span', 'ss-choice-row-d', opt.desc));
        left.appendChild(copy);
        label.appendChild(left);
        list.appendChild(label);
      });
      fieldset.appendChild(list);
      if (opts.updating) {
        fieldset.appendChild(frame.text(doc, 'p', 'fp-updating', t('journal.window.sources.folders.photos.kind.updating'), {
          role: 'status',
          'aria-live': 'polite',
        }));
      }
      return fieldset;
    }

    function renderWidenPanel(snap) {
      const dash = dashboardOf(snap);
      const estimates = snap.history_estimates || {};
      const sec = frame.el(doc, 'div', 'ss-widen-panel', { 'data-widen-panel': 'true' });

      const options = frame.WIDEN_ORDER.map((key) => {
        const est = estimates[key] || {};
        const covered = est.covered === true;
        const earliest = key === 'all' && est.earliest_date
          ? frame.formatMonthYear(est.earliest_date, timeZone)
          : '';
        let rightPrimary;
        let rightSub = '';
        if (covered) {
          const totalN = Number(est.photos || 0);
          rightPrimary = t('journal.window.sources.folders.photos.range.count', [
            ['quantity', cardinal(totalN)],
            ['count', frame.formatCount(totalN)],
          ]);
          rightSub = t('journal.window.sources.selective.range.already.brought.in');
        } else {
          const delta = Number(est.delta_photos || 0);
          rightPrimary = t('journal.window.sources.folders.photos.widen.delta', [
            ['quantity', cardinal(delta)],
            ['count', frame.formatCount(delta)],
          ]);
          rightSub = t('journal.window.sources.folders.photos.widen.total', [
            ['count', frame.formatCount(est.photos || 0)],
          ]);
        }
        return {
          value: key,
          label: frame.rangeLabel(key),
          subLabel: earliest ? t('journal.window.sources.selective.range.all.since', [['month', earliest]]) : '',
          covered: covered,
          disabled: covered,
          rightPrimary: rightPrimary,
          rightDelta: !covered,
          rightSub: rightSub,
        };
      });

      sec.appendChild(frame.renderRangeChooser(doc, {
        heading: t('journal.window.sources.folders.photos.widen.heading'),
        intro: t('journal.window.sources.folders.photos.widen.intro'),
        name: 'folder-photos-widen-range',
        selected: state.widenRange,
        options: options,
        onChange: (val) => {
          state.widenRange = val;
          paint();
        },
      }));

      const chosenEst = estimates[state.widenRange] || {};
      sec.appendChild(renderEstimateSection(chosenEst, {
        isNone: false,
        isDelta: true,
        thinkingReady: dash.thinking_ready,
      }));

      const deltaN = Number(chosenEst.delta_photos || 0);
      const actRow = frame.el(doc, 'div', 'ss-act-row');
      const confirmLabel = deltaN > 0
        ? t('journal.window.sources.folders.photos.widen.confirm', [
          ['quantity', cardinal(deltaN)],
          ['count', frame.formatCount(deltaN)],
        ])
        : t('journal.window.sources.folders.photos.action.widen');
      const confirmBtn = frame.text(doc, 'button', 'ss-btn pri', confirmLabel, {
        type: 'button',
        'data-action': 'widen-confirm',
      });
      if (state.busy || chosenEst.covered) {
        confirmBtn.disabled = true;
        confirmBtn.setAttribute('disabled', 'disabled');
      }
      confirmBtn.addEventListener('click', submitWiden);
      actRow.appendChild(confirmBtn);

      const cancelBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.cancel'), {
        type: 'button',
        'data-action': 'widen-cancel',
      });
      cancelBtn.addEventListener('click', () => {
        state.widenOpen = false;
        paint();
      });
      actRow.appendChild(cancelBtn);
      sec.appendChild(actRow);
      return sec;
    }

    function renderPrefsPanel(snap) {
      const panel = frame.el(doc, 'section', 'ss-prefs-panel', { 'data-folder-prefs': 'true' });
      panel.appendChild(frame.text(doc, 'h2', 'fp-prefs-heading', t('journal.window.sources.folders.photos.prefs.heading')));

      const kindWrap = frame.el(doc, 'div', 'fp-kind-inline');
      kindWrap.appendChild(renderKindSelector({
        heading: t('journal.window.sources.folders.photos.kind.heading'),
        intro: t('journal.window.sources.folders.photos.kind.intro'),
        name: 'folder-photos-kind-steady',
        selected: snap.interpretation || 'mixed',
        disabled: state.busy,
        updating: false,
        onChange: askChangeInterpretationSteady,
      }));
      panel.appendChild(kindWrap);

      const toggleRow = frame.el(doc, 'div', 'ss-toggle-row');
      const label = frame.el(doc, 'label', 'ss-toggle-label');
      const checkbox = frame.el(doc, 'input', 'ss-checkbox', {
        type: 'checkbox',
        'data-keep-originals': 'steady',
      });
      const keepOrig = Boolean(snap.keep_originals);
      checkbox.checked = keepOrig;
      if (keepOrig) checkbox.setAttribute('checked', 'checked');
      if (state.busy) {
        checkbox.disabled = true;
        checkbox.setAttribute('disabled', 'disabled');
      }
      checkbox.addEventListener('change', () => {
        toggleKeepOriginalsSteady(Boolean(checkbox.checked));
      });
      label.appendChild(checkbox);
      const copy = frame.el(doc, 'span', 'ss-toggle-copy');
      copy.appendChild(frame.text(doc, 'span', 'ss-toggle-title', t('journal.window.sources.folders.photos.originals.steady.label')));
      copy.appendChild(frame.text(doc, 'span', 'ss-toggle-desc', t('journal.window.sources.folders.photos.originals.steady.desc')));
      label.appendChild(copy);
      toggleRow.appendChild(label);
      if (state.originalsSaved) {
        toggleRow.appendChild(frame.text(doc, 'p', 'ss-toggle-saved', t('journal.window.sources.folders.photos.originals.saved'), {
          role: 'status',
          'aria-live': 'polite',
        }));
      }
      panel.appendChild(toggleRow);
      return panel;
    }

    function renderReviewInner(snap, tabs) {
      const box = frame.el(doc, 'div', 'fp-review-body');
      if (state.reviewFeedback) {
        box.appendChild(frame.renderNotice(doc, { tone: 'ok', text: state.reviewFeedback }));
      }
      if (tabs.length > 1) {
        const tablist = frame.el(doc, 'div', 'fp-tablist', {
          role: 'tablist',
          'aria-label': t('journal.window.sources.folders.photos.review.tablist.label'),
        });
        tabs.forEach((tab, idx) => {
          const active = tab.bucket === state.reviewTab;
          const btn = frame.text(doc, 'button', 'fp-tab', tab.label, {
            type: 'button',
            role: 'tab',
            'aria-selected': active ? 'true' : 'false',
            tabindex: active ? '0' : '-1',
            'data-review-tab': tab.bucket,
          });
          btn.addEventListener('click', () => {
            if (state.reviewTab === tab.bucket) return;
            state.reviewTab = tab.bucket;
            state.reviewFeedback = '';
            fetchReview(tab.bucket, true);
          });
          btn.addEventListener('keydown', (event) => {
            if (event.key !== 'ArrowRight' && event.key !== 'ArrowLeft') return;
            event.preventDefault();
            const delta = event.key === 'ArrowRight' ? 1 : -1;
            const nextIdx = (idx + delta + tabs.length) % tabs.length;
            const nextBucket = tabs[nextIdx].bucket;
            state.reviewTab = nextBucket;
            state.reviewFeedback = '';
            fetchReview(nextBucket, true);
            const nextEl = root.querySelector('[data-review-tab="' + nextBucket + '"]');
            if (nextEl && typeof nextEl.focus === 'function') nextEl.focus();
          });
          tablist.appendChild(btn);
        });
        box.appendChild(tablist);
      }

      const panel = frame.el(doc, 'div', 'fp-review-panel', { role: 'tabpanel' });
      if (state.reviewFailed && state.reviewItems.length === 0) {
        panel.appendChild(frame.renderNotice(doc, { tone: 'err', text: t('journal.window.sources.folders.photos.error.load') }));
        const retryBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.try.again'), {
          type: 'button',
          'data-action': 'review-retry',
        });
        retryBtn.addEventListener('click', () => fetchReview(state.reviewTab, false));
        panel.appendChild(retryBtn);
      } else if (state.reviewLoading && state.reviewItems.length === 0) {
        panel.appendChild(frame.text(doc, 'p', 'ss-detail-lede', t('journal.window.sources.folders.photos.review.loading')));
      } else if (state.reviewItems.length === 0) {
        panel.appendChild(frame.text(doc, 'p', 'ss-detail-lede', t('journal.window.sources.folders.photos.review.empty')));
      } else {
        const showActions = snap.state !== 'needs_attention';
        let actionLabel = t('journal.window.sources.folders.photos.review.action.add');
        if (snap.substate === 'choose') {
          actionLabel = t('journal.window.sources.folders.photos.review.action.include');
        } else if (snap.state === 'paused') {
          actionLabel = t('journal.window.sources.folders.photos.review.action.add.paused');
        }
        const visible = state.reviewItems.slice(0, state.reviewVisibleCount);
        const list = frame.el(doc, 'ul', 'fp-review-list');
        visible.forEach((cand) => {
          const li = frame.el(doc, 'li', 'fp-review-row', { 'data-review-candidate': cand.candidate_id });
          const main = frame.el(doc, 'div', 'fp-review-main');
          main.appendChild(frame.text(doc, 'span', 'fp-review-path', String(cand.relative_path || cand.item_id || '')));
          main.appendChild(frame.text(doc, 'span', 'fp-review-meta', reviewMetaLine(cand, timeZone, frame)));
          li.appendChild(main);
          if (showActions) {
            const btn = frame.text(doc, 'button', 'ss-btn sm fp-review-action', actionLabel, {
              type: 'button',
              'data-action': 'review-include',
              'data-candidate-id': cand.candidate_id,
            });
            if (state.busy || state.reviewBusyId === cand.candidate_id) {
              btn.disabled = true;
              btn.setAttribute('disabled', 'disabled');
            }
            btn.addEventListener('click', () => includeReviewCandidate(cand.candidate_id));
            li.appendChild(btn);
          }
          list.appendChild(li);
        });
        panel.appendChild(list);
        const remaining = state.reviewItems.length - visible.length;
        if (remaining > 0) {
          const moreBtn = frame.text(
            doc,
            'button',
            'ss-btn sm quiet fp-review-more',
            t('journal.window.sources.folders.photos.review.show.more', [['remaining', frame.formatCount(remaining)]]),
            { type: 'button', 'data-action': 'review-show-more' },
          );
          moreBtn.addEventListener('click', () => {
            state.reviewVisibleCount += REVIEW_PAGE_SIZE;
            paint();
          });
          panel.appendChild(moreBtn);
        }
      }
      box.appendChild(panel);
      return box;
    }

    function renderReviewCard(snap) {
      if (!shouldShowReviewCard(snap)) return null;
      const tabs = reviewTabsFor(snap);
      if (tabs.length === 0) return null;
      const card = frame.el(doc, 'section', 'sources-detail-card fp-review-card', { 'data-folder-review-card': 'true' });

      if (reviewCardStartsCollapsed(snap)) {
        const rc = reviewableCountsOf(snap);
        const fold = frame.el(doc, 'details', 'ss-fold', { 'data-fold-id': 'review-collapsed' });
        if (state.reviewCollapsedOpen) {
          fold.open = true;
          fold.setAttribute('open', 'open');
        }
        fold.appendChild(frame.text(
          doc,
          'summary',
          null,
          t('journal.window.sources.folders.photos.review.fold.summary', [
            ['quantity', cardinal(rc.left_out)],
            ['count', frame.formatCount(rc.left_out)],
          ]),
        ));
        fold.addEventListener('toggle', () => {
          const wasOpen = state.reviewCollapsedOpen;
          state.reviewCollapsedOpen = Boolean(fold.open);
          if (state.reviewCollapsedOpen && !wasOpen) {
            if (state.reviewLoadedTab !== state.reviewTab) {
              fetchReview(state.reviewTab || tabs[0].bucket, true);
            } else {
              paint();
            }
          }
        });
        if (state.reviewCollapsedOpen) {
          fold.appendChild(renderReviewInner(snap, tabs));
        }
        card.appendChild(fold);
        return card;
      }

      card.appendChild(frame.text(doc, 'h2', 'sources-syncs-title', t('journal.window.sources.folders.photos.review.heading')));
      card.appendChild(frame.text(
        doc,
        'p',
        'ss-detail-lede',
        t(snap.state === 'needs_attention'
          ? 'journal.window.sources.folders.photos.review.lede.attention'
          : 'journal.window.sources.folders.photos.review.lede'),
      ));
      card.appendChild(renderReviewInner(snap, tabs));
      return card;
    }

    // ---- Main Paint ----

    function paint() {
      if (ended()) return;
      closeModal();
      state.paintDeferred = false;
      const focusAgain = frame.holdFocus(doc, root);
      draw();
      focusAgain();
    }

    function draw() {
      root.textContent = '';

      if (state.disabled) {
        const shell = frame.renderDetailShell(doc, {
          title: t('journal.window.sources.folders.photos.fallback.title'),
          state: 'off',
          lede: t('journal.window.sources.folders.photos.disabled.lede'),
        });
        shell.body.appendChild(frame.renderNotice(doc, {
          text: t('journal.window.sources.folders.photos.disabled.body'),
        }));
        root.appendChild(shell.card);
        return;
      }

      if (state.ambiguous) {
        const shell = frame.renderDetailShell(doc, {
          title: t('journal.window.sources.folders.photos.fallback.title'),
          state: 'unavailable',
        });
        shell.body.appendChild(frame.renderNotice(doc, {
          tone: 'warn',
          text: t('journal.window.sources.folders.photos.ambiguous.body'),
        }));
        const acts = frame.el(doc, 'div', 'ss-act-row');
        acts.appendChild(frame.link(doc, 'ss-btn pri', t('journal.window.sources.folders.photos.ambiguous.action'), SOURCES_HREF));
        shell.body.appendChild(acts);
        root.appendChild(shell.card);
        return;
      }

      if (state.loadFailed) {
        const shell = frame.renderDetailShell(doc, {
          title: t('journal.window.sources.folders.photos.fallback.title'),
          state: 'unavailable',
        });
        shell.body.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: t('journal.window.sources.folders.photos.error.load'),
        }));
        const acts = frame.el(doc, 'div', 'ss-act-row');
        const retryBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.selective.action.try.again'), {
          type: 'button',
          'data-action': 'retry-load',
        });
        retryBtn.addEventListener('click', () => {
          state.loadFailed = false;
          fetchStatus(false);
        });
        acts.appendChild(retryBtn);
        shell.body.appendChild(acts);
        root.appendChild(shell.card);
        return;
      }

      if (!state.snap) {
        const shell = frame.renderDetailShell(doc, {
          title: t('journal.window.sources.folders.photos.fallback.title'),
          state: 'setting_up',
        });
        root.appendChild(shell.card);
        return;
      }

      const snap = state.snap;
      const dash = dashboardOf(snap);
      const counts = snap.counts || {};
      const dev = resolvedDeviceLabel(snap, state.deviceCid);
      const topState = snap.state || 'ready_to_set_up';
      const substate = snap.substate || '';
      const title = (typeof snap.display_name === 'string' && snap.display_name.trim())
        ? snap.display_name.trim()
        : (state.folderId || t('journal.window.sources.folders.photos.fallback.title'));

      let lede = '';
      if (topState === 'setting_up' && substate === 'choose') {
        lede = t('journal.window.sources.folders.photos.choose.lede');
      }

      const shell = frame.renderDetailShell(doc, {
        title: title,
        subtitle: dev,
        state: topState,
        lede: lede,
      });
      shell.card.setAttribute('data-folder-id', state.folderId);
      const cid = resolvedDeviceCid(snap, state.deviceCid);
      if (cid) shell.card.setAttribute('data-device-cid', cid);
      const body = shell.body;

      if (state.errorMsg) {
        body.appendChild(frame.renderNotice(doc, { tone: state.errorTone || 'err', text: state.errorMsg }));
      }

      if (topState !== 'off') {
        const exportNotice = renderRecognizedExportNotice(snap);
        if (exportNotice) body.appendChild(exportNotice);
      }

      // 1. ready_to_set_up
      if (topState === 'ready_to_set_up') {
        const upgraded = dash.has_legacy_folder_activity === true;
        const msgKey = upgraded
          ? (dev ? 'journal.window.sources.folders.photos.ready.upgraded' : 'journal.window.sources.folders.photos.ready.upgraded.nodevice')
          : (dev ? 'journal.window.sources.folders.photos.ready.body' : 'journal.window.sources.folders.photos.ready.body.nodevice');
        body.appendChild(frame.renderNotice(doc, {
          text: dev ? t(msgKey, [['device', dev]]) : t(msgKey),
        }));
        root.appendChild(shell.card);
        return;
      }

      // 2. scanning / scan_paused
      if (topState === 'setting_up' && (substate === 'scanning' || substate === 'scan_paused')) {
        const isPaused = substate === 'scan_paused';
        const checked = Math.max(0, Number(dash.scan_items_checked || 0));
        const total = Math.max(0, Number(dash.scan_items_total || 0));
        body.appendChild(frame.text(doc, 'h2', 'ss-section-heading', t('journal.window.sources.folders.photos.scan.heading')));
        if (isPaused) {
          body.appendChild(frame.renderNotice(doc, {
            tone: 'warn',
            text: dev
              ? t('journal.window.sources.folders.photos.scan.paused', [['device', dev]])
              : t('journal.window.sources.folders.photos.scan.paused.nodevice'),
          }));
        }
        if (total > 0) {
          body.appendChild(frame.renderProgress(doc, {
            value: checked,
            max: total,
            paused: isPaused,
            label: t('journal.window.sources.folders.photos.scan.progress', [
              ['quantity', cardinal(total)],
              ['checked', frame.formatCount(checked)],
              ['total', frame.formatCount(total)],
            ]),
          }));
        } else if (checked > 0) {
          body.appendChild(frame.text(
            doc,
            'p',
            'ss-prog-label',
            t('journal.window.sources.folders.photos.scan.progress.counting', [
              ['quantity', cardinal(checked)],
              ['checked', frame.formatCount(checked)],
            ]),
          ));
        } else {
          body.appendChild(frame.text(doc, 'p', 'ss-prog-label', t('journal.window.sources.folders.photos.scan.progress.empty')));
        }
        const isRescan = Boolean(dash.chosen_range) || Number(counts.in_journal || 0) > 0;
        body.appendChild(frame.renderNotice(doc, {
          text: t(isRescan
            ? 'journal.window.sources.folders.photos.scan.note.rescan'
            : 'journal.window.sources.folders.photos.scan.note.fresh'),
        }));
        const actRow = frame.el(doc, 'div', 'ss-act-row');
        const turnOffBtn = frame.text(doc, 'button', 'ss-btn danger-outline', t('journal.window.sources.folders.photos.action.turn.off'), {
          type: 'button',
          'data-action': 'turn-off',
        });
        if (state.busy) {
          turnOffBtn.disabled = true;
          turnOffBtn.setAttribute('disabled', 'disabled');
        }
        turnOffBtn.addEventListener('click', askTurnOff);
        actRow.appendChild(turnOffBtn);
        body.appendChild(actRow);
        root.appendChild(shell.card);
        return;
      }

      // 3. choose
      if (topState === 'setting_up' && substate === 'choose') {
        const form = frame.el(doc, 'form', null, { 'data-folder-choose-form': 'true' });
        form.addEventListener('submit', (event) => {
          event.preventDefault();
          submitChoose();
        });

        if (dash.has_legacy_folder_activity === true) {
          const banner = frame.renderNotice(doc, {
            text: t('journal.window.sources.folders.photos.choose.upgraded'),
          });
          banner.setAttribute('data-upgraded-banner', 'true');
          form.appendChild(banner);
        }

        // Step 1: folder kind
        form.appendChild(renderKindSelector({
          heading: t('journal.window.sources.folders.photos.kind.heading'),
          intro: t('journal.window.sources.folders.photos.kind.intro'),
          name: 'folder-photos-kind',
          selected: state.selectedInterpretation,
          disabled: state.busy,
          updating: state.updatingInterpretation,
          onChange: selectChooseInterpretation,
        }));

        // Step 2: range chooser
        const estimates = snap.history_estimates || {};
        const rangeOptions = frame.RANGE_ORDER.map((key) => {
          const est = estimates[key] || {};
          const earliest = key === 'all' && est.earliest_date
            ? frame.formatMonthYear(est.earliest_date, timeZone)
            : '';
          const photosN = Number(est.photos || 0);
          return {
            value: key,
            label: frame.rangeLabel(key),
            subLabel: earliest ? t('journal.window.sources.selective.range.all.since', [['month', earliest]]) : '',
            rightPrimary: key === 'none'
              ? t('journal.window.sources.folders.photos.range.none.count')
              : t('journal.window.sources.folders.photos.range.count', [
                ['quantity', cardinal(photosN)],
                ['count', frame.formatCount(photosN)],
              ]),
          };
        });
        form.appendChild(frame.renderRangeChooser(doc, {
          name: 'folder-photos-range',
          selected: state.selectedRange,
          options: rangeOptions,
          helperNote: t('journal.window.sources.folders.photos.range.helper'),
          onChange: (val) => {
            state.selectedRange = val;
            saveChooseDraft(state);
            paint();
          },
        }));

        // 3-column estimate band
        const chosenEst = estimates[state.selectedRange] || {};
        form.appendChild(renderEstimateSection(chosenEst, {
          isNone: state.selectedRange === 'none',
          isDelta: false,
          thinkingReady: dash.thinking_ready,
        }));

        const leftOutFold = renderLeftOutSection(counts);
        if (leftOutFold) form.appendChild(leftOutFold);

        // Step 3: keep originals checkbox
        const origPanel = frame.el(doc, 'section', 'ss-prefs-panel');
        origPanel.appendChild(frame.text(doc, 'h2', 'fp-prefs-heading', t('journal.window.sources.folders.photos.originals.heading')));
        const toggleRow = frame.el(doc, 'div', 'ss-toggle-row');
        const origLbl = frame.el(doc, 'label', 'ss-toggle-label');
        const origChk = frame.el(doc, 'input', 'ss-checkbox', {
          type: 'checkbox',
          'data-keep-originals': 'choose',
        });
        origChk.checked = state.chooseKeepOriginals;
        if (state.chooseKeepOriginals) origChk.setAttribute('checked', 'checked');
        origChk.addEventListener('change', () => {
          state.chooseKeepOriginals = Boolean(origChk.checked);
          saveChooseDraft(state);
        });
        origLbl.appendChild(origChk);
        const origCopy = frame.el(doc, 'span', 'ss-toggle-copy');
        origCopy.appendChild(frame.text(doc, 'span', 'ss-toggle-title', t('journal.window.sources.folders.photos.originals.choose.label')));
        origCopy.appendChild(frame.text(doc, 'span', 'ss-toggle-desc', t('journal.window.sources.folders.photos.originals.choose.desc')));
        origLbl.appendChild(origCopy);
        toggleRow.appendChild(origLbl);
        origPanel.appendChild(toggleRow);
        form.appendChild(origPanel);

        // Submit + turn off
        const extraKept = Number((dash.extra_kept_by_range && dash.extra_kept_by_range[state.selectedRange]) || 0);
        const rangePhotos = state.selectedRange === 'none' ? 0 : Number(chosenEst.photos || 0);
        const totalToBring = rangePhotos + extraKept;
        const submitLabel = totalToBring > 0
          ? t('journal.window.sources.folders.photos.choose.confirm', [
            ['quantity', cardinal(totalToBring)],
            ['count', frame.formatCount(totalToBring)],
          ])
          : t('journal.window.sources.selective.action.start.from.today');

        const actRow = frame.el(doc, 'div', 'ss-act-row');
        const submitBtn = frame.text(doc, 'button', 'ss-btn pri', submitLabel, {
          type: 'submit',
          'data-action': 'choose-submit',
        });
        if (state.busy || state.updatingInterpretation) {
          submitBtn.disabled = true;
          submitBtn.setAttribute('disabled', 'disabled');
        }
        actRow.appendChild(submitBtn);

        const turnOffBtn = frame.text(doc, 'button', 'ss-btn danger-outline', t('journal.window.sources.folders.photos.action.turn.off'), {
          type: 'button',
          'data-action': 'turn-off',
        });
        if (state.busy) {
          turnOffBtn.disabled = true;
          turnOffBtn.setAttribute('disabled', 'disabled');
        }
        turnOffBtn.addEventListener('click', askTurnOff);
        actRow.appendChild(turnOffBtn);
        form.appendChild(actRow);
        body.appendChild(form);
        root.appendChild(shell.card);

        const reviewCard = renderReviewCard(snap);
        if (reviewCard) root.appendChild(reviewCard);
        return;
      }

      // 4. needs_attention
      if (topState === 'needs_attention') {
        body.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: attentionCopy(snap, dev),
        }));
        body.appendChild(renderFactsSection(snap));
        const actRow = frame.el(doc, 'div', 'ss-act-row');
        const turnOffBtn = frame.text(doc, 'button', 'ss-btn danger-outline', t('journal.window.sources.folders.photos.action.turn.off'), {
          type: 'button',
          'data-action': 'turn-off',
        });
        if (state.busy) {
          turnOffBtn.disabled = true;
          turnOffBtn.setAttribute('disabled', 'disabled');
        }
        turnOffBtn.addEventListener('click', askTurnOff);
        actRow.appendChild(turnOffBtn);
        body.appendChild(actRow);
        root.appendChild(shell.card);

        const reviewCard = renderReviewCard(snap);
        if (reviewCard) root.appendChild(reviewCard);
        return;
      }

      // 5. off
      if (topState === 'off') {
        body.appendChild(frame.text(doc, 'h2', 'ss-section-heading', t('journal.window.sources.folders.photos.off.heading')));
        body.appendChild(frame.renderNotice(doc, {
          text: dev
            ? t('journal.window.sources.folders.photos.off.body', [['device', dev]])
            : t('journal.window.sources.folders.photos.off.body.nodevice'),
        }));
        root.appendChild(shell.card);
        return;
      }

      // 6. on (bringing_in / volume_offline / steady) & paused
      if (topState === 'on' && substate === 'volume_offline') {
        body.appendChild(frame.renderNotice(doc, {
          text: dev
            ? t('journal.window.sources.folders.photos.attn.volume.offline', [['device', dev]])
            : t('journal.window.sources.folders.photos.attn.volume.offline.nodevice'),
        }));
      } else if (topState === 'on' && substate === 'bringing_in') {
        const done = Math.max(0, Number(counts.received || 0));
        const total = Math.max(0, Number(counts.selected || 0));
        body.appendChild(frame.text(doc, 'h2', 'ss-section-heading', t('journal.window.sources.folders.photos.bringing.heading')));
        body.appendChild(frame.renderProgress(doc, {
          value: done,
          max: Math.max(1, total),
          paused: false,
          label: dev
            ? t('journal.window.sources.folders.photos.bringing.progress', [
              ['quantity', cardinal(total)],
              ['done', frame.formatCount(done)],
              ['total', frame.formatCount(total)],
              ['device', dev],
            ])
            : t('journal.window.sources.folders.photos.bringing.progress.nodevice', [
              ['quantity', cardinal(total)],
              ['done', frame.formatCount(done)],
              ['total', frame.formatCount(total)],
            ]),
        }));

        const statRow = frame.el(doc, 'div', 'ss-stat-row');
        [
          [counts.in_journal || 0, 'journal.window.sources.folders.photos.bringing.stat.journal'],
          [counts.pending_analysis || 0, 'journal.window.sources.folders.photos.bringing.stat.pending'],
          [counts.waiting_on_device || 0, 'journal.window.sources.folders.photos.bringing.stat.waiting'],
        ].forEach((pair) => {
          const box = frame.el(doc, 'div', 'ss-stat-box');
          box.appendChild(frame.text(doc, 'span', 'ss-stat-val', frame.formatCount(pair[0])));
          box.appendChild(frame.text(doc, 'span', 'ss-stat-lbl', t(pair[1])));
          statRow.appendChild(box);
        });
        body.appendChild(statRow);

        const waitingN = Math.max(0, Number(counts.waiting_on_device || 0));
        if (waitingN > 0 && deviceIsOffline(snap)) {
          body.appendChild(frame.renderNotice(doc, {
            tone: 'warn',
            text: dev
              ? t('journal.window.sources.folders.photos.bringing.offline', [
                ['quantity', cardinal(waitingN)],
                ['device', dev],
                ['waiting', frame.formatCount(waitingN)],
              ])
              : t('journal.window.sources.folders.photos.bringing.offline.nodevice', [
                ['quantity', cardinal(waitingN)],
                ['waiting', frame.formatCount(waitingN)],
              ]),
          }));
        }

        if (dash.band4_paused === true) {
          body.appendChild(frame.renderNotice(doc, {
            children: [
              frame.text(doc, 'span', null, t('journal.window.sources.folders.photos.bringing.status.paused') + ' '),
              frame.link(doc, 'ss-inline-link', t('journal.window.sources.folders.photos.bringing.status.paused.link'), HEALTH_HREF),
            ],
          }));
        } else {
          const statusWrap = frame.el(doc, 'div', 'ss-act-row');
          statusWrap.appendChild(frame.link(doc, 'ss-inline-link', t('journal.window.sources.folders.photos.bringing.status.link'), HEALTH_HREF));
          body.appendChild(statusWrap);
        }
      } else if (topState === 'paused') {
        body.appendChild(frame.text(doc, 'h2', 'ss-section-heading', t('journal.window.sources.folders.photos.paused.heading')));
        const done = Math.max(0, Number(counts.received || 0));
        const total = Math.max(0, Number(counts.selected || 0));
        const waiting = Math.max(0, Number(counts.waiting_on_device || 0));
        body.appendChild(frame.renderNotice(doc, {
          text: waiting > 0 && total > 0
            ? t('journal.window.sources.folders.photos.paused.backfill', [
              ['quantity', cardinal(total)],
              ['done', frame.formatCount(done)],
              ['total', frame.formatCount(total)],
            ])
            : t('journal.window.sources.folders.photos.paused.steady'),
        }));
      }

      // Primary actions: pause/resume + bring older / widen range
      const mainActs = frame.el(doc, 'div', 'ss-act-row');
      if (topState === 'paused') {
        const resumeBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.folders.photos.action.resume'), {
          type: 'button',
          'data-action': 'resume',
        });
        if (state.busy) {
          resumeBtn.disabled = true;
          resumeBtn.setAttribute('disabled', 'disabled');
        }
        resumeBtn.addEventListener('click', () => togglePause(false));
        mainActs.appendChild(resumeBtn);
      } else {
        const pauseBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.folders.photos.action.pause'), {
          type: 'button',
          'data-action': 'pause',
        });
        if (state.busy) {
          pauseBtn.disabled = true;
          pauseBtn.setAttribute('disabled', 'disabled');
        }
        pauseBtn.addEventListener('click', () => togglePause(true));
        mainActs.appendChild(pauseBtn);
      }

      if (!state.widenOpen && frame.hasUncoveredWidenRange(snap.history_estimates)) {
        const widenLabel = dash.chosen_range === 'none'
          ? t('journal.window.sources.folders.photos.action.bring.older')
          : t('journal.window.sources.folders.photos.action.widen');
        const widenBtn = frame.text(doc, 'button', 'ss-btn', widenLabel, {
          type: 'button',
          'data-action': 'widen-open',
        });
        if (state.busy) {
          widenBtn.disabled = true;
          widenBtn.setAttribute('disabled', 'disabled');
        }
        widenBtn.addEventListener('click', () => {
          state.widenRange = frame.firstUncoveredRange(snap.history_estimates);
          state.widenOpen = true;
          paint();
        });
        mainActs.appendChild(widenBtn);
      }
      body.appendChild(mainActs);

      if (state.widenOpen) {
        body.appendChild(renderWidenPanel(snap));
      }

      body.appendChild(renderFactsSection(snap));

      const boundary = frame.el(doc, 'div', 'ss-boundary-notes');
      // Originals kept before the owner turned that off are still here.
      const holdsOriginals = snap.keep_originals || Number(counts.selected_originals || 0) > 0;
      boundary.appendChild(frame.text(doc, 'span', null, t(holdsOriginals
        ? 'journal.window.sources.folders.photos.steady.boundary'
        : 'journal.window.sources.folders.photos.steady.boundary.small.copy')));
      if (Number(counts.in_journal || 0) > 0) {
        boundary.appendChild(frame.link(
          doc,
          'ss-action-link fp-view-journal',
          t('journal.window.sources.folders.photos.action.view.journal'),
          ITEMS_PHOTOS_HREF,
        ));
      }
      body.appendChild(boundary);

      const leftOutFold = renderLeftOutSection(counts);
      if (leftOutFold) body.appendChild(leftOutFold);

      body.appendChild(renderPrefsPanel(snap));

      const dangerRow = frame.el(doc, 'div', 'ss-act-row');
      const turnOffBtn = frame.text(doc, 'button', 'ss-btn danger-outline', t('journal.window.sources.folders.photos.action.turn.off'), {
        type: 'button',
        'data-action': 'turn-off',
      });
      if (state.busy) {
        turnOffBtn.disabled = true;
        turnOffBtn.setAttribute('disabled', 'disabled');
      }
      turnOffBtn.addEventListener('click', askTurnOff);
      dangerRow.appendChild(turnOffBtn);
      body.appendChild(dangerRow);

      root.appendChild(shell.card);

      const reviewCard = renderReviewCard(snap);
      if (reviewCard) root.appendChild(reviewCard);
    }

    if (typeof ctx.on === 'function') {
      ctx.on(global, 'popstate', () => {
        if (ended()) return;
        const livePath = (global.location && global.location.pathname) || '';
        if (ownPath && livePath && livePath !== ownPath) {
          return;
        }
        const next = readRouteFromWindow(null);
        if (!next.folderId) return;
        if (
          next.folderId !== state.folderId
          || next.deviceCid !== state.routeDeviceCid
          || next.action !== state.initialAction
        ) {
          clearPoll();
          closeModal();
          state = createCollectionState(next);
          paint();
          fetchStatus(false);
        }
      });
    }

    // One read, which starts the poll again: a poll reads on return by itself.
    ctx.onReturn(async () => {
      if (!(state.snap || state.loadFailed) || state.busy || state.updatingInterpretation) return;
      clearPoll();
      const unread = await changesOf(state).lookAgain();
      if (state.reviewFailed) fetchReview(state.reviewTab, false);
      if (unread) await fetchStatus(true);
    });

    paint();
    fetchStatus(false);

    return () => {
      clearPoll();
      closeModal();
    };
  }

  const handler = { mount: mount };
  const shared = global.SolSelectiveSync
    || (typeof require === 'function' ? require('./selective_sync_frame.js') : null);
  if (shared && typeof shared.registerDetail === 'function') {
    shared.registerDetail('folder-photos', handler);
  }
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = handler;
  }
})(typeof window !== 'undefined' ? window : globalThis);
