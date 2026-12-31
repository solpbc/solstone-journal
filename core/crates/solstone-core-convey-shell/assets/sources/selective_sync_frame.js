// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Shared selective-sync frame primitives for `/app/sources/` sync rows and
// `/app/sources/<source>` detail views (used by Email and Photos Library).
//
// Registering a detail view:
//   window.SolSelectiveSync.registerDetail('photos', { mount(ctx, root, frame) })
//
// All DOM construction avoids innerHTML and reads owner copy from JournalI18n.

(function (global) {
  'use strict';

  const details = new Map();
  const RANGE_ORDER = Object.freeze(['30d', '6m', '1y', 'all', 'none']);
  const WIDEN_ORDER = Object.freeze(['30d', '6m', '1y', 'all']);

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function monthNames() {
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

  function rangeLabel(range) {
    switch (range) {
      case '30d': return t('journal.window.sources.selective.range.thirty.days');
      case '6m': return t('journal.window.sources.selective.range.six.months');
      case '1y': return t('journal.window.sources.selective.range.one.year');
      case 'all': return t('journal.window.sources.selective.range.all');
      case 'none': return t('journal.window.sources.selective.range.none');
      default: return String(range || '');
    }
  }

  function parseIsoMs(iso) {
    if (typeof iso !== 'string' || !iso.trim()) return null;
    const ms = Date.parse(iso);
    return Number.isFinite(ms) ? ms : null;
  }

  // Null when formatDate leaves the date to this view.
  function localDate(ms, timeZone, options) {
    try {
      return global.JournalI18n.formatDate(ms, { ...options, timeZone });
    } catch (_) {
      return global.JournalI18n.formatDate(ms, { ...options, timeZone: 'UTC' });
    }
  }

  function formatMonthYear(value, timeZone = global.JournalClock?.zone?.() || undefined) {
    if (typeof value !== 'string' || !value.trim()) return '';
    const trimmed = value.trim();
    const ym = /^(\d{4})-(\d{2})(?:-\d{2})?$/.exec(trimmed);
    const months = monthNames();
    if (ym) {
      const m = Number(ym[2]);
      if (m >= 1 && m <= 12) {
        return localDate(Date.UTC(Number(ym[1]), m - 1), 'UTC', { month: 'long', year: 'numeric' })
          || months[m - 1] + ' ' + ym[1];
      }
    }
    const ms = parseIsoMs(trimmed);
    if (ms === null) return '';
    const local = localDate(ms, timeZone, { month: 'long', year: 'numeric' });
    if (local) return local;
    try {
      const parts = new Intl.DateTimeFormat('en-US', {
        timeZone: timeZone,
        year: 'numeric',
        month: 'numeric',
      }).formatToParts(new Date(ms));
      const y = parts.find((p) => p.type === 'year');
      const m = parts.find((p) => p.type === 'month');
      if (y && m) {
        const idx = Number(m.value) - 1;
        if (idx >= 0 && idx < 12) return months[idx] + ' ' + y.value;
      }
    } catch (_) {
      // fall through
    }
    const d = new Date(ms);
    return months[d.getUTCMonth()] + ' ' + d.getUTCFullYear();
  }

  function formatFullDate(value, timeZone = global.JournalClock?.zone?.() || undefined) {
    if (typeof value !== 'string' || !value.trim()) return '';
    const trimmed = value.trim();
    const ymd = /^(\d{4})-(\d{2})-(\d{2})$/.exec(trimmed);
    const months = monthNames();
    if (ymd) {
      const m = Number(ymd[2]);
      const day = Number(ymd[3]);
      if (m >= 1 && m <= 12 && day >= 1 && day <= 31) {
        return localDate(Date.UTC(Number(ymd[1]), m - 1, day), 'UTC', { month: 'long', day: 'numeric', year: 'numeric' })
          || months[m - 1] + ' ' + day + ', ' + ymd[1];
      }
    }
    const ms = parseIsoMs(trimmed);
    if (ms === null) return '';
    const local = localDate(ms, timeZone, { month: 'long', day: 'numeric', year: 'numeric' });
    if (local) return local;
    try {
      const parts = new Intl.DateTimeFormat('en-US', {
        timeZone: timeZone,
        year: 'numeric',
        month: 'numeric',
        day: 'numeric',
      }).formatToParts(new Date(ms));
      const y = parts.find((p) => p.type === 'year');
      const m = parts.find((p) => p.type === 'month');
      const d = parts.find((p) => p.type === 'day');
      if (y && m && d) {
        const idx = Number(m.value) - 1;
        if (idx >= 0 && idx < 12) return months[idx] + ' ' + Number(d.value) + ', ' + y.value;
      }
    } catch (_) {
      // fall through
    }
    const dt = new Date(ms);
    return months[dt.getUTCMonth()] + ' ' + dt.getUTCDate() + ', ' + dt.getUTCFullYear();
  }

  function firstUncoveredRange(ranges) {
    for (let i = 0; i < WIDEN_ORDER.length; i += 1) {
      const key = WIDEN_ORDER[i];
      const est = ranges && ranges[key];
      if (est && !est.covered) return key;
    }
    return 'all';
  }

  function hasUncoveredWidenRange(ranges) {
    return WIDEN_ORDER.some((key) => ranges && ranges[key] && !ranges[key].covered);
  }

  function formatCount(value) {
    const n = Number(value);
    if (!Number.isFinite(n)) return '0';
    try {
      return new Intl.NumberFormat(global.JournalI18n.formatLocale || 'en-US', { numberingSystem: 'latn' }).format(Math.trunc(n));
    } catch (_) {
      return String(Math.trunc(n));
    }
  }

  function formatRetryTime(iso, nowMs, timeZone) {
    if (typeof iso !== 'string' || !iso.trim()) return '';
    const ms = Date.parse(iso);
    if (!Number.isFinite(ms)) return '';
    const tz = timeZone || global.JournalClock?.zone?.() || undefined;
    const ref = typeof nowMs === 'number' && Number.isFinite(nowMs) ? nowMs : Date.now();
    try {
      const targetDay = ymd(ms, tz);
      const nowDay = ymd(ref, tz);
      const sameDay = targetDay.y === nowDay.y && targetDay.m === nowDay.m && targetDay.d === nowDay.d;
      const opts = sameDay
        ? { hour: 'numeric', minute: '2-digit', timeZone: tz }
        : { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit', timeZone: tz };
      const local = localDate(ms, tz, opts);
      if (local) return local;
      return new Intl.DateTimeFormat('en-US', opts).format(new Date(ms)).toLowerCase();
    } catch (_) {
      return formatShortDate(iso, timeZone);
    }
  }

  function formatShortDate(iso, timeZone = global.JournalClock?.zone?.() || undefined) {
    if (typeof iso !== 'string' || !iso.trim()) return '';
    const ms = Date.parse(iso);
    if (!Number.isFinite(ms)) return '';
    try {
      const opts = { month: 'short', day: 'numeric', year: 'numeric' };
      const local = localDate(ms, timeZone, opts);
      if (local) return local;
      if (timeZone) opts.timeZone = timeZone;
      return new Intl.DateTimeFormat('en-US', opts).format(new Date(ms)).toLowerCase();
    } catch (_) {
      return new Date(ms).toISOString().slice(0, 10);
    }
  }

  function formatDateTime(value, timeZone = global.JournalClock?.zone?.() || undefined) {
    const date = new Date(value);
    return global.JournalI18n.formatDate(date, {
      year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: '2-digit', second: '2-digit', timeZone,
    }) || date.toLocaleString(global.JournalI18n?.formatLocale, { timeZone });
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

  function elapsed(id, count) {
    return t(id, [['quantity', global.JournalI18n.cardinalQuantity(count)], ['count', String(count)]]);
  }

  function relativeTime(value, nowMs, timeZone) {
    const then = typeof value === 'number' ? value : parseIsoMs(value);
    if (then === null) return '';
    const nowRef = typeof nowMs === 'number' ? nowMs : Date.now();
    const tz = timeZone || global.JournalClock?.zone?.() || undefined;
    const delta = nowRef - then;
    if (delta < 60000) return t('journal.window.shared.status.pane.visible.text.just.now');
    const minutes = Math.floor(delta / 60000);
    if (minutes < 60) return elapsed('journal.window.shared.status.pane.age.elapsed.minute', minutes);
    const hours = Math.floor(delta / 3600000);
    if (hours < 24) return elapsed('journal.window.shared.status.pane.age.elapsed.hour', hours);
    const now = ymd(nowRef, tz);
    const day = ymd(then, tz);
    const prev = previousDay(now.y, now.m, now.d);
    if (day.y === prev.y && day.m === prev.m && day.d === prev.d) return t('journal.window.date.yesterday');
    const local = localDate(then, tz, { month: 'long', day: 'numeric', year: day.y === now.y ? undefined : 'numeric' });
    if (local) return local;
    const months = monthNames();
    const month = months[day.m - 1];
    if (day.y === now.y) return month + ' ' + day.d;
    return month + ' ' + day.d + ', ' + day.y;
  }

  function el(doc, tag, className, attrs) {
    const node = doc.createElement(tag);
    if (className) node.className = className;
    if (attrs) {
      Object.keys(attrs).forEach((k) => {
        if (attrs[k] !== undefined && attrs[k] !== null) node.setAttribute(k, String(attrs[k]));
      });
    }
    return node;
  }

  function text(doc, tag, className, value, attrs) {
    const node = el(doc, tag, className, attrs);
    node.textContent = value == null ? '' : String(value);
    return node;
  }

  function link(doc, className, label, href, attrs) {
    const node = text(doc, 'a', className, label, attrs);
    node.setAttribute('href', href);
    return node;
  }

  function stateSpec(state) {
    switch (state) {
      case 'on':
        return { cls: 'ss-pill st-on', label: t('journal.window.sources.selective.state.on') };
      case 'setting_up':
        return { cls: 'ss-pill st-setup', label: t('journal.window.sources.selective.state.setting.up') };
      case 'needs_attention':
        return { cls: 'ss-pill st-attn', label: t('journal.window.sources.selective.state.needs.attention') };
      case 'off':
        return { cls: 'ss-pill st-off', label: t('journal.window.sources.selective.state.off') };
      case 'paused':
        return { cls: 'ss-pill st-off', label: t('journal.window.sources.selective.state.paused') };
      case 'unavailable':
        return { cls: 'ss-pill st-off', label: t('journal.window.sources.selective.state.unavailable') };
      case 'ready_to_set_up':
      default:
        return { cls: 'ss-pill', label: t('journal.window.sources.selective.state.ready') };
    }
  }

  function renderStatePill(doc, state) {
    const spec = stateSpec(state);
    const pill = text(doc, 'span', spec.cls, spec.label);
    pill.setAttribute('data-state', state || 'ready_to_set_up');
    return pill;
  }

  function renderLeftOutDisclosure(doc, opts) {
    const fold = el(doc, 'details', 'ss-fold');
    if (opts.foldId) fold.setAttribute('data-fold-id', String(opts.foldId));
    if (opts.open) {
      fold.open = true;
      fold.setAttribute('open', '');
    }
    if (typeof opts.onToggle === 'function') {
      fold.addEventListener('toggle', () => {
        opts.onToggle(Boolean(fold.open));
      });
    }
    const summaryAttrs = opts.focusKey ? { 'data-focus-key': String(opts.focusKey) } : null;
    fold.appendChild(text(doc, 'summary', null, opts.summary, summaryAttrs));
    const body = el(doc, 'div', 'ss-fold-body');
    if (Array.isArray(opts.items) && opts.items.length > 0) {
      const list = el(doc, 'ul', 'ss-reason-list');
      opts.items.forEach((item) => {
        const li = el(doc, 'li', null);
        li.appendChild(text(doc, 'span', null, item.label));
        li.appendChild(text(doc, 'b', null, formatCount(item.count)));
        list.appendChild(li);
      });
      body.appendChild(list);
    }
    if (opts.note) {
      body.appendChild(text(doc, 'p', 'ss-fold-note', opts.note));
    }
    fold.appendChild(body);
    return fold;
  }

  // Shared `/app/sources/` row inside the `syncs` band for selective-sync sources.
  function renderSyncRow(doc, opts) {
    const rowCls = opts.unavailable
      ? 'sources-sync-row sources-sync-unavailable'
      : 'sources-sync-row sources-sync-selective';
    const row = el(doc, 'li', rowCls);
    row.setAttribute('data-sync', opts.id);

    const top = el(doc, 'div', 'ss-sync-top');
    const idBox = el(doc, 'div', 'ss-sync-id');
    idBox.appendChild(text(doc, 'strong', 'sources-sync-name', opts.name));
    if (opts.subtitle) {
      idBox.appendChild(text(doc, 'span', 'ss-sync-acct', opts.subtitle));
    }
    top.appendChild(idBox);
    top.appendChild(renderStatePill(doc, opts.state));
    row.appendChild(top);

    if (opts.statusText || opts.statusLink) {
      const meta = el(doc, 'div', 'ss-sync-meta');
      if (opts.statusText) {
        meta.appendChild(text(doc, 'span', 'sources-sync-status', opts.statusText));
      }
      if (opts.statusLink) {
        // The line breaks after the dot, not inside the link or before the dot.
        if (opts.statusText) meta.appendChild(text(doc, 'span', 'sources-sync-sep', '\u00a0· '));
        meta.appendChild(link(doc, 'ss-inline-link', String(opts.statusLink.label).replaceAll(' ', '\u00a0'), opts.statusLink.href));
      }
      row.appendChild(meta);
    }

    if (opts.leftOut && opts.leftOut.total > 0) {
      row.appendChild(renderLeftOutDisclosure(doc, opts.leftOut));
    }

    if (opts.actionLabel && opts.actionHref) {
      const actions = el(doc, 'div', 'ss-sync-actions');
      const linkCls = ['ss-action-link', 'sources-sync-action-' + opts.id];
      if (opts.actionTone === 'accent') linkCls.push('accent');
      if (opts.actionTone === 'attn') linkCls.push('attn');
      if (opts.unavailable) linkCls.push('sources-sync-unavailable-' + opts.id);
      actions.appendChild(link(doc, linkCls.join(' '), opts.actionLabel, opts.actionHref));
      row.appendChild(actions);
    }

    return row;
  }

  // Shared `/app/sources/<source>` detail shell card:
  // `< sources` back link, title + optional subtitle + canon state pill, optional lede.
  function renderDetailShell(doc, opts) {
    const card = el(doc, 'section', 'sources-detail-card');
    const backHref = opts.backHref || '/app/sources/';
    const backLabel = opts.backLabel || t('journal.window.sources.selective.back.sources');
    card.appendChild(link(doc, 'ss-back-link', '\u2039 ' + backLabel, backHref));

    const head = el(doc, 'div', 'ss-detail-head');
    const left = el(doc, 'div', 'ss-detail-head-l');
    left.appendChild(text(doc, 'h1', 'page-title', opts.title));
    if (opts.subtitle) {
      left.appendChild(text(doc, 'span', 'ss-detail-sub', opts.subtitle));
    }
    head.appendChild(left);
    head.appendChild(renderStatePill(doc, opts.state));
    card.appendChild(head);

    if (opts.lede) {
      card.appendChild(text(doc, 'p', 'ss-detail-lede', opts.lede));
    }

    const body = el(doc, 'div', 'ss-detail-body');
    card.appendChild(body);
    return { card, body };
  }

  function renderNotice(doc, opts) {
    const cls = opts.tone ? 'ss-notice ' + opts.tone : 'ss-notice';
    const role = opts.tone === 'err' ? 'alert' : 'status';
    const box = el(doc, 'div', cls, { role: role, 'aria-live': opts.tone === 'err' ? 'assertive' : 'polite' });
    if (opts.text) {
      box.appendChild(text(doc, 'span', null, opts.text));
    }
    if (Array.isArray(opts.children)) {
      opts.children.forEach((child) => { if (child) box.appendChild(child); });
    }
    return box;
  }

  function renderProgress(doc, opts) {
    const wrap = el(doc, 'div', 'ss-progress');
    const track = el(doc, 'div', opts.paused ? 'ss-prog-track paused' : 'ss-prog-track', {
      role: 'progressbar',
      'aria-valuemin': '0',
      'aria-valuemax': String(Math.max(0, Number(opts.max) || 0)),
      'aria-valuenow': String(Math.max(0, Number(opts.value) || 0)),
    });
    const pct = opts.max > 0 ? Math.min(100, Math.max(0, Math.round((opts.value / opts.max) * 100))) : 0;
    const fill = el(doc, 'div', 'ss-prog-fill');
    if (fill.style) fill.style.width = pct + '%';
    fill.setAttribute('data-pct', String(pct));
    track.appendChild(fill);
    wrap.appendChild(track);
    if (opts.label) {
      wrap.appendChild(text(doc, 'p', 'ss-prog-label', opts.label));
    }
    return wrap;
  }

  // Canonical 5-range picker (`from before today`).
  function renderRangeChooser(doc, opts) {
    const sec = el(doc, 'section', 'ss-choice-sec');
    sec.appendChild(text(doc, 'h2', null, opts.heading || t('journal.window.sources.selective.range.heading')));
    if (opts.intro) {
      sec.appendChild(text(doc, 'p', 'ss-detail-lede', opts.intro));
    }
    const list = el(doc, 'div', 'ss-choice-list', { role: 'radiogroup', 'aria-label': opts.heading || t('journal.window.sources.selective.range.heading') });

    (opts.options || []).forEach((opt) => {
      const selected = opts.selected === opt.value;
      const cls = ['ss-choice-row'];
      if (selected) cls.push('sel');
      if (opt.covered) cls.push('covered');

      const label = el(doc, 'label', cls.join(' '));
      label.setAttribute('data-range', opt.value);

      const left = el(doc, 'span', 'ss-choice-row-l');
      const input = el(doc, 'input', null, {
        type: 'radio',
        name: opts.name || 'ss-range',
        value: opt.value,
      });
      input.checked = selected;
      if (selected) input.setAttribute('checked', 'checked');
      if (opt.disabled) {
        input.disabled = true;
        input.setAttribute('disabled', 'disabled');
      }
      input.addEventListener('change', () => {
        if (!opt.disabled && typeof opts.onChange === 'function') opts.onChange(opt.value);
      });
      left.appendChild(input);

      const titleWrap = el(doc, 'span', null);
      titleWrap.appendChild(text(doc, 'span', 'ss-choice-row-t', opt.label));
      if (opt.subLabel) {
        titleWrap.appendChild(text(doc, 'span', 'ss-choice-row-d', opt.subLabel));
      }
      left.appendChild(titleWrap);
      label.appendChild(left);

      const right = el(doc, 'span', 'ss-choice-row-r');
      if (opt.rightPrimary) {
        right.appendChild(text(doc, 'span', opt.rightDelta ? 'ss-choice-delta-tag' : null, opt.rightPrimary));
      }
      if (opt.rightSub) {
        right.appendChild(text(doc, 'span', 'ss-choice-sub-tag', opt.rightSub));
      }
      label.appendChild(right);
      list.appendChild(label);
    });

    sec.appendChild(list);
    if (opts.helperNote) {
      sec.appendChild(text(doc, 'p', 'ss-helper-note', opts.helperNote));
    }
    return sec;
  }

  // Shared 3-unit processing estimate band (solstone's own units only, never money).
  function renderEstimateBand(doc, opts) {
    const band = el(doc, 'section', 'ss-est-band');
    band.appendChild(text(doc, 'h2', null, opts.heading || t('journal.window.sources.selective.estimate.heading')));
    if (opts.isZero) {
      band.appendChild(text(doc, 'p', 'ss-est-zero', opts.zeroLine));
    } else {
      const units = el(doc, 'div', 'ss-est-units');
      (opts.units || []).forEach((u) => {
        const box = el(doc, 'div', 'ss-est-unit');
        box.appendChild(text(doc, 'span', 'ss-est-num', u));
        units.appendChild(box);
      });
      band.appendChild(units);
    }
    if (Array.isArray(opts.glossNodes) && opts.glossNodes.length > 0) {
      const gloss = el(doc, 'div', 'ss-est-gloss');
      opts.glossNodes.forEach((node) => { if (node) gloss.appendChild(node); });
      band.appendChild(gloss);
    }
    return band;
  }

  function renderFactsList(doc, rows) {
    const dl = el(doc, 'dl', 'ss-facts-dl');
    (rows || []).forEach((row) => {
      if (!row) return;
      const item = el(doc, 'div', null);
      if (row.key) item.setAttribute('data-fact', row.key);
      item.appendChild(text(doc, 'dt', null, row.label));
      const dd = el(doc, 'dd', null);
      dd.appendChild(text(doc, 'span', null, row.value));
      if (row.sub) {
        dd.appendChild(text(doc, 'span', 'ss-fact-sub', row.sub));
      }
      item.appendChild(dd);
      dl.appendChild(item);
    });
    return dl;
  }

  // Accessible confirmation modal mounted onto root (automatically cleaned up on view dispose).
  function openConfirmModal(doc, ctx, mountTarget, opts) {
    const prevFocus = doc.activeElement;
    const wrap = el(doc, 'div', 'ss-modal-wrap', { 'data-modal': opts.id || 'confirm' });
    const dialog = el(doc, 'div', 'ss-modal', {
      role: 'dialog',
      'aria-modal': 'true',
      'aria-labelledby': 'ss-modal-title',
    });
    dialog.appendChild(text(doc, 'h2', null, opts.title, { id: 'ss-modal-title' }));
    let bodyContainer = null;
    if (Array.isArray(opts.bodyNodes)) {
      bodyContainer = el(doc, 'div', 'ss-modal-body');
      opts.bodyNodes.forEach((node) => { if (node) bodyContainer.appendChild(node); });
      dialog.appendChild(bodyContainer);
    } else {
      bodyContainer = text(doc, 'p', null, opts.body);
      dialog.appendChild(bodyContainer);
    }

    const actions = el(doc, 'div', 'ss-act-row');
    const cancelBtn = text(doc, 'button', 'ss-btn', opts.cancelLabel || t('journal.window.sources.selective.action.cancel'), { type: 'button', 'data-modal-cancel': 'true' });
    const confirmCls = opts.danger ? 'ss-btn danger' : 'ss-btn pri';
    const confirmBtn = text(doc, 'button', confirmCls, opts.confirmLabel, { type: 'button', 'data-modal-confirm': 'true' });
    actions.appendChild(cancelBtn);
    actions.appendChild(confirmBtn);
    dialog.appendChild(actions);
    wrap.appendChild(dialog);

    let closed = false;
    let offKey = null;
    function close(restoreFocus) {
      if (closed) return;
      closed = true;
      if (offKey) offKey();
      if (wrap.parentNode) wrap.parentNode.removeChild(wrap);
      if (restoreFocus && prevFocus && typeof prevFocus.focus === 'function') {
        prevFocus.focus();
      }
    }

    // Once the owner has confirmed, there is nothing left to call off until the
    // request has ended.
    let sending = false;
    function hold(button, on) {
      if (on) button.setAttribute('disabled', 'disabled');
      else button.removeAttribute('disabled');
      button.disabled = on;
    }
    function dismiss() {
      if (sending) return;
      close(true);
      if (typeof opts.onCancel === 'function') opts.onCancel();
    }

    cancelBtn.addEventListener('click', dismiss);
    confirmBtn.addEventListener('click', () => {
      if (sending) return;
      hold(confirmBtn, true);
      if (typeof opts.onConfirm === 'function') {
        sending = true;
        hold(cancelBtn, true);
        Promise.resolve(opts.onConfirm(close)).catch(() => {}).then(() => {
          sending = false;
          hold(cancelBtn, false);
          hold(confirmBtn, false);
        });
      } else {
        close(false);
      }
    });
    wrap.addEventListener('click', (event) => {
      if (event.target === wrap) dismiss();
    });
    if (ctx && typeof ctx.on === 'function') {
      offKey = ctx.on(doc, 'keydown', (event) => {
        if (event.key === 'Escape') dismiss();
      });
    }
    mountTarget.appendChild(wrap);
    if (typeof cancelBtn.focus === 'function') cancelBtn.focus();
    return { close, wrap, bodyContainer, confirmBtn, cancelBtn };
  }

  // Runs `read` again and again while the page is in use, and never a second
  // time while the first is still out: on a slow link they would pile up, and
  // each answer would arrive with a newer one already asked for.
  function pollWith(ctx, read, ms) {
    let out = false;
    return ctx.visibleInterval(async () => {
      if (out) return;
      out = true;
      try {
        await read();
      } finally {
        out = false;
      }
    }, ms);
  }

  // Key-based sources can still send when the comparison read fails.
  function keySourceChanges(ctx, { state, readStatus, fetchStatus, repaint, release, follow }) {
    const BEFORE_BOUNDS = { firstByteMs: 10000, stallMs: 10000 };
    const unconfirmed = new Map();
    let changing = 0;
    let owed = false;
    let nextAction = 0;
    let noticeOwner = 0;

    function confirmFrom(source, read) {
      unconfirmed.forEach((change, subject) => {
        if (change.read !== source || !change.shown || !change.shown(read)) return;
        unconfirmed.delete(subject);
        global.SolWrites.settled(ctx, subject);
        change.saved();
      });
    }

    function actionNotice({ clear = true } = {}) {
      const action = ++nextAction;
      // A facet normally has its own message. It takes over the shared
      // notice only if it actually needs to use it.
      if (clear) {
        noticeOwner = action;
        state.actionError = '';
      }
      return (text = '') => {
        if (action < noticeOwner || (!text && action !== noticeOwner)) return;
        noticeOwner = action;
        state.actionError = text;
      };
    }

    async function readAgain(fresh = false) {
      if (changing) owed = true;
      else if (!ctx.disposed) await fetchStatus(true, fresh || owed);
    }

    // What is so right before a change goes, which can be newer than what is
    // drawn. It answers also when the page has gone, so the change can end.
    const readBefore = () => readStatus(true, global.SolWrites.page(),
      { scope: 'shell', bounds: BEFORE_BOUNDS, retry: false }).catch(() => null);

    // Sends one change. The journal can make it and then lose the reply or
    // answer with an error, so where a read can tell, it does. `shown` gets
    // what was so before the change if it is `compared` with that, or null when
    // no read said so, and with `anew` each press is a change of its own.
    async function make(change) {
      const { subject, read = readStatus } = change;
      let shown = null;
      async function take(result, focusIds) {
        if (ctx.disposed || result.state === 'dropped') return;
        let saved = result.state === 'saved';
        // An answer that it is already so, or that only part was done.
        const doubt = saved ? change.partly && result.value && change.partly(result.value)
          : result.state === 'refused' && change.already && change.already(result.error);
        if (doubt) saved = await read(true).then(shown, () => false);
        if (result.state === 'unconfirmed') unconfirmed.set(subject, { ...change, read, shown });
        else if (result.state !== 'not_sent') unconfirmed.delete(subject);
        if (saved) {
          change.saved(result.value, result.error);
          if (read === readStatus && (!shown || !shown(state.data))) {
            state.statusSeq += 1;
            state.data = { ...state.data, ...change.becomes };
            // It is made, whatever becomes of this read.
            await readStatus(true).catch(() => {});
          }
        } else {
          const reason = result.error && result.error.payload && result.error.payload.error;
          change.say(global.SolWrites.unsettledText(result.state) || reason || change.failure);
        }
        repaint(focusIds && focusIds[saved ? 'saved' : 'failed']);
        follow(result.state);
      }
      const settle = () => {
        let before = null;
        shown = change.shown && ((data) => change.shown(data, before));
        return global.SolWrites.settle(ctx, {
          subject,
          intent: change.intent,
          kind: change.kind,
          refused: typeof change.refused === 'function' ? (error) => change.refused(error, before) : change.refused,
          ...(change.compared ? { first: async (end) => {
            // A doubt about an earlier one must not settle this one.
            unconfirmed.delete(subject);
            before = await readBefore();
            if (ctx.disposed) end({ state: 'not_sent' });
          } } : {}),
          send: () => {
            unconfirmed.delete(subject);
            return ctx.read(change.url, { ...change.request, noAuthRedirect: true });
          },
          ...(shown ? { check: () => read(true), shown } : {}),
          late: (answer) => take(answer),
        });
      };
      let result = await settle();
      // The one before was made after all, and this press asks for one of its own.
      if (change.anew && result.earlier && !ctx.disposed && !state.data.syncing) result = await settle();
      if (ctx.disposed) return;
      state.busy = false;
      release();
      await take(result, change.focus || {});
    }

    async function send(change) {
      changing += 1;
      try { await make(change); } finally { changing -= 1; }
      if (owed && !changing) await readAgain();
    }

    return {
      send, confirmFrom, readAgain, actionNotice,
      reading() { owed = false; },
      pending: (subject) => unconfirmed.has(subject),
    };
  }

  // The changes a source's page makes. The journal can make one and then lose
  // the reply, or answer with an error, so none is called failed before the
  // saved state has been read. `readSaved` reads what the page draws from.
  // `words` has the owner's words for an answer that brings none of its own.
  function sourceChanges(ctx, { readSaved, words: pageWords }) {
    // Those nothing has confirmed yet, by subject. A later read can.
    const open = new Map();
    // Changes on their way. The page leaves its read on return to them, so the
    // last to end makes it.
    const out = new Set();
    let owed = false;
    let reads = 0;
    // The newest change. The page's words are about that one.
    let newest = null;
    ctx.onReturn(() => { owed = out.size > 0; });

    function confirmBy(read, change, subject) {
      if (!change.shown(read)) return undefined;
      open.delete(subject);
      global.SolWrites.settled(ctx, subject);
      return change.saved(read);
    }

    // `shown` tells whether what `check` read shows this change; it has to be
    // false for what was there before. `take` keeps the state a reply brings.
    // `ends` lets go of the page's controls. `saved` draws it as done, from the
    // reply or from that read, and `failed` that it isn't. `already` are refusals
    // that say it was so before, and `sure` those that can't follow a change that
    // was made: they are told without another read.
    //
    // `saved` is also told how things stand by then:
    //   newest  no other change has gone from this page since: the words on it
    //           are about this one
    //   read    what `check` has read since the reply, when that came too late to
    //           be drawn: `take` isn't called with it, and only what it says of
    //           the change itself still holds
    //   stands  false when that read shows that it isn't so any more
    //
    // `first` is for what is done anew each time, such as a check. It reads what
    // is there right before the change goes, for `shown` to compare with, and is
    // answered also when the view has gone. Without that nothing goes. It is told
    // whether the owner had to be `asked` before this change could go. With
    // `again` a press goes also when the one before it was made after all.
    // `intent` stands for a body that mustn't be kept.
    async function send({
      subject, kind, repeatable, url, method = 'POST', body, intent = JSON.stringify([method, url, body]),
      refused, already = () => false, sure = () => false, first = null, again = false,
      check = readSaved, shown, take, saved, failed, words = pageWords,
      limitMs, ends = () => {},
    }) {
      // Once, before anything is drawn: a late answer must not end the turn of
      // the change the owner has made since.
      let over = false;
      function end() {
        if (over) return;
        over = true;
        out.delete(end);
        ends();
      }

      const prior = newest;
      newest = end;
      const tell = (answer, more) => saved(answer, { newest: newest === end, stands: true, ...more });

      let before = null;
      let unsent = false;
      let asked = false;
      const holds = shown && ((now) => (!first || before !== null) && shown(now, before));
      let read = null;
      const look = async () => {
        read = await check();
        return read;
      };
      async function draw({ state, value, error, earlier }) {
        if (ctx.disposed || state === 'dropped') return;
        if (unsent) state = 'not_sent';
        // Nothing of this press went, so what is open is still the one before it.
        const older = state === 'unconfirmed' && first && before === null;
        if (!older) open.delete(subject);
        else if (newest === end) newest = prior;
        if (state === 'saved') {
          end();
          if (earlier && value) {
            await anew(value);
            return;
          }
          if (value && take) take(value);
          await tell(value || read);
          return;
        }
        if (state === 'refused') {
          // What the owner asked for may be so already, from another window.
          const there = already(error) || (Boolean(shown) && !sure(error) && await look().then(holds, () => false));
          if (ctx.disposed) return;
          if (there) {
            end();
            global.SolWrites.settled(ctx, subject);
            await tell(read);
            return;
          }
        }
        end();
        if (state === 'unconfirmed' && shown && !older) open.set(subject, { check, shown: holds, saved: tell });
        failed(global.SolWrites.unsettledText(state) || error.serverMessage, error, state);
      }

      // For a reply that nobody was waiting for any more. This page or another
      // window can have changed more since, so the state is read once more, now or
      // with the page's next read.
      async function anew(value) {
        const change = {
          check,
          shown: () => true,
          saved: (now) => tell(value, { read: now, stands: !shown || holds(now) }),
        };
        open.set(subject, change);
        if (global.solContinuity.resting()) return;
        const now = await check().catch(() => null);
        if (now && !ctx.disposed && open.get(subject) === change) await confirmBy(now, change, subject);
      }

      async function late(answer) {
        if (ctx.disposed || answer.state === 'dropped') return;
        if (answer.state === 'saved' && answer.value) await anew(answer.value);
        else if (newest === end) await draw(answer);
        else open.delete(subject);
      }

      const request = { method, noAuthRedirect: true };
      if (body !== undefined) {
        request.headers = { 'Content-Type': 'application/json' };
        request.body = JSON.stringify(body);
      }
      const settle = () => global.SolWrites.settle(ctx, {
        subject,
        intent,
        kind,
        repeatable,
        refused: (error) => unsent || global.writeOutcome(error, { refused }) === 'refused',
        limitMs,
        ...(shown ? { check: look, shown: holds } : {}),
        ...(first ? { first: async (_, how) => { asked = Boolean(how && how.asked); } } : {}),
        send: async () => {
          if (first) {
            unsent = true;
            const found = await first({ asked }).catch(() => null);
            if (!found || over || ctx.disposed || global.solDashboardLock?.covered) {
              throw new global.ApiError({
                status: 0, url, reasonCode: 'not_sent', serverMessage: global.SolWrites.unsettledText('not_sent'),
              });
            }
            before = found;
            unsent = false;
          }
          return ctx.read(url, request).catch((error) => {
            const text = error && error.payload ? words(error) : '';
            if (text) error.serverMessage = text;
            throw error;
          });
        },
        late,
      });
      out.add(end);
      let result = await settle();
      if (again && result.earlier && !ctx.disposed) result = await settle();
      await draw(result);
      out.delete(end);
      // A change in doubt is remembered, but not what was sent for it.
      delete request.body;
      if (!owed || out.size || ctx.disposed) return;
      owed = false;
      if (global.solContinuity.resting()) return;
      lookAgain().then((unread) => (unread ? readSaved() : undefined)).catch(() => {});
    }

    // For those the page's own read can't show. Answers whether that is still
    // to be made: drawing one of them as done can have made it.
    async function lookAgain() {
      const before = reads;
      await Promise.all(Array.from(open, ([subject, change]) => (change.check === readSaved
        ? undefined
        : change.check().then((read) => (!ctx.disposed && open.get(subject) === change
          ? confirmBy(read, change, subject)
          : undefined), () => {}))));
      return reads === before;
    }

    return {
      send,
      lookAgain,
      // Told what the page's own read shows.
      seen(read) {
        owed = false;
        reads += 1;
        open.forEach((change, subject) => {
          if (change.check === readSaved) confirmBy(read, change, subject);
        });
      },
    };
  }

  // Redrawing replaces the control the owner is on. Called before it, this
  // answers with a function that puts focus and caret back on the same control
  // afterwards, if it is still there.
  function holdFocus(doc, root) {
    const active = doc.activeElement;
    if (!active || typeof active.getAttribute !== 'function') return () => {};
    const marks = (node) => ['id', 'name', 'type', 'data-action', 'data-email-action']
      .map((name) => node.getAttribute(name))
      .concat(node.getAttribute('type') === 'radio' || node.getAttribute('type') === 'checkbox' ? node.getAttribute('value') : '')
      .join('\n');
    const mark = marks(active);
    const alike = () => Array.from(root.querySelectorAll(active.tagName.toLowerCase())).filter((node) => marks(node) === mark);
    const at = alike().indexOf(active);
    if (at < 0) return () => {};
    const { selectionStart, selectionEnd } = active;
    return () => {
      const again = alike()[at];
      if (!again || again === doc.activeElement) return;
      again.focus({ preventScroll: true });
      if (typeof selectionStart === 'number' && typeof again.setSelectionRange === 'function') {
        try { again.setSelectionRange(selectionStart, selectionEnd); } catch (_) {}
      }
    };
  }

  // With `dated`, always a date, for a sentence that expects one: "expires on
  // tomorrow" doesn't read.
  function formatDayKey(raw, timeZone, { dated = false } = {}) {
    if (typeof raw !== 'string' || !raw.trim()) return '';
    const trimmed = raw.trim();
    let key = null;
    const compact = /^(\d{8})$/.exec(trimmed);
    if (compact) key = compact[1];
    else {
      const dashed = /^(\d{4})-(\d{2})-(\d{2})/.exec(trimmed);
      if (dashed) key = dashed[1] + dashed[2] + dashed[3];
    }
    if (!key) return '';
    const dayText = dated ? global.JournalFormat?.dayFull : global.JournalFormat?.day;
    if (typeof dayText === 'function') {
      try {
        return global.JournalI18n.dateInSentence(dayText(key));
      } catch (_) {}
    }
    const y = Number(key.slice(0, 4));
    const m = Number(key.slice(4, 6));
    const d = Number(key.slice(6, 8));
    try {
      const opts = { month: 'short', day: 'numeric', year: 'numeric', timeZone: timeZone || 'UTC' };
      return new Intl.DateTimeFormat('en-US', opts).format(new Date(Date.UTC(y, m - 1, d, 12, 0, 0))).toLowerCase();
    } catch (_) {
      return `${key.slice(0, 4)}-${key.slice(4, 6)}-${key.slice(6, 8)}`;
    }
  }

  function formatBytes(bytes) {
    const n = Number(bytes);
    if (!Number.isFinite(n) || n <= 0) return '0 B';
    if (n < 1000) return Math.round(n) + ' B';
    if (n < 1e6) return (n / 1000).toFixed(n < 1e4 ? 1 : 0) + ' KB';
    if (n < 1e9) {
      const mb = n / 1e6;
      return mb.toFixed(mb < 10 ? 1 : 0) + ' MB';
    }
    const gb = n / 1e9;
    return gb.toFixed(gb < 10 ? 2 : 1) + ' GB';
  }

  const KNOWN_CAPABLE_DEVICE_KINDS = { iphone: true, ipad: true, mac: true };

  // Return the single normalized capable device kind (`iphone`, `ipad`, `mac`)
  // when `data.capable_device_kinds` names strictly one known kind; otherwise null.
  function singleCapableDeviceKind(data) {
    const capable = data && Array.isArray(data.capable_device_kinds)
      ? data.capable_device_kinds
      : [];
    if (capable.length !== 1) return null;
    const kind = typeof capable[0] === 'string' ? capable[0].trim().toLowerCase() : '';
    return Object.prototype.hasOwnProperty.call(KNOWN_CAPABLE_DEVICE_KINDS, kind) ? kind : null;
  }

  function notifyBadgesRefresh() {
    if (typeof global.dispatchEvent === 'function' && typeof global.CustomEvent === 'function') {
      try {
        global.dispatchEvent(new global.CustomEvent('sol:refresh-shell-badges'));
      } catch (_) {}
    }
  }

  const frameApi = {
    registerDetail(id, handler) {
      if (typeof id === 'string' && id.trim() && handler && typeof handler.mount === 'function') {
        details.set(id.trim(), handler);
      }
    },
    getDetail(id) {
      return details.get(id) || null;
    },
    RANGE_ORDER,
    WIDEN_ORDER,
    monthNames,
    rangeLabel,
    parseIsoMs,
    formatMonthYear,
    formatFullDate,
    firstUncoveredRange,
    hasUncoveredWidenRange,
    formatCount,
    formatShortDate,
    formatRetryTime,
    formatDateTime,
    formatDayKey,
    formatBytes,
    relativeTime,
    singleCapableDeviceKind,
    notifyBadgesRefresh,
    el,
    text,
    link,
    stateSpec,
    renderStatePill,
    renderLeftOutDisclosure,
    renderSyncRow,
    renderDetailShell,
    renderNotice,
    renderProgress,
    renderRangeChooser,
    renderEstimateBand,
    renderFactsList,
    openConfirmModal,
    holdFocus,
    pollWith,
    sourceChanges,
    keySourceChanges,
  };

  if (typeof module !== 'undefined' && module.exports) module.exports = frameApi;
  global.SolSelectiveSync = frameApi;
})(typeof window !== 'undefined' ? window : globalThis);
