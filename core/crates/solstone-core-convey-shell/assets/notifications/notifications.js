// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  function getNotice(scope) {
    return (scope && scope.SolNotice) || global.SolNotice;
  }

  function text(id, args) {
    if (global.JournalI18n && typeof global.JournalI18n.render === 'function') {
      return global.JournalI18n.render(id, args || []);
    }
    return id;
  }

  function esc(value) {
    if (global.AppServices && typeof global.AppServices.escapeHtml === 'function') {
      return global.AppServices.escapeHtml(String(value ?? ''));
    }
    return String(value ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function cssEscape(value) {
    const raw = String(value ?? '');
    if (typeof global.CSS !== 'undefined' && typeof global.CSS.escape === 'function') {
      return global.CSS.escape(raw);
    }
    return raw.replace(/["\\]/g, '\\$&');
  }

  function dayKey(iso, locale) {
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return '';
    return new Intl.DateTimeFormat(locale || undefined, { year: 'numeric', month: 'long', day: 'numeric' }).format(date);
  }

  function groupKey(iso, now) {
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return 'earlier';
    const clockNow = now instanceof Date ? now : new Date();
    const start = (value) => new Date(value.getFullYear(), value.getMonth(), value.getDate()).getTime();
    const diff = Math.round((start(clockNow) - start(date)) / 86400000);
    if (diff === 0) return 'today';
    if (diff === 1) return 'yesterday';
    return 'earlier';
  }

  function clock(iso, locale) {
    const date = new Date(iso);
    if (Number.isNaN(date.getTime())) return '';
    const loc = locale || (global.JournalI18n && global.JournalI18n.formatLocale) || undefined;
    return global.JournalI18n.dateInSentence(new Intl.DateTimeFormat(loc, { dateStyle: 'medium', timeStyle: 'short' }).format(date));
  }

  // Kind is the source name. A word is shown as itself. weekly uses the
  // existing reflection label, observe.describe uses the thinking label, and
  // paired desktop kinds use the existing device label. Any other underscore or
  // dotted key is not a label, so it is omitted.
  function sourceLabel(kind) {
    if (kind === 'weekly') return text('journal.window.health.status.weekly.reflection');
    if (kind === 'observe.describe') return text('journal.window.view.thinking.label');
    if (kind === 'security_update') return text('journal.window.notifications.kind.security');
    if (
      kind === 'ingest_rejected'
      || kind === 'mac_update'
      || kind === 'windows_permission'
      || kind === 'windows_stopped'
      || kind === 'windows_offline'
    ) {
      return text('journal.window.settings.field.label.device');
    }
    if (!kind || kind.indexOf('_') !== -1 || kind.indexOf('.') !== -1) return '';
    return kind;
  }

  function sourceHtml(kind, tag) {
    const label = sourceLabel(kind);
    if (!label) return '';
    return '<' + tag + ' class="notices-kind">' + esc(label) + '</' + tag + '>';
  }

  // event and active are internal. resolved and withdrawn are the conditions
  // an owner can see, in the catalog rather than as raw keys.
  function stateLabel(state) {
    if (state === 'resolved') return text('journal.window.notifications.state.resolved');
    if (state === 'withdrawn') return text('journal.window.notifications.state.withdrawn');
    return '';
  }

  // A device's notice is stored in English and ends with its name in quotes.
  // Without the name, several settled notices would read exactly alike.
  function settledSecurityTitle(item) {
    if (!item.settled || item.kind !== 'security_update') return '';
    const device = / on "(.+)"$/.exec(String(item.title || ''))?.[1];
    const named = device ? [['device_name', device]] : null;
    if (item.state === 'resolved') {
      return named
        ? text('journal.window.notifications.security.resolved.device', named)
        : text('journal.window.notifications.security.resolved');
    }
    if (item.state === 'withdrawn') {
      return named
        ? text('journal.window.notifications.security.withdrawn.device', named)
        : text('journal.window.notifications.security.withdrawn');
    }
    return '';
  }

  function dayOf(iso) {
    const date = new Date(iso || '');
    if (Number.isNaN(date.getTime())) return '';
    const locale = (global.JournalI18n && global.JournalI18n.formatLocale) || undefined;
    return global.JournalI18n.dateInSentence(new Intl.DateTimeFormat(locale, { dateStyle: 'medium' }).format(date));
  }

  // A notice whose cause is gone says so, rather than still asking for the fix.
  function bodyText(item) {
    if (!item.settled) return String(item.body || '');
    const day = dayOf(item.resolved_at);
    return day
      ? text('journal.window.notifications.settled.day', [['day', day]])
      : text('journal.window.notifications.settled');
  }

  // A row shows the start of a notice, and says so when there is more. What we
  // say about a settled one is short and ends in its date, so it stays whole.
  function rowText(item) {
    const body = bodyText(item);
    if (item.settled || body.length <= 80) return body;
    return body.slice(0, 80).trimEnd() + '\u2026';
  }

  function readLabel(item) {
    const state = stateLabel(item.state);
    if (item.settled && state) return state;
    const read = text(item.read ? 'journal.window.notifications.read' : 'journal.window.notifications.notice.unread');
    return state ? read + '\u00a0\u00b7 ' + state : read;
  }

  function classify(response, body) {
    if (!response) return 'offline';
    if (response.status === 401 || response.status === 403) return 'locked';
    if (response.status === 404) return 'old';
    if (!response.ok || !body || body.protocol_version !== 1) return response.ok ? 'old' : 'offline';
    return 'ok';
  }

  function noticeIdOf(pathname) {
    const match = String(pathname || '').match(/^\/app\/notifications\/([0-9a-f]{32})$/);
    return match ? match[1] : null;
  }

  function listUrl(cursor, unread) {
    const params = new URLSearchParams();
    params.set('limit', '25');
    if (cursor) params.set('cursor', cursor);
    if (unread) params.set('unread', '1');
    return '/api/notifications?' + params.toString();
  }

  function noticeUrl(id) {
    return '/api/notifications/' + id;
  }

  function create(env) {
    const pageWin = env.global || global;
    const notice = getNotice(pageWin);
    const doc = env.document;
    const root = doc.getElementById('notices-root');
    const fetchImpl = env.fetch;
    const history = env.history || { push() {}, replace() {} };
    const noticeStore = notice.create({
      document: doc,
      location: env.location,
      fetch: fetchImpl,
      storage: env.storage,
      global: pageWin,
    });

    let items = [];
    let total = 0;
    let cursor = null;
    let pagesLoaded = 1;
    // What takes the focus once an open one has closed.
    let landing = null;
    let hasLoadedList = false;
    let unreadTotal = null;
    let generation = null;
    let listRevision = null;
    let openId = null;
    // How the list was left, when the owner comes back to it.
    const back = (env.ctx && env.ctx.place) || null;
    let filterUnread = Boolean(back && back.unread);
    let phase = 'loading';
    let detailPhase = null;
    let stale = false;
    let host = env.host || null;
    let connectionUp = null;
    let connectionWasDown = false;
    let listTicket = 0;
    let detailTicket = 0;
    let detailNeedsView = null;
    let detailNeedsFocus = null;
    let ownerIntent = null;
    let viewedOpen = null;
    // One the owner marked unread stays so, also when they come back to it.
    let skipAutoViewId = (back && back.unreadByOwner) || null;
    let hostOpen = null;
    let hostTicket = 0;
    let navStamp = 0;
    let closed = false;
    // Answers once the view has gone. No read of its own does after that.
    let sayGone;
    const gone = new Promise((resolve) => { sayGone = resolve; });
    // The owner's change of a notice that has no ending yet, by the notice.
    const acts = new Map();
    // What there is to say about one, by the notice: that it was refused, or that
    // nobody could confirm it, and then with what was sent.
    const notes = new Map();
    let batchNote = null;
    // A batch's changes nobody could confirm, until something shows them.
    let unsure = [];
    // The ones a batch never got to, because the one before them had no answer.
    let unsent = [];
    let weekPhase = null;
    let weekModel = null;
    let weekDay = null;
    let weekTicket = 0;
    let weekSnap = null;
    let boundIntent = '';
    let weekSeen = false;
    let removeAsk = false;
    let undoRows = null;
    let listAcceptedAt = null;
    let remoteNote = null;
    const localTouch = new Map();
    function holdLocal(id) {
      localTouch.set(id, (localTouch.get(id) || 0) + 1);
    }
    function releaseLocal(id) {
      const left = (localTouch.get(id) || 0) - 1;
      if (left > 0) localTouch.set(id, left);
      else localTouch.delete(id);
    }
    let leftIntent = null;
    let coldSeeded = false;
    const ANSWER_MS = 30000;
    const timers = env.ctx && typeof env.ctx.setTimeout === 'function' ? env.ctx : pageWin;
    let batchBusy = false;
    let batchStartRev = null;
    let batchOwnRevs = new Set();
    let batchSseEvents = [];
    let batchNeedsRefresh = false;
    let lastWide = (root.clientWidth || 0) >= 720;

    function clockNow() {
      if (typeof env.now === 'function') return env.now();
      if (env.now instanceof Date) return env.now;
      return new Date();
    }

    function locationPath() {
      return String((env.location && env.location.pathname) || '/app/notifications/');
    }

    function detailIdFromPath() {
      return noticeIdOf(locationPath());
    }

    // Sends one change, once. A reply that takes too long counts as none.
    async function send(row) {
      let timer;
      const silence = new Promise((resolve) => {
        timer = timers.setTimeout(() => resolve({ status: 0, body: null, uncertain: true }), ANSWER_MS);
      });
      const operationId = row.operation_id || notice.operationId();
      const result = await Promise.race([notice.postNoticeWrite({ ...row, operationId, fetch: fetchImpl }), silence]);
      timers.clearTimeout(timer);
      return { ...result, operationId };
    }

    // A change sent before and still in doubt goes as it went then: the journal
    // takes one operation once.
    function asSent(row) {
      const held = notes.get(row.id) || unsure.find((one) => one.id === row.id) || noticeStore.pending();
      const same = held && held.id === row.id && held.op === row.op && held.read === row.read && notice.hexId(held.operation_id);
      if (!same) return row;
      return {
        ...row,
        operation_id: held.operation_id,
        generation: held.generation ?? row.generation,
        revision: held.revision ?? row.revision,
        attention_revision: held.attention_revision ?? row.attention_revision,
      };
    }

    // No answer, an error of the journal's own, or a reply that broke off: it may
    // have kept the change.
    function unknown(result, op) {
      return !result || result.uncertain || result.status >= 500
        || (op === 'read' && result.status === 200 && !(result.body && result.body.item));
    }

    // Nothing about the change of a notice is in doubt any more. What was sent
    // for it is spent too, and the next press is a change of its own.
    function forget(id) {
      notes.delete(id);
      unsure = unsure.filter((row) => row.id !== id);
      unsent = unsent.filter((row) => row.id !== id);
      const held = noticeStore.pending();
      if (held && held.id === id && held.op !== 'view') noticeStore.setPending(null);
    }

    // Only a row that is there shows a change: a longer list or another filter
    // leaves out one that was never made.
    function forgetShown() {
      [...notes.values(), ...unsure, ...unsent].forEach((row) => {
        if (row.note !== 'rejected' && row.op === 'read' && findItem(row.id)?.read === row.read) forget(row.id);
      });
    }

    function batchNow() {
      return [batchNote, unsure.length && 'unconfirmed', unsent.length && 'unsent'].filter(Boolean);
    }

    function noteText(note) {
      return text(({
        unconfirmed: 'journal.window.shared.write.unconfirmed',
        unsent: 'journal.window.shared.write.not.sent',
      })[note] || 'journal.window.notifications.' + note);
    }

    function noteHtml(note, attribute) {
      if (!note) return '';
      return '<p role="status" ' + attribute + '="' + esc(note) + '">' + esc(noteText(note)) + '</p>';
    }

    // For when the page has no place of its own to say it. Behind a lock it waits
    // for the unlock, also when the view has gone by then.
    function tell(note, item) {
      const show = () => pageWin.AppServices?.notifications?.show({
        icon: 'triangle-alert',
        title: noteText(note),
        message: item ? item.title : '',
        action: '/app/notifications/' + (item ? item.id : ''),
      });
      if (notice.covered(doc, pageWin)) pageWin.addEventListener('sol-dashboard-unlocked', show, { once: true });
      else show();
    }

    // How a change of one notice ended: beside the notice while it is open, else
    // in a notice of the page that names it.
    function say(note, item, sent) {
      const here = !closed && openId === item.id;
      if (here || note === 'unconfirmed') notes.set(item.id, { ...sent, note });
      // Drawing drops a doubt that the page has already settled.
      if (!closed) paint();
      if (!here && (note !== 'unconfirmed' || notes.has(item.id))) tell(note, item);
    }

    function liveText() {
      if (unreadTotal == null) return '';
      return text('journal.window.notifications.unread.count', [['count', unreadTotal]]);
    }

    function todayLink() {
      return '<a class="notices-action" href="/app/home/">' + esc(text('journal.window.notifications.today')) + '</a>';
    }

    function visibleItems() {
      const rows = filterUnread ? items.filter((item) => !item.read || item.id === openId) : items;
      return rows.filter((item) => item.kind !== 'test' || !filterUnread);
    }

    function findItem(id) {
      return items.find((item) => item.id === id) || null;
    }

    function hostIntent() {
      const next = currentHost();
      return next && next.intent ? next.intent : '';
    }

    function weekDayOf(item) {
      const parsed = item && notice.parseTarget(item.target);
      if (!parsed || parsed.kind !== 'week') return null;
      return parsed.day;
    }

    function weekLanded(slot, day) {
      if (!slot || slot.querySelector('.surface-state--error')) return false;
      const node = slot.querySelector('.week-dashboard[data-week-day]');
      return Boolean(node && node.getAttribute('data-week-day') === day);
    }

    function weekShown() {
      if (weekPhase !== 'ready' || !weekDay || !openId) return false;
      const message = root.querySelector('.notices-message');
      const slot = root.querySelector('[data-notice-week]');
      if (!message || message.getAttribute('data-id') !== openId || !notice.isNodeVisible(message)) return false;
      if (!weekLanded(slot, weekDay)) return false;
      const dash = slot.querySelector('.week-dashboard[data-week-day]');
      return notice.isNodeVisible(dash);
    }

    function detachLiveWeek() {
      if (weekPhase !== 'ready' || !weekDay) return null;
      const slot = root.querySelector('[data-notice-week]');
      if (!weekLanded(slot, weekDay)) return null;
      const parent = slot.parentElement;
      if (parent && typeof parent.removeChild === 'function') parent.removeChild(slot);
      return slot;
    }

    function backControl(wide) {
      if (wide) return '';
      return '<button type="button" class="notices-action notices-back" data-action="back" data-notice-focus="detail-back">'
        + esc(text('journal.window.notifications.back')) + '</button>';
    }

    function removeConfirmHtml(open, includeWarning) {
      const warning = includeWarning && open.state === 'active'
        ? '<p class="notices-remove-note" data-notice-warning="active">' + esc(text('journal.window.notifications.remove.warning')) + '</p>'
        : '';
      return '<div class="notices-confirm" data-notice-confirm="remove">'
        + '<p class="notices-body">' + esc(text('journal.window.notifications.remove.confirm.title')) + '</p>'
        + '<p class="notices-body">' + esc(text('journal.window.notifications.remove.confirm.body')) + '</p>'
        + warning
        + '<div class="notices-actions">'
        + '<button type="button" class="notices-action notices-action-danger" data-action="remove">' + esc(text('journal.window.notifications.remove.confirm.ok')) + '</button>'
        + '<button type="button" class="notices-action" data-action="remove-cancel">' + esc(text('journal.window.notifications.remove.confirm.cancel')) + '</button>'
        + '</div>'
        + '</div>';
    }

    function openTodayControl(open, disabled) {
      const label = text('journal.window.notifications.week.open');
      if (disabled) {
        return '<a class="notices-action" data-action="open-today" aria-disabled="true" tabindex="-1">' + esc(label) + '</a>';
      }
      return '<a class="notices-action" data-action="open-today" href="' + esc(open.target) + '">' + esc(label) + '</a>';
    }

    function weekActions(open, mode) {
      if (removeAsk) return removeConfirmHtml(open, false);
      const readLabel = text(open.read
        ? 'journal.window.notifications.mark.unread'
        : 'journal.window.notifications.mark.read');
      let extra = '';
      if (mode === 'failed') {
        extra = '<button type="button" class="notices-action" data-action="retry-week">'
          + esc(text('journal.window.notifications.retry')) + '</button>';
      }
      return '<div class="notices-actions">'
        + extra
        + '<button type="button" class="notices-action" data-action="read">' + esc(readLabel) + '</button>'
        + '<button type="button" class="notices-action" data-action="remove-ask">' + esc(text('journal.window.notifications.remove.short')) + '</button>'
        + openTodayControl(open, mode === 'deleted')
        + '</div>';
    }

    function weekBar(open, mode, wide) {
      const deleted = mode === 'deleted';
      let status = '';
      if (mode === 'loading') {
        status = '<p data-notice-state="loading">' + esc(text('journal.window.notifications.week.loading')) + '</p>';
      } else if (mode === 'failed') {
        status = '<p class="notices-body">' + esc(text('journal.window.notifications.week.failed.title')) + '</p>'
          + '<p class="notices-body">' + esc(text('journal.window.notifications.week.failed.body')) + '</p>';
      } else if (deleted) {
        status = '<p class="notices-body">' + esc(text('journal.window.notifications.week.deleted.title')) + '</p>'
          + '<p class="notices-body">' + esc(text('journal.window.notifications.week.deleted.body')) + '</p>';
      }
      const slot = mode === 'ready' ? '<div data-notice-week></div>' : '';
      return backControl(wide)
        + '<article class="notices-message notices-week-bar" tabindex="-1" data-notice-focus="message" data-id="' + esc(open.id) + '" data-notice-week-state="' + esc(mode) + '">'
        + '<div class="notices-meta">'
        + '<p class="notices-kind">' + esc(text('journal.window.health.status.weekly.reflection')) + '</p>'
        + '<p class="notices-time" data-created-at="' + esc(open.created_at) + '">' + esc(clock(open.created_at)) + '</p>'
        + '<p class="notices-read">' + esc(open.read ? text('journal.window.notifications.read') : text('journal.window.notifications.notice.unread')) + '</p>'
        + '</div>'
        + '<p class="notices-title">' + esc(open.title) + '</p>'
        + (deleted ? '' : '<p class="notices-body">' + esc(open.body) + '</p>')
        + status
        + weekActions(open, mode)
        + '</article>'
        + slot;
    }

    function listChrome(rows) {
      const shownUnread = rows.filter((item) => !item.read && item.kind !== 'test');
      const unreadCount = typeof unreadTotal === 'number' ? unreadTotal : shownUnread.length;
      const unreadLabel = unreadCount > 0
        ? text('journal.window.notifications.filter.unread', [['count', unreadCount]])
        : text('journal.window.notifications.unread');
      const busyAttr = batchBusy ? ' disabled aria-busy="true"' : '';
      let html = '<h1 class="page-title">' + esc(text('journal.window.notifications.page.title')) + '</h1>'
        + '<p class="notices-lede">' + esc(text('journal.window.notifications.page.lede')) + '</p>'
        + '<div class="notices-toolbar">'
        + '<div class="notices-filters">'
        + '<button type="button" class="notices-action notices-filter" data-action="filter-all" aria-pressed="' + (filterUnread ? 'false' : 'true') + '">' + esc(text('journal.window.notifications.filter.all')) + '</button>'
        + '<button type="button" class="notices-action notices-filter" data-action="filter" aria-pressed="' + (filterUnread ? 'true' : 'false') + '">' + esc(unreadLabel) + '</button>'
        + '</div>';
      if (shownUnread.length) {
        // "all" only when no unread one is waiting on an older page.
        const markKey = unreadCount > shownUnread.length ? 'journal.window.notifications.mark.shown' : 'journal.window.notifications.mark.all';
        html += '<button type="button" class="notices-action" data-action="mark-shown"' + busyAttr + '>' + esc(text(markKey, [['count', shownUnread.length]])) + '</button>';
      }
      html += '</div>';
      batchNow().forEach((note) => { html += noteHtml(note, 'data-notice-batch'); });
      if (undoRows && undoRows.length) {
        html += '<p class="notices-undo" data-notice-undo="true" data-undo-count="' + esc(String(undoRows.length)) + '">'
          + '<span>' + esc(text('journal.window.notifications.undo.text', [['count', undoRows.length]])) + '</span>'
          + ' <button type="button" class="notices-action" data-action="undo"' + busyAttr + '>' + esc(text('journal.window.notifications.undo.action')) + '</button></p>';
      }
      return html;
    }

    function openLabel(parsed) {
      if (!parsed) return text('journal.window.notifications.open');
      if (parsed.kind === 'storage') return text('journal.window.notifications.open.storage');
      if (parsed.kind === 'health') return text('journal.window.notifications.open.status');
      if (parsed.kind === 'backup') return text('journal.window.notifications.open.backup');
      if (parsed.kind === 'thinking') return text('journal.window.notifications.open.thinking');
      if (parsed.kind === 'network_device') {
        return text('journal.window.notifications.open.device');
      }
      if (parsed.kind === 'network') {
        return text(parsed.highlight
          ? 'journal.window.notifications.open.device'
          : 'journal.window.notifications.open.network');
      }
      if (parsed.kind === 'agents') return text('journal.window.notifications.open.agents');
      return text('journal.window.notifications.open');
    }

    function ordinaryDetail(open, wide) {
      const settledTitle = settledSecurityTitle(open);
      const history = settledTitle && open.title
        ? text('journal.window.notifications.security.original', [['title', open.title]])
        : '';
      const dest = notice.parseTarget(open.target);
      const back = backControl(wide);
      let actions;
      if (removeAsk) {
        actions = removeConfirmHtml(open, true);
      } else {
        actions = '<div class="notices-actions">'
          + (dest ? '<a class="notices-action" data-action="open" data-place-part="open" data-notice-focus="detail-open" href="' + esc(open.target) + '">' + esc(openLabel(dest)) + '</a>' : '')
          + (open.settled ? '' : '<button type="button" class="notices-action" data-action="read" data-notice-focus="detail-' + (open.read ? 'unread' : 'read') + '">' + esc(text(open.read ? 'journal.window.notifications.mark.unread' : 'journal.window.notifications.mark.read')) + '</button>')
          + '<button type="button" class="notices-action" data-action="remove-ask">' + esc(text('journal.window.notifications.remove.short')) + '</button>'
          + '</div>'
          + (open.state === 'active' ? '<p class="notices-remove-note">' + esc(text('journal.window.notifications.remove.note')) + '</p>' : '');
      }
      return back
        + '<article class="notices-message" tabindex="-1" data-notice-focus="message" data-id="' + esc(open.id) + '">'
        + '<h2>' + esc(settledTitle || open.title) + '</h2>'
        + sourceHtml(open.kind, 'p')
        + '<p class="notices-body">' + esc(bodyText(open)) + '</p>'
        + (history ? '<p class="notices-time">' + esc(history) + '</p>' : '')
        + '<div class="notices-meta">'
        + '<p class="notices-time" data-created-at="' + esc(open.created_at) + '">' + esc(clock(open.created_at)) + '</p>'
        + '<p class="notices-read">' + esc(readLabel(open)) + '</p>'
        + '</div>'
        + (open.viewed_at ? '<p class="notices-viewed" data-viewed-at="' + esc(open.viewed_at) + '" hidden></p>' : '')
        + actions
        + '</article>';
    }

    function paint() {
      forgetShown();
      const active = doc.activeElement;
      const keep = active && root.contains(active) && active.getAttribute('data-notice-focus');
      // The model may already have changed. Match the action the owner actually saw.
      const detail = keep && keep.startsWith('detail-');
      const previousId = detail && root.querySelector('.notices-message')?.getAttribute('data-id');
      const keptWeek = detachLiveWeek();
      const keptFocus = keptWeek && active && keptWeek.contains(active) ? active : null;
      const wide = (root.clientWidth || 0) >= 720;
      lastWide = wide;
      const open = findItem(openId);
      const rows = visibleItems();
      const groups = new Map();
      rows.forEach((item) => {
        const key = groupKey(item.created_at, clockNow());
        if (!groups.has(key)) groups.set(key, []);
        groups.get(key).push(item);
      });
      let listHtml = '';
      if (phase === 'loading' && !hasLoadedList) {
        listHtml = '<p data-notice-state="loading">' + esc(text('journal.window.notifications.loading')) + '</p>';
      } else if (phase === 'offline') {
        listHtml = '<p data-notice-state="offline">' + esc(text('journal.window.notifications.offline')) + '</p><button type="button" class="notices-action" data-action="retry">' + esc(text('journal.window.notifications.retry')) + '</button>' + todayLink();
      } else if (phase === 'old') {
        listHtml = '<p data-notice-state="old">' + esc(text('journal.window.notifications.old')) + '</p>' + todayLink();
      } else if (phase === 'locked') {
        listHtml = '<p data-notice-state="locked">' + esc(text('journal.window.notifications.locked')) + '</p>' + todayLink();
      } else if (!rows.length && filterUnread) {
        listHtml = '<p data-notice-state="unread-empty">' + esc(text('journal.window.notifications.unread.empty')) + '</p>';
      } else if (!items.length) {
        listHtml = '<p data-notice-state="empty">' + esc(text('journal.window.notifications.empty')) + '</p>' + todayLink();
      } else {
        ['today', 'yesterday', 'earlier'].forEach((key) => {
          const group = groups.get(key);
          if (!group || !group.length) return;
          listHtml += '<section><h2>' + esc(text('journal.window.notifications.group.' + key)) + '</h2>';
          group.forEach((item) => {
            listHtml += '<button type="button" class="notices-row" data-id="' + esc(item.id) + '" data-notice-focus="row-' + esc(item.id) + '" data-place="' + esc(item.id) + '" data-unread="' + (item.read ? 'false' : 'true') + '" aria-pressed="' + (item.id === openId ? 'true' : 'false') + '">'
              + sourceHtml(item.kind, 'span')
              + '<span class="notices-title">' + esc(settledSecurityTitle(item) || item.title) + '</span>'
              + '<span class="notices-body">' + esc(rowText(item)) + '</span>'
              + '<span class="notices-time" data-created-at="' + esc(item.created_at) + '">' + esc(clock(item.created_at)) + '</span>'
              + '<span class="notices-read">' + esc(readLabel(item)) + '</span>'
              + '</button>';
          });
          listHtml += '</section>';
        });
        if (cursor) {
          listHtml += '<button type="button" class="notices-action" data-action="more">' + esc(text('journal.window.notifications.more')) + '</button>';
        }
      }
      if (stale) {
        const when = listAcceptedAt ? clock(listAcceptedAt) : '';
        const banner = when
          ? text('journal.window.notifications.stale.saved', [['time', when]])
          : text('journal.window.notifications.stale');
        listHtml = '<p data-notice-stale="true">' + esc(banner) + '</p>' + listHtml;
      }
      if (remoteNote) {
        listHtml = '<p data-notice-remote="' + esc(remoteNote) + '">' + esc(text('journal.window.notifications.remote.sync')) + '</p>' + listHtml;
      }
      let detailHtml = '';
      if (openId && detailPhase === 'missing') {
        detailHtml = backControl(wide) + '<p data-notice-state="missing">' + esc(text('journal.window.notifications.failed')) + '</p>' + todayLink();
      } else if (openId && detailPhase === 'failed') {
        detailHtml = backControl(wide) + '<p data-notice-state="failed">' + esc(text('journal.window.notifications.failed')) + '</p><button type="button" class="notices-action" data-action="retry-detail">' + esc(text('journal.window.notifications.retry')) + '</button>' + todayLink();
      } else if (openId && !open) {
        detailHtml = backControl(wide) + '<p data-notice-state="loading">' + esc(text('journal.window.notifications.loading')) + '</p>';
      } else if (open && weekDayOf(open)) {
        detailHtml = weekBar(open, weekPhase || 'loading', wide);
      } else if (open) {
        detailHtml = ordinaryDetail(open, wide);
      } else if (wide && rows.length) {
        detailHtml = '<div data-notice-state="placeholder"><p class="notices-title">' + esc(text('journal.window.notifications.placeholder.title')) + '</p><p class="notices-body">' + esc(text('journal.window.notifications.placeholder.body')) + '</p></div>';
      }
      detailHtml += noteHtml(notes.get(openId)?.note, 'data-notice-write');
      const showList = !openId || wide;
      const showDetail = Boolean(openId) || (wide && Boolean(detailHtml));
      root.innerHTML = '<div class="notices-split' + (showDetail ? '' : ' notices-split--single') + '">'
        + '<div class="notices-list"' + (showList ? '' : ' hidden') + '>'
        + listChrome(rows)
        + listHtml + '</div>'
        + '<div class="notices-detail"' + (showDetail ? '' : ' hidden') + '>' + detailHtml + '</div>'
        + '</div>'
        + '<p class="notices-live" aria-live="polite" data-unread-total="' + (unreadTotal == null ? '' : esc(String(unreadTotal))) + '">' + esc(liveText()) + '</p>';
      if (weekPhase === 'ready' && open && detailPhase !== 'failed' && detailPhase !== 'missing') {
        const slot = root.querySelector('[data-notice-week]');
        let landed = false;
        if (keptWeek && weekLanded(keptWeek, weekDay) && slot && typeof slot.replaceWith === 'function') {
          slot.replaceWith(keptWeek);
          landed = Boolean(keptWeek.parentElement) && weekLanded(keptWeek, weekDay);
        } else if (slot && weekModel && typeof pageWin.renderWeekPage === 'function') {
          try {
            pageWin.renderWeekPage(slot, weekModel, { embedded: true });
            landed = weekLanded(slot, weekDay);
          } catch (_) {
            landed = false;
          }
        }
        if (!landed) {
          weekPhase = 'failed';
          weekModel = null;
          weekSeen = false;
          paint();
          return;
        }
        if (weekShown()) weekSeen = true;
      }
      const land = !openId && landing;
      if (land) landing = null;
      const row = land && land.map((id) => root.querySelector('[data-notice-focus="row-' + cssEscape(id) + '"]')).find(Boolean);
      if (row) row.focus();
      else if (keptFocus && typeof keptFocus.focus === 'function') keptFocus.focus();
      else if (keep) {
        const again = root.querySelector('[data-notice-focus="' + cssEscape(keep) + '"]');
        if (detail) {
          const message = root.querySelector('.notices-message');
          if (message && previousId === message.getAttribute('data-id')) {
            if (again && again.getAttribute('href') === active.getAttribute('href')) again.focus();
            else message.focus();
          }
        } else if (again && typeof again.focus === 'function') again.focus();
      }
    }

    // The list with one that isn't in it, before the first older one. The rest stay
    // as the journal lists them.
    function withItem(list, item) {
      const at = list.findIndex((row) => row.created_at < item.created_at);
      return at === -1 ? list.concat(item) : list.slice(0, at).concat(item, list.slice(at));
    }

    // The one that was open, and if the list no longer has it, the one after it or
    // else before it.
    function landOn(id) {
      const rows = visibleItems();
      const at = rows.findIndex((item) => item.id === id);
      landing = at === -1 ? null : [rows[at], rows[at + 1], rows[at - 1]].filter(Boolean).map((item) => item.id);
    }

    function numberOrder(incoming, held) {
      if (typeof incoming !== 'number' || typeof held !== 'number') return null;
      if (incoming < held) return 'older';
      if (incoming > held) return 'newer';
      return 'same';
    }

    // Someone read or unread it on another device. One that settled reads as
    // done by itself, and one in doubt may be the change made here.
    function readElsewhere(prior, row) {
      return prior.read !== row.read && !!prior.settled === !!row.settled && !localTouch.has(row.id)
        && ![...notes.values(), ...unsure].some((held) => held.id === row.id);
    }

    function newerRow(incoming, held) {
      if (!held) return incoming;
      const revOrder = numberOrder(incoming.revision, held.revision);
      if (revOrder === 'older') return held;
      if (revOrder === 'newer') return incoming;
      const attOrder = numberOrder(incoming.attention_revision, held.attention_revision);
      return attOrder === 'older' ? held : incoming;
    }

    function acceptList(body, append) {
      if (!body || body.protocol_version !== 1) return false;
      const sameGen = !generation || body.generation === generation;
      const olderSameGen = typeof body.revision === 'number' && listRevision != null
        && body.revision < listRevision && sameGen;
      const firstListSameGen = !hasLoadedList && !append && sameGen;
      if (olderSameGen && !firstListSameGen) return false;
      generation = body.generation;
      if (!(firstListSameGen && olderSameGen)) {
        listRevision = body.revision;
        unreadTotal = body.unread_total;
      }
      total = body.total;
      cursor = body.cursor || null;
      stale = false;
      listAcceptedAt = clockNow();
      const rawPage = Array.isArray(body.items) ? body.items : [];
      const page = openId && detailPhase === 'missing'
        ? rawPage.filter((row) => row && row.id !== openId)
        : rawPage;
      const priorById = new Map(items.map((row) => [row.id, row]));
      const keptOpen = openId && detailPhase !== 'missing' ? findItem(openId) : null;
      if (append) {
        // One that was opened by itself can be older than this page.
        const held = items.filter((row) => !page.some((item) => item.id === row.id));
        const older = held.filter((row) => page.length && row.created_at < page[0].created_at);
        items = older.reduce(withItem, held.filter((row) => !older.includes(row)).concat(page.map((row) => priorById.get(row.id) || row)));
      } else if (firstListSameGen && olderSameGen) {
        items = page.map((row) => newerRow(row, priorById.get(row.id)));
      } else {
        items = page.slice();
      }
      if (!append && keptOpen && !items.some((item) => item.id === keptOpen.id)) items = withItem(items, keptOpen);
      remoteNote = null;
      if (!append && hasLoadedList) {
        page.forEach((row) => {
          const prior = priorById.get(row.id);
          if (prior && readElsewhere(prior, row)) remoteNote = 'sync';
        });
      }
      hasLoadedList = true;
      phase = 'ok';
      return true;
    }

    // A view response is a snapshot. item.revision stays put while attention
    // and the store revision move, so an older snapshot must not replace a
    // newer read, count, or generation. Uncertain means the caller refreshes.
    function acceptItem(body) {
      const item = body && body.item;
      if (!item || !item.id) return 'drop';
      const index = items.findIndex((row) => row.id === item.id);
      const held = index === -1 ? null : items[index];
      const sameGeneration = !body.generation || !generation || body.generation === generation;
      if (body.generation && generation && body.generation !== generation) return 'uncertain';
      const storeOrder = numberOrder(body.revision, listRevision);
      if (sameGeneration && storeOrder === 'older') return 'drop';
      if (held) {
        const revisionOrder = numberOrder(item.revision, held.revision);
        if (revisionOrder === 'older') return 'drop';
        const attentionOrder = numberOrder(item.attention_revision, held.attention_revision);
        if (attentionOrder === 'older') return 'drop';
        const attentionKnown = typeof item.attention_revision === 'number' && typeof held.attention_revision === 'number';
        if (!attentionKnown && storeOrder !== 'newer' && storeOrder !== 'same') return 'uncertain';
      }
      if (index === -1) items = withItem(items, item);
      else {
        if (readElsewhere(items[index], item)) remoteNote = 'sync';
        items[index] = item;
      }
      if (typeof body.unread_total === 'number') unreadTotal = body.unread_total;
      if (typeof body.revision === 'number' && (listRevision == null || body.revision >= listRevision)) listRevision = body.revision;
      if (body.generation) generation = body.generation;
      return 'applied';
    }

    async function readJson(response) {
      try {
        return await response.json();
      } catch (_) {
        return null;
      }
    }

    async function loadList(nextCursor) {
      const ticket = ++listTicket;
      if (!hasLoadedList) phase = 'loading';
      paint();
      let response;
      let body = null;
      try {
        response = await fetchImpl(listUrl(nextCursor, filterUnread), { method: 'GET' });
        body = await readJson(response);
      } catch (_) {
        response = null;
      }
      if (closed || ticket !== listTicket) return;
      const kind = classify(response, body);
      if (kind !== 'ok') {
        if (hasLoadedList) stale = true;
        else phase = kind === 'old' ? 'old' : kind;
        paint();
        return;
      }
      if (acceptList(body, Boolean(nextCursor))) {
        if (nextCursor) pagesLoaded += 1;
        else pagesLoaded = 1;
      }
      paint();
    }

    // The list as it was left: as many pages as were loaded.
    function readList() {
      if (!back || !(back.pages > 1) || hasLoadedList) return loadList(null);
      pagesLoaded = back.pages;
      phase = 'loading';
      paint();
      return refreshList();
    }

    async function refreshList() {
      const ticket = ++listTicket;
      const targetPages = Math.max(1, pagesLoaded);
      const fetched = [];
      let lastBody = null;
      let nextCursor = null;
      let batchGen = null;
      let loadedPages = 0;
      for (let pageIndex = 0; pageIndex < targetPages; pageIndex += 1) {
        const params = new URLSearchParams();
        params.set('limit', '25');
        if (nextCursor) params.set('cursor', nextCursor);
        if (filterUnread) params.set('unread', '1');
        let response;
        let body = null;
        try {
          response = await fetchImpl('/api/notifications?' + params.toString(), { method: 'GET' });
          body = await readJson(response);
        } catch (_) {
          response = null;
        }
        if (closed || ticket !== listTicket) return;
        const kind = classify(response, body);
        if (kind !== 'ok') {
          if (hasLoadedList) stale = true;
          else phase = kind === 'old' ? 'old' : kind;
          paint();
          return;
        }
        if (pageIndex === 0) {
          batchGen = body.generation;
        } else if (body.generation !== batchGen) {
          // Nothing on the page yet to go on showing: the first page alone always agrees with itself.
          if (!hasLoadedList) {
            pagesLoaded = 1;
            return refreshList();
          }
          stale = true;
          paint();
          return;
        }
        lastBody = body;
        loadedPages += 1;
        const pageRows = Array.isArray(body.items) ? body.items : [];
        pageRows.forEach((row) => {
          if (!fetched.some((held) => held.id === row.id)) fetched.push(row);
        });
        nextCursor = body.cursor || null;
        if (!nextCursor) break;
      }
      if (!lastBody) return;
      if (acceptList({ ...lastBody, items: fetched, cursor: nextCursor }, false)) {
        pagesLoaded = Math.max(1, loadedPages);
        // One the journal refused, and the list shows as it was, wasn't made.
        unsure.filter((row) => row.refused && fetched.find((one) => one.id === row.id)?.read === !row.read).forEach((row) => {
          forget(row.id);
          batchNote = 'rejected';
        });
      }
      paint();
      void askUnlisted();
    }

    // The list leaves out a row that may still be in doubt, as "unread" does with
    // one that was read. Its own address says what became of it.
    async function askUnlisted() {
      for (const row of [...unsure, ...unsent].filter((held) => !findItem(held.id))) {
        if (await landed(row.id, row.op, row.read) === 'unknown') continue;
        forget(row.id);
        paint();
      }
    }

    // The open address is not evidence. A host with no intent uses these same checks.
    function visibleNoticeId() {
      if (closed || phase === 'locked' || !openId || !notice.hexId(openId)) return null;
      if (detailPhase !== 'ok') return null;
      const open = findItem(openId);
      if (!open) return null;
      if (weekDayOf(open) && !weekShown()) return null;
      if (!notice.viewAllowed(doc, currentHost(), pageWin)) return null;
      const message = root.querySelector('.notices-message');
      if (!message || message.getAttribute('data-id') !== openId || !notice.isNodeVisible(message)) return null;
      return openId;
    }

    function publishSelection() {
      const id = visibleNoticeId();
      const next = currentHost();
      if (!id || !next || !next.intent || next.id !== id) {
        pageWin.__solstoneNoticeSelection = null;
        return;
      }
      pageWin.__solstoneNoticeSelection = { v: 1, intent: next.intent, id };
    }

    function closeDeletedOpen(id) {
      if (openId === id && root.contains(doc.activeElement)) landOn(id);
      items = items.filter((row) => row.id !== id);
      if (closed || openId !== id) return;
      navStamp += 1;
      weekTicket += 1;
      const intentNow = hostIntent();
      if (intentNow) leftIntent = { id, intent: intentNow };
      openId = null;
      removeAsk = false;
      weekPhase = null;
      weekModel = null;
      weekDay = null;
      weekSeen = false;
      detailPhase = null;
      detailNeedsView = null;
      detailNeedsFocus = null;
      viewedOpen = null;
      pageWin.__solstoneNoticeSelection = null;
      if (locationPath() === '/app/notifications/' + id && typeof history.replace === 'function') {
        history.replace('/app/notifications/', { back: true });
      }
    }

    async function loadDetail(id, opts) {
      const stamp = opts && opts.stamp != null ? opts.stamp : navStamp;
      if (closed || stamp !== navStamp || openId !== id) return;
      const ticket = ++detailTicket;
      const focusMessage = Boolean(
        (opts && opts.focus)
        || (detailNeedsFocus && detailNeedsFocus.id === id && detailNeedsFocus.stamp === stamp),
      );
      const recordView = Boolean(
        (opts && opts.view)
        || (detailNeedsView && detailNeedsView.id === id && detailNeedsView.stamp === stamp),
      );
      if (focusMessage) detailNeedsFocus = { id, stamp };
      if (recordView) detailNeedsView = { id, stamp };
      const refreshing = detailPhase === 'ok' && Boolean(findItem(id)) && !focusMessage && !recordView;
      if (!refreshing) {
        detailPhase = 'loading';
        paint();
        publishSelection();
      }
      let response;
      let body = null;
      try {
        response = await fetchImpl(noticeUrl(id), { method: 'GET' });
        body = await readJson(response);
      } catch (_) {
        response = null;
      }
      if (closed || ticket !== detailTicket || openId !== id || stamp !== navStamp) return;
      if (response && response.status === 404) {
        items = items.filter((row) => row.id !== id);
        forget(id);
        detailNeedsView = null;
        detailNeedsFocus = null;
        detailPhase = 'missing';
        weekTicket += 1;
        weekPhase = null;
        weekModel = null;
        weekDay = null;
        weekSeen = false;
        paint();
        publishSelection();
        return;
      }
      const kind = classify(response, body && body.item ? { protocol_version: body.protocol_version } : body);
      // A missed refresh leaves the notice, and an open week, as they are.
      if (refreshing && kind === 'offline') {
        stale = true;
        paint();
        return;
      }
      if (kind !== 'ok' || !body.item || body.item.id !== id) {
        detailNeedsView = null;
        detailNeedsFocus = null;
        detailPhase = 'failed';
        weekTicket += 1;
        weekPhase = null;
        weekModel = null;
        weekDay = null;
        weekSeen = false;
        paint();
        publishSelection();
        return;
      }
      const prior = findItem(id);
      const mismatched = Boolean(prior && typeof prior.revision === 'number' && body.item.revision !== prior.revision);
      detailPhase = 'ok';
      const accepted = acceptItem(body);
      if ((accepted === 'drop' || accepted === 'uncertain') && !findItem(id)) {
        if (!opts || !opts.retried) {
          return loadDetail(id, { ...opts, retried: true });
        }
        detailNeedsView = null;
        detailNeedsFocus = null;
        detailPhase = 'failed';
        paint();
        publishSelection();
        return;
      }
      if (accepted === 'uncertain') {
        detailNeedsView = null;
        detailNeedsFocus = null;
        paint();
        publishSelection();
        return;
      }
      const heldSameItem = accepted === 'drop' && Boolean(
        prior
        && (!body.generation || !generation || body.generation === generation)
        && prior.revision === body.item.revision,
      );
      if (weekPhase) {
        detailNeedsView = null;
        detailNeedsFocus = null;
        paint();
        publishSelection();
        return;
      }
      const incomingDay = weekDayOf(findItem(id));
      if (incomingDay) {
        detailNeedsView = null;
        detailNeedsFocus = null;
        await loadWeek(id, stamp, incomingDay, mismatched || (accepted !== 'applied' && !heldSameItem));
        return;
      }
      if (accepted !== 'applied' && !heldSameItem) {
        detailNeedsView = null;
        detailNeedsFocus = null;
        paint();
        publishSelection();
        return;
      }
      detailNeedsView = null;
      detailNeedsFocus = null;
      paint();
      const message = root.querySelector('.notices-message');
      if (focusMessage && message && typeof message.focus === 'function') message.focus();
      publishSelection();
      if (recordView && !mismatched && stamp === navStamp && openId === id) void maybeView(id, stamp);
    }

    function currentHost() {
      return host || pageWin.__solstoneNoticeHost || null;
    }

    let viewFlight = null;

    async function maybeView(id, stamp, snap) {
      if (viewFlight && viewFlight.id === id && viewFlight.stamp === stamp) return viewFlight.promise;
      const promise = runView(id, stamp, snap);
      viewFlight = { id, stamp, promise };
      try {
        return await promise;
      } finally {
        if (viewFlight && viewFlight.promise === promise) viewFlight = null;
      }
    }

    async function runView(id, stamp, snap) {
      if (closed || stamp !== navStamp || openId !== id) return;
      if (phase === 'locked' || skipAutoViewId === id) return;
      if (visibleNoticeId() !== id) return;
      const item = findItem(id);
      if (!item || item.id !== id) return;
      const reported = currentHost();
      if (reported && reported.id && reported.id !== id) return;
      const pending = noticeStore.pending();
      if (viewedOpen === id && !(pending && pending.id === id && pending.op === 'view')) return;
      const row = pending && pending.id === id && pending.op === 'view'
        ? pending
        : {
          id,
          op: 'view',
          operation_id: notice.operationId(),
          generation: snap && snap.generation != null ? snap.generation : generation,
          revision: snap && snap.revision != null ? snap.revision : item.revision,
          attention_revision: snap && snap.attention_revision != null ? snap.attention_revision : item.attention_revision,
        };
      if (stamp !== navStamp || openId !== id) return;
      const intentStamp = ownerIntent;
      holdLocal(id);
      let result;
      let needsDetail = false;
      try {
        result = await noticeStore.postView(row, { clearIntent: false });
        if (closed) return;
        if (ownerIntent !== intentStamp) {
          if (stamp === navStamp && openId === id) paint();
          return;
        }
        if (stamp !== navStamp || openId !== id) {
          if (result && result.body && result.body.item && result.body.item.id === id) {
            if (acceptItem(result.body) === 'applied') paint();
          }
          return;
        }
        if (result && result.kept) return;
        if (skipAutoViewId === id) return;
        viewedOpen = id;
        if (result && result.body && result.body.item) {
          const accepted = acceptItem(result.body);
          if (accepted === 'uncertain') {
            needsDetail = true;
          }
        } else if (result && result.status === 409) {
          if (weekPhase === 'ready') return;
          needsDetail = true;
        }
      } finally {
        releaseLocal(id);
      }
      if (needsDetail) {
        await loadDetail(id, { focus: false, view: false, stamp });
        return;
      }
      if (stamp !== navStamp || openId !== id) return;
      paint();
      publishSelection();
    }

    // Asked at a press. Then answers whether the page has been locked since, also
    // when that lock is over: nothing goes out behind it, or by itself after it.
    function lockedSince() {
      const still = pageWin.solContinuity.visit();
      return () => !still() || notice.covered(doc, pageWin);
    }

    // Whether the journal shows a change whose reply said nothing.
    async function landed(id, op, readFlag) {
      let response = null;
      let body = null;
      try {
        response = closed ? null : await Promise.race([fetchImpl(noticeUrl(id), { method: 'GET' }), gone]);
        body = response && await readJson(response);
      } catch (_) {
        return 'unknown';
      }
      if (closed) return 'unknown';
      if (response.status === 404) return 'gone';
      const item = body && body.item;
      if (classify(response, item ? { protocol_version: body.protocol_version } : body) !== 'ok' || !item || item.id !== id) return 'unknown';
      if (findItem(id)) acceptItem(body);
      return op === 'read' && item.read === readFlag ? 'saved' : 'unknown';
    }

    async function write(op, readFlag) {
      let item = findItem(openId);
      if (!item) return;
      // The same change is on its way, and its ending is this press's too.
      const out = acts.get(item.id);
      if (out && out.op === op && out.read === readFlag) return;
      if (op === 'read' && readFlag === false) {
        skipAutoViewId = item.id;
        if (detailNeedsView && detailNeedsView.id === item.id) detailNeedsView = null;
        const heldView = noticeStore.pending();
        if (heldView && heldView.id === item.id && heldView.op === 'view') noticeStore.setPending(null);
      } else if (op === 'read' && skipAutoViewId === item.id) {
        skipAutoViewId = null;
      }
      const intent = { id: item.id, op, read: readFlag, at: Date.now() };
      const locked = lockedSince();
      let ended;
      intent.over = new Promise((resolve) => { ended = resolve; });
      ownerIntent = intent;
      acts.set(item.id, intent);
      if (op === 'read' || op === 'delete') holdLocal(item.id);
      // Another press on this notice speaks for it now.
      const passed = () => !closed && acts.get(intent.id) !== intent;
      try {
        if (out) {
          // The journal refuses a change that doesn't know of the one before it.
          await out.over;
          if (passed()) return;
          if (closed || locked()) {
            say('unsent', item, intent);
            return;
          }
          item = findItem(item.id) || item;
        }
        const row = asSent({
          id: item.id,
          op,
          read: readFlag,
          generation,
          revision: item.revision,
          attention_revision: item.attention_revision,
        });
        forget(item.id);
        const result = await send(row);
        const pending = { ...row, operation_id: result.operationId };
        if (passed()) {
          // It starts from what this one left.
          if (await landed(item.id, op, readFlag) !== 'unknown') paint();
          return;
        }
        if (result.notSent) {
          // The same one sent before may still have been made.
          if (row.operation_id) noticeStore.setPending(pending);
          say(row.operation_id ? 'unconfirmed' : 'unsent', item, pending);
          return;
        }
        let status = result.status;
        if (unknown(result, op)) {
          if (!closed) noticeStore.setPending(pending);
          const now = await landed(item.id, op, readFlag);
          if (passed()) return;
          if (now === 'unknown') {
            say('unconfirmed', item, pending);
            return;
          }
          if (now === 'saved') {
            noticeStore.setPending(null);
            paint();
            return;
          }
          status = 404;
        }
        if (acts.get(item.id) === intent) acts.delete(item.id);
        if (closed) {
          // With no read to show what stands, a conflict is in doubt as well.
          if (status === 409) say('unconfirmed', item, intent);
          else if (status !== 200 && status !== 404) say('rejected', item);
          return;
        }
        const payload = result.body;
        if (status === 403 || status === 405) {
          noticeStore.setPending(null);
          say('rejected', item);
          return;
        }
        if (status === 409 && (op === 'read' || op === 'delete')) {
          noticeStore.setPending(null);
          // Refused because the notice had changed, maybe to what was asked for.
          // Read while it is open, it says so itself. Else the list says, or its
          // own address when the list leaves it out.
          const here = openId === item.id;
          if (here) removeAsk = false;
          await Promise.race([here ? loadDetail(item.id, { focus: false, view: false }) : refreshList(), gone]);
          const held = findItem(item.id);
          if (held ? op === 'read' && held.read === readFlag : here || await landed(item.id, op, readFlag) !== 'unknown') return;
          if (!acts.has(item.id)) say(closed || stale ? 'unconfirmed' : 'rejected', item, intent);
          return;
        }
        if ((status === 200 || status === 404) && op === 'delete') {
          listTicket += 1;
          if (status === 200 && payload) {
            if (typeof payload.unread_total === 'number') unreadTotal = payload.unread_total;
            if (typeof payload.revision === 'number' && (listRevision == null || payload.revision >= listRevision)) listRevision = payload.revision;
            if (payload.generation) generation = payload.generation;
          }
          noticeStore.setPending(null);
          closeDeletedOpen(item.id);
          paint();
          publishSelection();
          return;
        }
        if (status === 404) {
          noticeStore.setPending(null);
          closeDeletedOpen(item.id);
          paint();
          publishSelection();
          return;
        }
        if (status === 200 && payload && payload.item) {
          const accepted = acceptItem(payload);
          noticeStore.setPending(null);
          if (accepted === 'uncertain') {
            await loadDetail(item.id, { focus: false, view: false });
            return;
          }
          paint();
          return;
        }
        if (status === 409) {
          noticeStore.setPending(null);
          paint();
        } else {
          noticeStore.setPending(pending);
          say('rejected', item, pending);
        }
      } finally {
        if (acts.get(item.id) === intent) acts.delete(item.id);
        if (op === 'read' || op === 'delete') releaseLocal(item.id);
        ended();
      }
    }

    async function loadWeek(id, stamp, day, skipView, quiet) {
      const ticket = ++weekTicket;
      weekSeen = false;
      weekPhase = 'loading';
      weekDay = day;
      weekModel = null;
      const item = findItem(id);
      weekSnap = item ? {
        id,
        generation,
        revision: item.revision,
        attention_revision: item.attention_revision,
      } : null;
      boundIntent = hostIntent();
      detailPhase = 'ok';
      paint();
      publishSelection();
      let response = null;
      let body = null;
      try {
        response = await fetchImpl('/app/home/api/week/' + day, { method: 'GET' });
        body = await readJson(response);
      } catch (_) {
        response = null;
      }
      if (closed || ticket !== weekTicket || openId !== id || stamp !== navStamp) return;
      if (response && response.status === 404) {
        weekPhase = 'deleted';
        weekModel = null;
        paint();
        publishSelection();
        return;
      }
      if (!response || response.status !== 200 || !body || typeof body !== 'object' || Array.isArray(body)) {
        weekPhase = 'failed';
        weekModel = null;
        paint();
        publishSelection();
        return;
      }
      weekModel = body;
      weekPhase = 'ready';
      paint();
      if (closed || ticket !== weekTicket || openId !== id || stamp !== navStamp || weekPhase !== 'ready') {
        publishSelection();
        return;
      }
      const message = root.querySelector('.notices-message');
      if (!quiet && message && typeof message.focus === 'function') message.focus();
      publishSelection();
      if (skipView) return;
      void maybeView(id, stamp, weekSnap);
    }

    function resumeView() {
      if (closed || !openId) return;
      if (weekDay) {
        if (weekPhase !== 'ready') return;
        const slot = root.querySelector('[data-notice-week]');
        if (!weekLanded(slot, weekDay) || !weekShown()) return;
        weekSeen = true;
        publishSelection();
        void maybeView(openId, navStamp, weekSnap);
        return;
      }
      if (detailPhase !== 'ok') return;
      if (visibleNoticeId() !== openId) return;
      publishSelection();
      void maybeView(openId, navStamp);
    }

    function seedColdHistory(id) {
      if (coldSeeded || !id) return;
      coldSeeded = true;
      if (pageWin.solRouter && typeof pageWin.solRouter.arrival === 'function' && pageWin.solRouter.arrival() === 'pop') return;
      const weekUrl = '/app/notifications/' + id;
      if (locationPath() !== weekUrl) return;
      if (typeof history.replace === 'function') history.replace('/app/notifications/');
      if (typeof history.push === 'function') history.push(weekUrl);
    }

    // What was not made is over once the owner has left its notice. A doubt isn't.
    function leaveNote() {
      if (notes.get(openId)?.note !== 'unconfirmed') notes.delete(openId);
    }

    async function open(id, fromPath) {
      const intent = hostIntent();
      if (fromPath && openId === id && weekPhase && (boundIntent === intent || boundIntent === '')) {
        if (boundIntent === '' && intent) boundIntent = intent;
        publishSelection();
        resumeView();
        return;
      }
      if (fromPath && leftIntent && leftIntent.id === id && leftIntent.intent && leftIntent.intent === intent) {
        publishSelection();
        return;
      }
      const stamp = ++navStamp;
      leftIntent = null;
      removeAsk = false;
      leaveNote();
      openId = id;
      landing = null;
      if (!fromPath && history.push) history.push('/app/notifications/' + id, { link: !lastWide });
      detailNeedsView = null;
      detailNeedsFocus = null;
      viewedOpen = null;
      weekPhase = null;
      weekModel = null;
      weekDay = null;
      weekSeen = false;
      weekTicket += 1;
      boundIntent = intent;
      if (!findItem(id)) {
        await loadDetail(id, { focus: true, view: true, stamp, fromPath: Boolean(fromPath) });
        return;
      }
      const day = weekDayOf(findItem(id));
      if (day) {
        await loadWeek(id, stamp, day);
        return;
      }
      detailPhase = 'ok';
      paint();
      const message = root.querySelector('.notices-message');
      if (message && typeof message.focus === 'function') message.focus();
      publishSelection();
      void maybeView(id, stamp);
    }

    function recordBatchResponse(result, row, prevRev) {
      if (result.notSent) return 'unsent';
      const rowId = row.id;
      forget(rowId);
      if (unknown(result, 'read')) {
        unsure.push({ ...row, operation_id: result.operationId });
        batchNeedsRefresh = true;
        // With nothing answering, the rest would only wait as long each.
        return !result || result.uncertain ? 'silent' : 'error';
      }
      if (result.status === 404) {
        closeDeletedOpen(rowId);
        batchNeedsRefresh = true;
        return 'missing';
      }
      if (result.status === 409) {
        // In doubt until a read shows what stands. The next press is a new change.
        unsure.push({ id: rowId, op: 'read', read: row.read, refused: true });
        batchNeedsRefresh = true;
        return 'conflict';
      }
      if (result.status !== 200) {
        batchNote = 'rejected';
        batchNeedsRefresh = true;
        return 'error';
      }
      const body = result.body;
      if (body && typeof body.revision === 'number') {
        batchOwnRevs.add(body.revision);
        if (typeof prevRev === 'number' && body.revision > prevRev + 1) {
          batchNeedsRefresh = true;
        }
      }
      if (body && body.generation && generation && body.generation !== generation) {
        batchNeedsRefresh = true;
      }
      return 'ok';
    }

    async function runBatch(action) {
      if (batchBusy || closed) return;
      batchBusy = true;
      batchNote = null;
      unsent = [];
      batchStartRev = typeof listRevision === 'number' ? listRevision : null;
      batchOwnRevs = new Set();
      batchSseEvents = [];
      batchNeedsRefresh = false;
      paint();
      try {
        await action();
      } finally {
        const queued = batchSseEvents;
        const ownRevs = batchOwnRevs;
        const startRev = batchStartRev;
        let needRefresh = batchNeedsRefresh;
        batchBusy = false;
        batchSseEvents = [];
        batchOwnRevs = new Set();
        batchStartRev = null;
        batchNeedsRefresh = false;
        if (!needRefresh && queued.length) {
          for (const msg of queued) {
            if (msg.generation && generation && msg.generation !== generation) {
              needRefresh = true;
              break;
            }
            if (typeof msg.revision !== 'number') {
              needRefresh = true;
              break;
            }
            if ((startRev == null || msg.revision > startRev) && !ownRevs.has(msg.revision)) {
              needRefresh = true;
              break;
            }
          }
        }
        if (closed) {
          batchNow().forEach((note) => tell(note));
        } else {
          paint();
          if (needRefresh) {
            await refreshList();
            if (!closed && openId) await loadDetail(openId, { focus: false, view: false });
          }
        }
      }
    }

    async function markShown() {
      const snapshot = visibleItems()
        .filter((row) => !row.read && row.kind !== 'test')
        .map((row) => asSent({
          id: row.id,
          op: 'read',
          read: true,
          generation,
          revision: row.revision,
          attention_revision: row.attention_revision,
        }));
      if (!snapshot.length) return;
      const locked = lockedSince();
      const joined = [];
      for (const row of snapshot) {
        if (locked()) {
          unsent = snapshot.slice(snapshot.indexOf(row));
          break;
        }
        const prevRev = typeof listRevision === 'number' ? listRevision : null;
        holdLocal(row.id);
        let result;
        try {
          result = await send(row);
        } finally {
          releaseLocal(row.id);
        }
        const outcome = recordBatchResponse(result, row, prevRev);
        if (outcome === 'unsent') {
          unsent = snapshot.slice(snapshot.indexOf(row));
          break;
        }
        if (closed || outcome === 'silent') {
          unsent = snapshot.slice(snapshot.indexOf(row) + 1);
          break;
        }
        if (outcome !== 'ok') continue;
        const item = result.body && result.body.item;
        const accepted = Boolean(item
          && item.id === row.id
          && item.read === true
          && item.revision === row.revision
          && item.attention_revision === row.attention_revision + 1);
        if (!accepted) {
          batchNeedsRefresh = true;
          continue;
        }
        joined.push({
          id: row.id,
          op: 'read',
          read: false,
          generation: row.generation,
          revision: row.revision,
          attention_revision: row.attention_revision + 1,
        });
        acceptItem(result.body);
      }
      undoRows = joined.length ? joined : null;
    }

    async function undoShown() {
      const rows = Array.isArray(undoRows) ? undoRows.map(asSent) : [];
      if (!rows.length) return;
      undoRows = null;
      const locked = lockedSince();
      for (const row of rows) {
        if (locked()) {
          undoRows = unsent = rows.slice(rows.indexOf(row));
          break;
        }
        const prevRev = typeof listRevision === 'number' ? listRevision : null;
        holdLocal(row.id);
        let result;
        try {
          result = await send(row);
        } finally {
          releaseLocal(row.id);
        }
        const outcome = recordBatchResponse(result, row, prevRev);
        if (outcome === 'unsent') {
          undoRows = unsent = rows.slice(rows.indexOf(row));
          break;
        }
        if (closed) {
          unsent = rows.slice(rows.indexOf(row) + 1);
          break;
        }
        if (outcome === 'silent') {
          undoRows = rows.slice(rows.indexOf(row));
          break;
        }
        if (outcome !== 'ok') continue;
        if (result.body && result.body.item && result.body.item.id === row.id) {
          acceptItem(result.body);
        }
      }
    }

    function inWeekControl(node) {
      return Boolean(node && node.closest && node.closest('[data-notice-week], .week-dashboard'));
    }

    function onClick(event) {
      const node = event.target && event.target.closest ? event.target.closest('[data-action], .notices-row') : event.target;
      if (!node || !root.contains(node)) return;
      if (node.classList && node.classList.contains('notices-row')) {
        event.preventDefault?.();
        open(node.getAttribute('data-id'));
        return;
      }
      const action = node.getAttribute && node.getAttribute('data-action');
      if (action === 'more') loadList(cursor);
      if (action === 'retry') readList();
      if (action === 'retry-detail' && openId) loadDetail(openId, { focus: true, view: viewedOpen !== openId });
      if (action === 'back') leave(false);
      if (action === 'retry-week' && openId && weekDay) loadWeek(openId, navStamp, weekDay);
      if (action === 'remove-ask') {
        removeAsk = true;
        paint();
      }
      if (action === 'remove-cancel') {
        removeAsk = false;
        paint();
      }
      if (action === 'open-today') {
        if (node.getAttribute('aria-disabled') === 'true') event.preventDefault?.();
      }
      if (action === 'filter-all') {
        filterUnread = false;
        pagesLoaded = 1;
        batchNote = null;
        loadList(null);
      }
      if (action === 'filter') {
        // Keep a notice open while it becomes read in Unread, but don't
        // carry a read selection over from All.
        const selected = findItem(openId);
        const dropSelection = !filterUnread && openId && (!selected || selected.read || selected.kind === 'test');
        filterUnread = true;
        if (dropSelection) leave(false);
        pagesLoaded = 1;
        batchNote = null;
        loadList(null);
      }
      if (action === 'mark-shown') runBatch(markShown);
      if (action === 'undo' && !inWeekControl(node)) runBatch(undoShown);
      if (action === 'read') {
        const item = findItem(openId);
        write('read', item ? !item.read : true);
      }
      if (action === 'remove') write('delete');
      if (action === 'open') {
        const item = findItem(openId);
        const parsed = item && notice.parseTarget(item.target);
        if (!parsed) {
          event.preventDefault?.();
          return;
        }
        noticeStore.setIntent({
          id: item.id,
          intent: notice.operationId(),
          target: item.target,
          generation,
          revision: item.revision,
          attention_revision: item.attention_revision,
        });
      }
    }

    function leave(fromPop) {
      navStamp += 1;
      weekTicket += 1;
      const rowId = openId;
      const intent = hostIntent();
      if (rowId && intent) leftIntent = { id: rowId, intent };
      leaveNote();
      landOn(rowId);
      openId = null;
      removeAsk = false;
      weekPhase = null;
      weekModel = null;
      weekDay = null;
      weekSeen = false;
      detailPhase = null;
      detailNeedsView = null;
      detailNeedsFocus = null;
      viewedOpen = null;
      pageWin.__solstoneNoticeSelection = null;
      if (!fromPop && rowId && history.push) history.push('/app/notifications/', { back: true });
      paint();
    }

    function onKey(event) {
      if (event.key !== 'Enter' && event.key !== ' ') return;
      const node = event.target;
      if (!node || !node.classList) return;
      if (inWeekControl(node)) return;
      if (node.classList.contains('notices-row')) {
        event.preventDefault?.();
        open(node.getAttribute('data-id'));
        return;
      }
      if (node.getAttribute && node.getAttribute('data-action')) {
        const tag = String(node.tagName || '').toUpperCase();
        if (tag === 'A') {
          if (event.key === 'Enter' && node.getAttribute('aria-disabled') === 'true') {
            event.preventDefault?.();
          }
          return;
        }
        event.preventDefault?.();
        onClick(event);
      }
    }

    function syncPath() {
      const id = detailIdFromPath();
      if (id === openId) return null;
      if (id) return open(id, true);
      if (openId) leave(true);
      return null;
    }

    async function onChanged(message) {
      if (closed || !message || message.tract !== 'notifications' || message.event !== 'changed') return;
      if (batchBusy) {
        batchSseEvents.push(message);
        return;
      }
      if (message.generation && generation && message.generation !== generation) {
        listRevision = null;
      }
      await refreshList();
      if (!closed && openId) await loadDetail(openId, { focus: false, view: false });
    }

    async function onConnection(state) {
      const wasUp = connectionUp;
      connectionUp = Boolean(state && state.connected);
      if (!connectionUp) {
        // A stream that opens again after a return is no new gap.
        if (wasUp !== false || state?.state !== 'connecting') connectionWasDown = true;
        return;
      }
      if (!connectionWasDown) return;
      // The return from a lost link can be told in the same turn, and it reads all
      // of this itself.
      await null;
      if (closed || !connectionWasDown) return;
      connectionWasDown = false;
      if (batchBusy) {
        batchNeedsRefresh = true;
        return;
      }
      refreshList();
      if (openId) loadDetail(openId, { focus: false, view: false });
    }

    // Back in use, after a lock too: the list and the open notice are read again,
    // and with them whatever became of a change nobody could confirm.
    function onReturn() {
      if (closed) return;
      connectionWasDown = false;
      if (batchBusy) {
        batchNeedsRefresh = true;
        return;
      }
      refreshList();
      if (!openId) return;
      if (weekPhase === 'failed' && weekDay) loadWeek(openId, navStamp, weekDay, false, true);
      else loadDetail(openId, { focus: false, view: false });
    }

    async function setHost(next) {
      const ticket = ++hostTicket;
      const sameIntent = Boolean(next && host && next.id && next.id === host.id && next.intent === host.intent);
      const repeat = sameIntent && openId === next.id && (
        viewedOpen === next.id
        || (viewFlight && viewFlight.id === next.id)
        || skipAutoViewId === next.id
      );
      host = next || null;
      if (next && next.id && !repeat) hostOpen = open(next.id, true);
      if (hostOpen) await hostOpen;
      if (ticket !== hostTicket) return;
      if (!weekDay && openId && viewedOpen !== openId && !(viewFlight && viewFlight.id === openId) && skipAutoViewId !== openId && notice.viewAllowed(doc, host, pageWin)) {
        await maybeView(openId, navStamp);
      }
      if (ticket !== hostTicket) return;
      publishSelection();
      resumeView();
    }

    root.addEventListener('click', onClick);
    root.addEventListener('keydown', onKey);
    const weekChrome = (pageWin && pageWin.HomeWeek) || global.HomeWeek;
    if (weekChrome && typeof weekChrome.bindDocument === 'function') {
      weekChrome.bindDocument(doc, env.ctx || null);
    }
    const listen = (target, type, fn) => {
      if (env.ctx && typeof env.ctx.on === 'function') env.ctx.on(target, type, fn);
      else if (target && typeof target.addEventListener === 'function') target.addEventListener(type, fn);
    };
    listen(doc, 'visibilitychange', resumeView);
    listen(pageWin, 'sol-host-state', resumeView);
    listen(pageWin, 'sol-dashboard-unlocked', resumeView);
    listen(pageWin, 'resize', () => {
      if (closed) return;
      const nextWide = (root.clientWidth || 0) >= 720;
      if (nextWide !== lastWide) paint();
    });
    let coverObserver = null;
    const CoverObserver = pageWin.MutationObserver;
    if (typeof CoverObserver === 'function' && doc.documentElement) {
      try {
        coverObserver = new CoverObserver(() => resumeView());
        coverObserver.observe(doc.documentElement, { attributes: true, attributeFilter: ['data-dashboard-covered'] });
        if (env.ctx && typeof env.ctx.observe === 'function') env.ctx.observe(coverObserver);
      } catch (_) {
        coverObserver = null;
      }
    }
    const onHost = () => setHost(pageWin.__solstoneNoticeHost || null);
    // After a back another journal may answer at this address by now, so a notice is
    // read, and told as seen, once this one has said that it is still the same.
    const onPop = async () => {
      const id = detailIdFromPath();
      if (id && id !== openId && !(await env.ctx?.sameJournal?.() ?? true)) return;
      syncPath();
    };
    const readVisibleNoticeId = function () { return visibleNoticeId(); };
    if (env.ctx && typeof env.ctx.global === 'function') {
      env.ctx.global('__solstoneVisibleNoticeId', readVisibleNoticeId);
    } else {
      pageWin.__solstoneVisibleNoticeId = readVisibleNoticeId;
    }
    if (env.ctx && typeof env.ctx.on === 'function') {
      if (typeof env.ctx.listen === 'function') env.ctx.listen('notifications', onChanged);
      if (typeof env.ctx.onConnectionState === 'function') env.ctx.onConnectionState(onConnection);
      if (typeof env.ctx.onReturn === 'function') env.ctx.onReturn(onReturn);
      env.ctx.on(pageWin, 'solstone:notice-host', onHost);
      env.ctx.on(pageWin, 'popstate', onPop);
      if (typeof env.ctx.onDispose === 'function') {
        env.ctx.onDispose(() => {
          closed = true;
          sayGone();
          navStamp += 1;
          pageWin.__solstoneNoticeSelection = null;
          if (!env.ctx || typeof env.ctx.global !== 'function') {
            pageWin.__solstoneVisibleNoticeId = function () { return null; };
          }
          if (coverObserver && typeof coverObserver.disconnect === 'function') coverObserver.disconnect();
        });
      }
    } else {
      if (pageWin.appEvents && typeof pageWin.appEvents.listen === 'function') {
        pageWin.appEvents.listen('notifications', onChanged);
      }
      if (pageWin.appEvents && typeof pageWin.appEvents.onConnectionState === 'function') {
        pageWin.appEvents.onConnectionState(onConnection);
      }
      pageWin.addEventListener?.('solstone:notice-host', onHost);
      pageWin.addEventListener?.('popstate', onPop);
    }

    const fromPath = detailIdFromPath();
    const hostPromise = setHost(pageWin.__solstoneNoticeHost || null);
    let detailPromise = null;
    if (fromPath && !openId) {
      openId = fromPath;
      seedColdHistory(fromPath);
      // Coming back, the shell puts the focus where it was.
      detailPromise = loadDetail(fromPath, { focus: !back, view: true, stamp: navStamp, fromPath: true });
    } else if (fromPath && openId === fromPath) {
      seedColdHistory(fromPath);
    }
    env.ctx?.keep?.({
      save: () => ({
        // Until it has been read again, what there was is what there is.
        state: hasLoadedList || !back ? { unread: filterUnread, pages: pagesLoaded, unreadByOwner: skipAutoViewId } : back,
      }),
    });
    const listPromise = readList();
    const ready = Promise.all([listPromise, detailPromise || hostPromise]).then(() => {
      if (closed || (env.ctx && env.ctx.disposed)) return;
      if (env.ctx && typeof env.ctx.ready === 'function') {
        env.ctx.ready(phase === 'ok' ? (items.length ? 'content' : 'empty') : 'error');
      }
      const focusOpen = openId;
      const focusNow = () => {
        if (closed || openId !== focusOpen || !focusOpen) return;
        const message = root.querySelector('.notices-message');
        if (back || !message || message.getAttribute('data-id') !== focusOpen || typeof message.focus !== 'function') return;
        message.focus();
      };
      if (typeof queueMicrotask === 'function') queueMicrotask(focusNow);
    });

    return {
      onChanged,
      onConnection,
      setHost,
      open,
      loadList,
      refreshList,
      paint,
      syncPath,
      ready,
      items: () => items,
      unread: () => unreadTotal,
      phase: () => phase,
      openId: () => openId,
      stale: () => stale,
    };
  }

  // The list, and the notice the address names. One that is gone has its own
  // words, and so does a journal without this list.
  async function needs(route, read) {
    const id = noticeIdOf(route.pathname);
    await Promise.all([listUrl(null, Boolean(route.place?.unread)), id && noticeUrl(id)].filter(Boolean)
      .map((url) => read(url, { usable: [404] })));
  }

  function mount(ctx) {
    create({
      document: global.document,
      location: global.location,
      fetch: (ctx && ctx.fetch) || global.fetch.bind(global),
      history: ctx && ctx.history,
      storage: ctx && ctx.storage,
      host: global.__solstoneNoticeHost || null,
      global,
      ctx: ctx || null,
    });
  }

  const api = { create, mount, classify, dayKey };
  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  if (global.SolViews && typeof global.SolViews.register === 'function') {
    global.SolViews.register('notifications', { needs, mount, ownsSubpaths: true });
  }
})(typeof window !== 'undefined' ? window : globalThis);
