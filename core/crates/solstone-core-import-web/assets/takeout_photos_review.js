// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Dashboard review surface for one-time in-place Google Takeout Photos imports
// at `/app/import/#takeout-photos/<review_id>`.
//
// All DOM writes use textContent / createElement (never innerHTML) and all
// owner-visible copy reads from window.JournalI18n.

(function (global) {
  'use strict';

  const REVIEW_API = '/app/import/api/takeout-photos/review';
  const REVIEW_ID_RE = /^[0-9a-f]{64}$/;
  const IMPORT_ID_RE = /^\d{8}_\d{6}$/;
  const CONFIRMED_POLL_MS = 2000;
  const CONFIRMED_POLL_MAX = 60;
  const JSON_HEADERS = { 'Content-Type': 'application/json', Accept: 'application/json' };

  const LEFT_OUT_BUCKETS = Object.freeze([
    { key: 'outside_range', labelKey: 'journal.window.import.takeoutphotos.leftout.outsiderange', noteKey: null },
    { key: 'locally_collapsed_copies', labelKey: 'journal.window.import.takeoutphotos.leftout.localdups', noteKey: 'journal.window.import.takeoutphotos.leftout.localdupsnote' },
    { key: 'near_duplicates', labelKey: 'journal.window.import.takeoutphotos.leftout.neardups', noteKey: null },
    { key: 'busy_moments', labelKey: 'journal.window.import.takeoutphotos.leftout.busymoments', noteKey: null },
    { key: 'shared_photos', labelKey: 'journal.window.import.takeoutphotos.leftout.shared', noteKey: 'journal.window.import.takeoutphotos.leftout.sharednote' },
    { key: 'screenshots', labelKey: 'journal.window.import.takeoutphotos.leftout.screenshots', noteKey: null },
    { key: 'rejected', labelKey: 'journal.window.import.takeoutphotos.leftout.rejected', noteKey: null },
    { key: 'undated', labelKey: 'journal.window.import.takeoutphotos.leftout.undated', noteKey: 'journal.window.import.takeoutphotos.leftout.undatednote' },
    { key: 'ambiguous', labelKey: 'journal.window.import.takeoutphotos.leftout.ambiguous', noteKey: null },
    { key: 'uncertain', labelKey: 'journal.window.import.takeoutphotos.leftout.uncertain', noteKey: null },
    { key: 'videos', labelKey: 'journal.window.import.takeoutphotos.leftout.videos', noteKey: null },
    { key: 'noise', labelKey: 'journal.window.import.takeoutphotos.leftout.noise', noteKey: null },
    { key: 'unsupported_format', labelKey: 'journal.window.import.takeoutphotos.leftout.unsupportedformat', noteKey: 'journal.window.import.takeoutphotos.leftout.unsupportedformatnote' },
    { key: 'unreadable', labelKey: 'journal.window.import.takeoutphotos.leftout.unreadable', noteKey: null },
  ]);

  const KNOWN_LEFT_OUT_KEYS = new Set(LEFT_OUT_BUCKETS.map((b) => b.key));
  KNOWN_LEFT_OUT_KEYS.add('total');
  // Warning-only field excluded from left_out counts.
  KNOWN_LEFT_OUT_KEYS.add('unreadable_sidecars');

  function isValidReviewId(value) {
    return typeof value === 'string' && REVIEW_ID_RE.test(value);
  }

  function isValidImportId(value) {
    return typeof value === 'string' && IMPORT_ID_RE.test(value);
  }

  function reviewUrl(id) {
    return `${REVIEW_API}?review_id=${encodeURIComponent(id)}`;
  }

  function parseReviewHash(rawHash) {
    const clean = String(rawHash || '').replace(/^#/, '');
    if (clean === 'takeout-photos') {
      return { matched: true, reviewId: null, hasExplicitId: false };
    }
    if (clean.startsWith('takeout-photos/')) {
      const rest = clean.slice('takeout-photos/'.length);
      return {
        matched: true,
        reviewId: isValidReviewId(rest) ? rest : null,
        hasExplicitId: true,
      };
    }
    return { matched: false, reviewId: null, hasExplicitId: false };
  }

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function cardinal(n) {
    const val = Math.max(0, Math.trunc(Number(n) || 0));
    return typeof global.JournalI18n.cardinalQuantity === 'function'
      ? global.JournalI18n.cardinalQuantity(val)
      : val;
  }

  // Use the page's formatting locale (which names 0-9 digits where browsers default
  // to native numerals, and provides a fallback list where date data is absent).
  function formatTag() {
    const { locale, formatLocale } = global.JournalI18n;
    return formatLocale || locale || 'en-US';
  }

  function formatCount(n) {
    const val = Math.max(0, Math.trunc(Number(n) || 0));
    try {
      return new Intl.NumberFormat(formatTag()).format(val);
    } catch (_) {
      return String(val);
    }
  }

  function nonNegInt(value) {
    if (typeof value !== 'number' || !Number.isFinite(value) || value < 0) return null;
    return Math.trunc(value);
  }

  function nonEmptyString(value) {
    return typeof value === 'string' && value.trim().length > 0 ? value.trim() : null;
  }

  function el(doc, tag, className, attrs) {
    const node = doc.createElement(tag);
    if (className) node.className = className;
    if (attrs) {
      Object.keys(attrs).forEach((k) => {
        const v = attrs[k];
        if (v !== null && v !== undefined && v !== false) {
          node.setAttribute(k, v === true ? '' : String(v));
        }
      });
    }
    return node;
  }

  function textEl(doc, tag, className, content, attrs) {
    const node = el(doc, tag, className, attrs);
    node.textContent = String(content ?? '');
    return node;
  }

  function formatIsoDate(value) {
    const raw = nonEmptyString(value);
    if (!raw) return null;
    const match = /^(\d{4})-(\d{2})(?:-(\d{2}))?$/.exec(raw);
    if (!match) return raw;
    const year = Number(match[1]);
    const month = Number(match[2]);
    if (month < 1 || month > 12) return raw;
    try {
      const loc = formatTag();
      const dt = new Date(Date.UTC(year, month - 1, 15));
      const formatted = new Intl.DateTimeFormat(loc, {
        month: 'short',
        year: 'numeric',
        timeZone: 'UTC',
      }).format(dt);
      const primary = typeof loc === 'string' ? loc : global.JournalI18n.locale || 'en-US';
      return primary.startsWith('en') ? formatted.toLowerCase() : formatted;
    } catch (_) {
      return raw;
    }
  }

  function rangeLabel(rangeId, earliestDate) {
    switch (rangeId) {
      case 'all': {
        const earliest = formatIsoDate(earliestDate);
        return earliest
          ? t('journal.window.import.takeoutphotos.range.allsince', [['earliest', earliest]])
          : t('journal.window.import.takeoutphotos.range.all');
      }
      case '1y':
        return t('journal.window.import.takeoutphotos.range.oneyear');
      case '6m':
        return t('journal.window.import.takeoutphotos.range.sixmonths');
      case '30d':
        return t('journal.window.import.takeoutphotos.range.thirtydays');
      default:
        return String(rangeId || '');
    }
  }

  function collectLeftOutRows(leftOut) {
    if (!leftOut || typeof leftOut !== 'object') return [];
    const rows = [];
    LEFT_OUT_BUCKETS.forEach((spec) => {
      const n = nonNegInt(leftOut[spec.key]);
      if (n !== null && n > 0) {
        rows.push({
          key: spec.key,
          label: t(spec.labelKey),
          note: spec.noteKey ? t(spec.noteKey) : null,
          count: n,
        });
      }
    });
    let unknownSum = 0;
    Object.keys(leftOut).forEach((key) => {
      if (KNOWN_LEFT_OUT_KEYS.has(key)) return;
      const n = nonNegInt(leftOut[key]);
      if (n !== null && n > 0) unknownSum += n;
    });
    if (unknownSum > 0) {
      rows.push({
        key: 'other',
        label: t('journal.window.import.takeoutphotos.leftout.other'),
        note: null,
        count: unknownSum,
      });
    }
    return rows;
  }

  function receiptRecapSentences(data) {
    const out = [];
    const received = nonNegInt(data && data.received_count);
    const matched = nonNegInt(data && data.matched_on_receipt);
    const suppressed = nonNegInt(data && data.suppressed_at_receipt);
    const leftOut = nonNegInt(data && data.left_out_at_receipt);
    if (received !== null && received > 0) {
      out.push(t('journal.window.import.takeoutphotos.recap.received', [
        ['quantity', cardinal(received)],
        ['display', formatCount(received)],
      ]));
    }
    if (matched !== null && matched > 0) {
      out.push(t('journal.window.import.takeoutphotos.recap.matched', [
        ['quantity', cardinal(matched)],
        ['display', formatCount(matched)],
      ]));
    }
    if (suppressed !== null && suppressed > 0) {
      out.push(t('journal.window.import.takeoutphotos.recap.suppressed', [
        ['quantity', cardinal(suppressed)],
        ['display', formatCount(suppressed)],
      ]));
    }
    if (leftOut !== null && leftOut > 0) {
      out.push(t('journal.window.import.takeoutphotos.recap.leftout', [
        ['quantity', cardinal(leftOut)],
        ['display', formatCount(leftOut)],
      ]));
    }
    return out;
  }

  let activeMount = null;

  function unmount() {
    if (activeMount) {
      activeMount.dispose();
      activeMount = null;
    }
  }

  function mount(root, options) {
    unmount();
    if (!root) return null;

    const opts = options || {};
    const doc = opts.document || root.ownerDocument || global.document;
    const ctx = opts.ctx;
    const onBack = typeof opts.onBack === 'function' ? opts.onBack : null;
    const onOpenImport = typeof opts.onOpenImport === 'function' ? opts.onOpenImport : null;
    const parsed = parseReviewHash(opts.hash);

    let disposed = false;
    let requestSeq = 0;
    let presses = 0;
    let endPoll = null;
    let pollAnswers = 0;
    let endLook = null;
    let lookedFor = null;
    let quietRead = null;
    let readOwed = false;

    const state = {
      view: 'loading', // loading | idle | stale_link | unavailable | load_error | selection_ready | confirmed | cancelled
      reviewId: parsed.reviewId,
      data: null,
      busy: false,
      staleNotice: false,
      actionError: '',
    };
    const subject = `takeout-photos:${state.reviewId}`;

    function isDead() {
      return disposed || ctx.disposed;
    }

    function stopPoll() {
      endPoll?.();
      endPoll = null;
    }

    // Only answers count toward the limit: a read that got none says nothing.
    function pollConfirmed() {
      if (isDead() || !state.reviewId || endPoll) return;
      pollAnswers = 0;
      let reading = false;
      endPoll = ctx.visibleInterval(async () => {
        if (reading) return;
        reading = true;
        await (quietRead || fetchReview({ isPoll: true }));
        reading = false;
        if (!endPoll || pollAnswers < CONFIRMED_POLL_MAX) return;
        stopPoll();
        paint();
      }, CONFIRMED_POLL_MS);
    }

    // The review as it is now, under what is drawn. A press that is out reads
    // it itself, or leaves that owed.
    function readAgain() {
      if (isDead() || !state.reviewId) return null;
      if (state.busy) {
        readOwed = true;
        return null;
      }
      readOwed = false;
      const read = fetchReview({ isPoll: state.view !== 'loading' }).finally(() => { if (quietRead === read) quietRead = null; });
      quietRead = read;
      return read;
    }
    // Before the polls, so what they read on a return is this same read.
    const endReturn = ctx.onReturn(readAgain);

    // A press that nobody could confirm may still land, so its review is read
    // now and then until it shows it.
    function lookFor(shown) {
      endLook?.();
      lookedFor = shown || null;
      endLook = lookedFor && ctx.visibleInterval(() => quietRead || readAgain(), 15000);
    }

    function applyServerPayload(payload, flags) {
      const f = flags || {};
      if (f.isPoll && lookedFor) {
        // The press can still land while the run it was made on waits. A review
        // that has gone on from there is drawn, whoever took it on.
        if (!lookedFor(payload) && payload?.kind === 'selection_ready' && payload.run_id === state.data?.run_id) return;
        global.SolWrites.settled(ctx, subject);
      } else if (f.isPoll && JSON.stringify(payload) === JSON.stringify(state.data)) {
        return;
      }
      lookFor(null);
      presses += 1;
      readOwed = false;
      const kind = payload && typeof payload === 'object' ? payload.kind : null;
      state.busy = false;
      state.actionError = '';
      if (kind === 'selection_ready' && nonEmptyString(payload.run_id)) {
        state.view = 'selection_ready';
        state.data = payload;
        // The review this press itself made isn't one that changed under it.
        state.staleNotice = Boolean(f.fromStale409) && !f.shown(payload);
        stopPoll();
      } else if (kind === 'confirmed') {
        state.view = 'confirmed';
        state.data = payload;
        state.staleNotice = false;
        if (!isValidImportId(payload.import_id)) {
          pollConfirmed();
        } else {
          stopPoll();
        }
      } else if (kind === 'cancelled') {
        state.view = 'cancelled';
        state.data = payload;
        state.staleNotice = false;
        stopPoll();
      } else {
        if (f.isPoll && state.view === 'confirmed') {
          stopPoll();
          paint();
          return;
        }
        state.view = state.reviewId ? 'stale_link' : 'idle';
        state.data = null;
        state.staleNotice = false;
        stopPoll();
      }
      paint();
    }

    async function fetchReview(flags) {
      const f = flags || {};
      if (!state.reviewId) {
        state.view = parsed.hasExplicitId ? 'stale_link' : 'idle';
        state.data = null;
        state.busy = false;
        paint();
        return;
      }
      const seq = ++requestSeq;
      if (!f.isPoll && !f.fromStale409) {
        state.view = 'loading';
        state.busy = false;
        state.actionError = '';
        paint();
      }
      try {
        const body = await readReview();
        if (isDead() || seq !== requestSeq) return;
        if (f.isPoll) pollAnswers += 1;
        applyServerPayload(body, f);
      } catch (error) {
        if (isDead() || seq !== requestSeq) return;
        if (error.status === 410) {
          stopPoll();
          lookFor(null);
          if (f.isPoll && state.view === 'confirmed') {
            paint();
            return;
          }
          state.view = 'stale_link';
          state.data = null;
          state.busy = false;
          paint();
          return;
        }
        if (error.status === 404 || error.status === 501) {
          state.view = 'unavailable';
          state.data = null;
          state.busy = false;
          stopPoll();
          lookFor(null);
          paint();
          return;
        }
        if (f.isPoll) return;
        state.busy = false;
        // What is drawn stays when its next read fails.
        if (f.fromStale409) state.actionError = t('journal.window.import.takeoutphotos.updateerror');
        else state.view = 'load_error';
        paint();
      }
    }

    function readReview(options) {
      return ctx.read(reviewUrl(state.reviewId), options);
    }

    // Whether a review as read shows this press's change.
    function shows(review, action, runId, range) {
      if (action === 'confirm_import') return review?.kind === 'confirmed';
      if (action === 'cancel_run') return review?.kind === 'cancelled';
      return review?.kind === 'selection_ready' && review.run_id !== runId && review.selected_range === range;
    }

    async function postAction(action, extra) {
      if (isDead() || state.busy || state.view !== 'selection_ready' || !state.data) return;
      const runId = nonEmptyString(state.data.run_id);
      if (!runId) return;
      requestSeq += 1;
      const press = ++presses;
      state.busy = true;
      state.actionError = '';
      state.staleNotice = false;
      paint();

      const body = JSON.stringify(Object.assign({ action, run_id: runId }, extra || {}));
      const shown = (review) => shows(review, action, runId, extra?.range);
      const where = global.location.pathname + global.location.hash;
      let read = null;
      const told = async (result) => {
        if (ctx.disposed || result.state === 'dropped') return;
        const reason = global.SolWrites.unsettledText(result.state) || t('journal.window.import.takeoutphotos.updateerror');
        if (disposed) {
          // Its review has gone from the page, and import is still up.
          if (result.state !== 'saved') global.AppServices.notifications.show({ icon: 'triangle-alert', title: reason, action: where });
          return;
        }
        if (press !== presses) return;
        if (result.state === 'saved') {
          requestSeq += 1;
          applyServerPayload(result.value || read, { fromStale409: false });
          return;
        }
        if (result.error?.status === 409) {
          await fetchReview({ fromStale409: true, shown });
          return;
        }
        state.busy = false;
        const owed = readOwed && result.state !== 'unconfirmed';
        readOwed = false;
        if (result.state !== 'not_sent') lookFor(result.state === 'unconfirmed' && shown);
        if (result.state === 'refused' && [404, 410].includes(result.error.status)) {
          state.view = result.error.status === 410 ? 'stale_link' : 'unavailable';
          state.data = null;
        } else {
          state.actionError = reason;
        }
        paint();
        if (owed) await readAgain();
      };
      await told(await global.SolWrites.settle(ctx, {
        subject,
        intent: body,
        kind: action,
        send: () => ctx.read(REVIEW_API, { method: 'POST', headers: JSON_HEADERS, body, noAuthRedirect: true }),
        refused: [400, 404, 409, 410],
        check: async () => (read = await readReview({ fresh: true })),
        shown,
        late: told,
      }));
    }

    function appendBackLink(container) {
      const link = textEl(doc, 'a', 'import-back-link', t('journal.window.import.takeoutphotos.back'), {
        href: '/app/import/',
        'data-tp-action': 'back',
      });
      link.addEventListener('click', (ev) => {
        if (onBack) {
          ev.preventDefault();
          onBack();
        }
      });
      container.appendChild(link);
    }

    function appendBackButton(row) {
      const btn = textEl(doc, 'button', 'import-secondary-btn', t('journal.window.import.takeoutphotos.back'), {
        type: 'button',
        'data-tp-action': 'back-btn',
      });
      btn.addEventListener('click', () => {
        if (onBack) {
          onBack();
        } else {
          global.solRouter.navigate('/app/import/');
        }
      });
      row.appendChild(btn);
    }

    function renderSelectionReady(container, data) {
      const resuming = data.resuming === true;
      const selectedCount = nonNegInt(data.selected_count) ?? 0;
      const remainingCount = nonNegInt(data.remaining_count);
      const daysCount = nonNegInt(data.days_count) ?? 0;
      const scannedTotal = nonNegInt(data.scanned_total) ?? 0;
      const localDups = nonNegInt(data.locally_collapsed_copies) ?? 0;
      const unsupportedItems = nonNegInt(data.unsupported_format_items) ?? 0;
      const unreadableItems = nonNegInt(data.unreadable_items) ?? 0;
      const hasTgz = data.has_tgz === true;
      const canConfirmServer = data.can_confirm === true;
      const canCancel = data.can_cancel !== false;
      const deviceName = nonEmptyString(data.device_name);
      const rangeOptions = Array.isArray(data.range_options) ? data.range_options : [];
      const selectedRange = nonEmptyString(data.selected_range) || 'all';
      const isLostAckResume = resuming && remainingCount === 0 && canConfirmServer;
      const unitsPhotoCount = resuming && remainingCount !== null ? remainingCount : selectedCount;

      const head = el(doc, 'div', 'tp-review-head');
      const headingKey = isLostAckResume
        ? 'journal.window.import.takeoutphotos.heading.finish'
        : resuming
          ? 'journal.window.import.takeoutphotos.heading.resuming'
          : 'journal.window.import.takeoutphotos.heading';
      head.appendChild(textEl(
        doc,
        'h2',
        'tp-review-title',
        t(headingKey),
        { tabindex: '-1' },
      ));
      if (deviceName) {
        head.appendChild(textEl(
          doc,
          'p',
          'tp-review-device',
          t('journal.window.import.takeoutphotos.fromdevice', [['device', deviceName]]),
          { 'data-tp-device': 'true' },
        ));
      }
      container.appendChild(head);

      if (state.staleNotice) {
        container.appendChild(textEl(
          doc,
          'div',
          'tp-review-notice tp-review-notice--info',
          t('journal.window.import.takeoutphotos.stalenotice'),
          { role: 'status', 'data-tp-notice': 'stale' },
        ));
      }

      if (state.actionError) {
        container.appendChild(textEl(
          doc,
          'div',
          'tp-review-notice tp-review-notice--error',
          state.actionError,
          { role: 'alert', 'data-tp-notice': 'error' },
        ));
      }

      // Primary summary block
      const summaryBox = el(doc, 'div', 'tp-review-summary');
      if (resuming) {
        receiptRecapSentences(data).forEach((line) => {
          summaryBox.appendChild(textEl(doc, 'p', 'tp-review-line', line, { 'data-tp-recap': 'true' }));
        });
        if (isLostAckResume) {
          summaryBox.appendChild(textEl(
            doc,
            'p',
            'tp-review-lede',
            t('journal.window.import.takeoutphotos.resuming.lostack'),
            { 'data-tp-lost-ack': 'true' },
          ));
        } else if (remainingCount !== null && remainingCount > 0) {
          summaryBox.appendChild(textEl(
            doc,
            'p',
            'tp-review-lede',
            t('journal.window.import.takeoutphotos.resuming.remaining', [
              ['quantity', cardinal(remainingCount)],
              ['display', formatCount(remainingCount)],
            ]),
          ));
        }
        if (rangeOptions.length === 1 && selectedRange && selectedRange !== 'all') {
          summaryBox.appendChild(textEl(
            doc,
            'p',
            'tp-review-meta',
            t('journal.window.import.takeoutphotos.pinnedrange', [
              ['range', rangeLabel(selectedRange, null)],
            ]),
            { 'data-tp-pinned-range': selectedRange },
          ));
        }
      } else {
        const earliest = formatIsoDate(data.earliest_date);
        const latest = formatIsoDate(data.latest_date);
        let summaryText;
        if (selectedCount > 1 && earliest && latest && earliest !== latest) {
          summaryText = t('journal.window.import.takeoutphotos.summary.span', [
            ['display', formatCount(selectedCount)],
            ['earliest', earliest],
            ['latest', latest],
          ]);
        } else if (earliest || latest) {
          summaryText = t('journal.window.import.takeoutphotos.summary.single', [
            ['quantity', cardinal(selectedCount)],
            ['display', formatCount(selectedCount)],
            ['date', earliest || latest],
          ]);
        } else {
          summaryText = t('journal.window.import.takeoutphotos.summary.plain', [
            ['quantity', cardinal(selectedCount)],
            ['display', formatCount(selectedCount)],
          ]);
        }
        summaryBox.appendChild(textEl(doc, 'p', 'tp-review-lede', summaryText, { 'data-tp-summary': 'true' }));
      }

      if (scannedTotal > 0) {
        summaryBox.appendChild(textEl(
          doc,
          'p',
          'tp-review-meta',
          t('journal.window.import.takeoutphotos.checked', [
            ['quantity', cardinal(scannedTotal)],
            ['display', formatCount(scannedTotal)],
          ]),
        ));
      }
      if (localDups > 0) {
        summaryBox.appendChild(textEl(
          doc,
          'p',
          'tp-review-meta',
          t('journal.window.import.takeoutphotos.localdups', [
            ['quantity', cardinal(localDups)],
            ['display', formatCount(localDups)],
          ]),
        ));
      }
      if (unsupportedItems > 0) {
        summaryBox.appendChild(textEl(
          doc,
          'p',
          'tp-review-meta',
          t('journal.window.import.takeoutphotos.unsupportedskipped', [
            ['quantity', cardinal(unsupportedItems)],
            ['display', formatCount(unsupportedItems)],
          ]),
        ));
      }
      if (unreadableItems > 0) {
        summaryBox.appendChild(textEl(
          doc,
          'p',
          'tp-review-meta',
          t('journal.window.import.takeoutphotos.unreadableskipped', [
            ['quantity', cardinal(unreadableItems)],
            ['display', formatCount(unreadableItems)],
          ]),
        ));
      }
      if (hasTgz) {
        summaryBox.appendChild(textEl(
          doc,
          'p',
          'tp-review-meta',
          t('journal.window.import.takeoutphotos.tgznote'),
          { 'data-tp-tgz': 'true' },
        ));
      }
      container.appendChild(summaryBox);

      // Date-range chooser (shown when more than 1 option is offered; hidden when restart pins a single option)
      if (rangeOptions.length > 1) {
        const rangeSec = el(doc, 'section', 'tp-range-section', { 'data-tp-range-chooser': 'true' });
        rangeSec.appendChild(textEl(doc, 'h3', 'tp-section-heading', t('journal.window.import.takeoutphotos.range.heading')));
        const group = el(doc, 'div', 'tp-range-list', {
          role: 'radiogroup',
          'aria-label': t('journal.window.import.takeoutphotos.range.heading'),
        });

        rangeOptions.forEach((opt) => {
          if (!opt || typeof opt !== 'object' || !nonEmptyString(opt.id)) return;
          const optId = opt.id;
          const optPhotos = nonNegInt(opt.selected_photos) ?? 0;
          const isSelected = selectedRange === optId;
          const rowLabel = el(
            doc,
            'label',
            isSelected ? 'tp-range-row is-selected' : 'tp-range-row',
            { 'data-tp-range': optId },
          );
          const input = el(doc, 'input', 'tp-range-radio', {
            type: 'radio',
            name: 'takeout-photos-range',
            value: optId,
          });
          input.checked = isSelected;
          if (isSelected) input.setAttribute('checked', 'checked');
          if (state.busy) {
            input.disabled = true;
            input.setAttribute('disabled', 'disabled');
          }
          input.addEventListener('change', async () => {
            if (state.busy || optId === selectedRange) return;
            // Repainting replaces the radio group. Follow the journal's checked
            // choice unless focus moved elsewhere while the request was pending.
            const hadFocus = doc.activeElement === input;
            await postAction('select_range', { range: optId });
            if (hadFocus && !isDead() && doc.activeElement === doc.body) {
              root.querySelector('input[name="takeout-photos-range"]:checked')?.focus({ preventScroll: true });
            }
          });
          rowLabel.appendChild(input);
          rowLabel.appendChild(textEl(doc, 'span', 'tp-range-name', rangeLabel(optId, opt.earliest_date)));
          rowLabel.appendChild(textEl(
            doc,
            'span',
            'tp-range-count',
            t('journal.window.import.takeoutphotos.units.photos', [
              ['quantity', cardinal(optPhotos)],
              ['display', formatCount(optPhotos)],
            ]),
          ));
          group.appendChild(rowLabel);
        });
        rangeSec.appendChild(group);

        if (!resuming && selectedCount === 0) {
          rangeSec.appendChild(textEl(
            doc,
            'p',
            'tp-review-notice tp-review-notice--warn',
            t('journal.window.import.takeoutphotos.range.empty'),
            { role: 'status', 'data-tp-empty-range': 'true' },
          ));
        }
        container.appendChild(rangeSec);
      }

      // Processing units (photos, days, ~segments, ~thoughts — never money)
      if (!isLostAckResume && unitsPhotoCount > 0) {
        const unitsSec = el(doc, 'section', 'tp-units-section', { 'data-tp-units': 'true' });
        unitsSec.appendChild(textEl(doc, 'h3', 'tp-section-heading', t('journal.window.import.takeoutphotos.units.heading')));
        const grid = el(doc, 'div', 'tp-units-grid');
        const cells = [
          {
            key: 'photos',
            text: t('journal.window.import.takeoutphotos.units.photos', [
              ['quantity', cardinal(unitsPhotoCount)],
              ['display', formatCount(unitsPhotoCount)],
            ]),
          },
          {
            key: 'days',
            text: t('journal.window.import.takeoutphotos.units.days', [
              ['quantity', cardinal(daysCount)],
              ['display', formatCount(daysCount)],
            ]),
          },
          {
            key: 'segments',
            text: t('journal.window.import.takeoutphotos.units.segments', [
              ['quantity', cardinal(unitsPhotoCount)],
              ['display', formatCount(unitsPhotoCount)],
            ]),
          },
          {
            key: 'thoughts',
            text: t('journal.window.import.takeoutphotos.units.thoughts', [
              ['quantity', cardinal(unitsPhotoCount)],
              ['display', formatCount(unitsPhotoCount)],
            ]),
          },
        ];
        cells.forEach((cell) => {
          grid.appendChild(textEl(doc, 'div', 'tp-unit-cell', cell.text, { 'data-tp-unit': cell.key }));
        });
        unitsSec.appendChild(grid);
        unitsSec.appendChild(textEl(doc, 'p', 'tp-units-gloss', t('journal.window.import.takeoutphotos.units.gloss')));
        if (data.thinking_not_set_up === true) {
          unitsSec.appendChild(textEl(doc, 'p', 'tp-units-note', t('journal.window.import.takeoutphotos.thinkingnotsetup')));
        }
        container.appendChild(unitsSec);
      }

      // Left-out disclosure
      const leftOutTotal = data.left_out && nonNegInt(data.left_out.total);
      const leftOutRows = collectLeftOutRows(data.left_out);
      if (leftOutTotal !== null && leftOutTotal > 0) {
        const details = el(doc, 'details', 'tp-leftout-fold', { 'data-tp-leftout': 'true' });
        details.appendChild(textEl(
          doc,
          'summary',
          'tp-leftout-summary',
          t('journal.window.import.takeoutphotos.leftout.trigger', [
            ['quantity', cardinal(leftOutTotal)],
            ['display', formatCount(leftOutTotal)],
          ]),
        ));
        const body = el(doc, 'div', 'tp-leftout-body');
        if (leftOutRows.length > 0) {
          const list = el(doc, 'ul', 'tp-leftout-list');
          leftOutRows.forEach((row) => {
            const li = el(doc, 'li', 'tp-leftout-row', { 'data-tp-leftout-key': row.key });
            const labelWrap = el(doc, 'span', 'tp-leftout-label');
            labelWrap.appendChild(textEl(doc, 'span', null, row.label));
            if (row.note) {
              labelWrap.appendChild(textEl(doc, 'span', 'tp-leftout-note', row.note));
            }
            li.appendChild(labelWrap);
            li.appendChild(textEl(doc, 'strong', 'tp-leftout-count', formatCount(row.count)));
            list.appendChild(li);
          });
          body.appendChild(list);
        }
        body.appendChild(textEl(doc, 'p', 'tp-leftout-footer', t('journal.window.import.takeoutphotos.leftout.footer')));
        details.appendChild(body);
        container.appendChild(details);
      }

      // Actions
      const actions = el(doc, 'div', 'tp-review-actions');
      const canConfirmNow = !state.busy && canConfirmServer && (resuming || selectedCount > 0);
      let confirmLabel;
      if (isLostAckResume) {
        confirmLabel = t('journal.window.import.takeoutphotos.action.finish');
      } else if (resuming) {
        const rem = remainingCount ?? selectedCount;
        confirmLabel = t('journal.window.import.takeoutphotos.action.confirmremaining', [
          ['quantity', cardinal(rem)],
          ['display', formatCount(rem)],
        ]);
      } else {
        confirmLabel = t('journal.window.import.takeoutphotos.action.confirm', [
          ['quantity', cardinal(selectedCount)],
          ['display', formatCount(selectedCount)],
        ]);
      }
      const confirmBtn = textEl(doc, 'button', 'import-primary-btn', confirmLabel, {
        type: 'button',
        'data-tp-action': 'confirm',
      });
      if (!canConfirmNow) {
        confirmBtn.disabled = true;
        confirmBtn.setAttribute('disabled', 'disabled');
      }
      confirmBtn.addEventListener('click', () => {
        if (canConfirmNow) postAction('confirm_import');
      });
      actions.appendChild(confirmBtn);

      if (canCancel) {
        const cancelBtn = textEl(doc, 'button', 'import-secondary-btn', t('journal.window.import.takeoutphotos.action.cancel'), {
          type: 'button',
          'data-tp-action': 'cancel',
        });
        if (state.busy) {
          cancelBtn.disabled = true;
          cancelBtn.setAttribute('disabled', 'disabled');
        }
        cancelBtn.addEventListener('click', () => {
          if (!state.busy) postAction('cancel_run');
        });
        actions.appendChild(cancelBtn);
      }

      container.appendChild(actions);
    }

    function renderConfirmed(container, data) {
      const deviceName = nonEmptyString(data && data.device_name);
      const importId = data && isValidImportId(data.import_id) ? data.import_id : null;

      container.appendChild(textEl(
        doc,
        'h2',
        'tp-review-title',
        t('journal.window.import.takeoutphotos.confirmed.heading'),
        { tabindex: '-1' },
      ));
      const bodyText = deviceName
        ? t('journal.window.import.takeoutphotos.confirmed.bodydevice', [['device', deviceName]])
        : t('journal.window.import.takeoutphotos.confirmed.body');
      container.appendChild(textEl(doc, 'p', 'tp-review-lede', bodyText));

      receiptRecapSentences(data).forEach((line) => {
        container.appendChild(textEl(doc, 'p', 'tp-review-meta', line, { 'data-tp-recap': 'true' }));
      });

      if (!importId && endPoll) {
        container.appendChild(textEl(
          doc,
          'p',
          'tp-review-meta',
          t('journal.window.import.takeoutphotos.confirmed.waitingclaim'),
          { 'data-tp-waiting-claim': 'true' },
        ));
      }

      const actions = el(doc, 'div', 'tp-review-actions');
      if (importId) {
        const viewHref = `/app/import/${importId}`;
        const viewLink = textEl(doc, 'a', 'import-primary-btn', t('journal.window.import.takeoutphotos.action.viewimport'), {
          href: viewHref,
          'data-tp-action': 'view-import',
        });
        viewLink.addEventListener('click', (ev) => {
          if (onOpenImport) {
            ev.preventDefault();
            onOpenImport(importId);
          }
        });
        actions.appendChild(viewLink);
      }
      appendBackButton(actions);
      container.appendChild(actions);
    }

    function renderCancelled(container, data) {
      container.appendChild(textEl(
        doc,
        'h2',
        'tp-review-title',
        t('journal.window.import.takeoutphotos.cancelled.heading'),
        { tabindex: '-1' },
      ));
      const recaps = receiptRecapSentences(data);
      const hasAnyCountField = data && (
        nonNegInt(data.received_count) !== null
        || nonNegInt(data.matched_on_receipt) !== null
        || nonNegInt(data.suppressed_at_receipt) !== null
        || nonNegInt(data.left_out_at_receipt) !== null
      );
      if (recaps.length > 0) {
        recaps.forEach((line) => {
          container.appendChild(textEl(doc, 'p', 'tp-review-line', line, { 'data-tp-recap': 'true' }));
        });
        container.appendChild(textEl(doc, 'p', 'tp-review-lede', t('journal.window.import.takeoutphotos.cancelled.nomore')));
      } else if (hasAnyCountField) {
        container.appendChild(textEl(doc, 'p', 'tp-review-lede', t('journal.window.import.takeoutphotos.cancelled.none')));
      } else {
        container.appendChild(textEl(doc, 'p', 'tp-review-lede', t('journal.window.import.takeoutphotos.cancelled.nomore')));
      }
      const actions = el(doc, 'div', 'tp-review-actions');
      appendBackButton(actions);
      container.appendChild(actions);
    }

    function renderSimpleState(container, headingKey, bodyKey, showRetry) {
      container.appendChild(textEl(doc, 'h2', 'tp-review-title', t(headingKey), { tabindex: '-1' }));
      container.appendChild(textEl(doc, 'p', 'tp-review-lede', t(bodyKey)));
      const actions = el(doc, 'div', 'tp-review-actions');
      if (showRetry) {
        const retryBtn = textEl(doc, 'button', 'import-primary-btn', t('journal.window.import.takeoutphotos.action.tryagain'), {
          type: 'button',
          'data-tp-action': 'retry-load',
        });
        retryBtn.addEventListener('click', () => fetchReview({}));
        actions.appendChild(retryBtn);
      }
      appendBackButton(actions);
      container.appendChild(actions);
    }

    function paint() {
      if (isDead()) return;
      // Tab can move to the back link or disclosure during a range update.
      // Capture that choice before removing the old controls drops focus.
      const active = doc.activeElement;
      const focused = active && root.contains(active) ? active : null;
      const backFocused = focused?.getAttribute('data-tp-action') === 'back';
      const summaryFocused = focused?.tagName === 'SUMMARY';
      const expanded = root.querySelector('details')?.open;
      root.replaceChildren();
      root.setAttribute('data-tp-view', state.view);

      const card = el(doc, 'div', 'tp-review-card');
      appendBackLink(card);

      switch (state.view) {
        case 'loading':
          card.appendChild(textEl(
            doc,
            'p',
            'tp-review-meta',
            t('journal.window.import.visible.text.loading.imports'),
            { role: 'status', 'aria-busy': 'true' },
          ));
          break;
        case 'selection_ready':
          renderSelectionReady(card, state.data);
          break;
        case 'confirmed':
          renderConfirmed(card, state.data);
          break;
        case 'cancelled':
          renderCancelled(card, state.data);
          break;
        case 'stale_link':
          renderSimpleState(
            card,
            'journal.window.import.takeoutphotos.stale.heading',
            'journal.window.import.takeoutphotos.stale.body',
            false,
          );
          break;
        case 'unavailable':
          renderSimpleState(
            card,
            'journal.window.import.takeoutphotos.unavailable.heading',
            'journal.window.import.takeoutphotos.unavailable.body',
            false,
          );
          break;
        case 'load_error':
          renderSimpleState(
            card,
            'journal.window.import.visible.text.couldn.t.load.import.details',
            'journal.window.import.takeoutphotos.updateerror',
            true,
          );
          break;
        case 'idle':
        default:
          renderSimpleState(
            card,
            'journal.window.import.takeoutphotos.idle.heading',
            'journal.window.import.takeoutphotos.idle.body',
            false,
          );
          break;
      }

      root.appendChild(card);
      const details = root.querySelector('details');
      if (expanded && details) details.open = true;
      if (backFocused || summaryFocused) {
        const target = summaryFocused && details ? 'summary' : '[data-tp-action="back"]';
        root.querySelector(target)?.focus({ preventScroll: true });
      }
    }

    const controller = {
      dispose() {
        disposed = true;
        endReturn();
        requestSeq += 1;
        stopPoll();
        lookFor(null);
      },
      refresh() {
        return fetchReview({});
      },
      getState() {
        return {
          view: state.view,
          reviewId: state.reviewId,
          busy: state.busy,
          staleNotice: state.staleNotice,
          actionError: Boolean(state.actionError),
        };
      },
    };

    ctx.onDispose(() => controller.dispose());

    activeMount = controller;
    fetchReview({});
    return controller;
  }

  global.TakeoutPhotosReview = Object.freeze({
    parseReviewHash,
    reviewUrl,
    isValidReviewId,
    isValidImportId,
    collectLeftOutRows,
    mount,
    unmount,
  });
})(typeof window !== 'undefined' ? window : globalThis);
