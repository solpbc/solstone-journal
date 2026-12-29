// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  // The originals page is part of home. Home's mount hands it its context,
  // and the list goes with home.
  let reportHomeReady = function () {};
  let originalsCtx = null;

  const LIST_URL = '/app/home/api/removals';
  const GROUP_URL = LIST_URL + '/group';
  const REVIEW_URL = LIST_URL + '/review';
  const SELECTION_URL = LIST_URL + '/selection';
  const APPROVE_URL = '/app/home/api/approve';
  const DECLINE_URL = '/app/home/api/decline';
  const RECOVER_URL = '/app/home/api/recover';
  // Originals your retention settings marked wait here, and are recovered or
  // erased sooner here.
  const TRASH_URL = '/app/settings#trash';
  const MAX_SELECTED_MARKS = 32;
  const POLL_INTERVAL_MS = 2000;
  // How long a group's answer waits for one reply. A read that takes longer
  // hasn't been answered; a write that does may still have been done.
  const READ_WAIT_MS = 30000;
  const WRITE_WAIT_MS = 60000;
  // The groups shown before the owner asks for the rest.
  const GROUPS_SHOWN = 6;
  let retired = false;
  let mountEpoch = 0;
  let activeAction = null;

  let card = null;
  let mountedRoot = null;
  let rows = [];
  let listState = '';
  let reviewContext = null;
  let refreshGeneration = 0;
  let renderGeneration = 0;
  let confirmation = null;
  let outcomeHtml = '';
  let selected = new Set();
  let pageOffset = 0;
  let nextOffset = null;
  let totalRows = 0;
  let allFromRetention = false;
  let previousOffsets = [];
  // What is on the page now, so a check that changes nothing leaves the page,
  // and where the owner is in it, alone.
  let shown = null;
  // The days a moved original waits in the trash, from the list; null when it
  // didn't say, and the dialog uses its forms without a number.
  let trashDays = null;
  // Every month and device with something waiting, and the one the list is
  // narrowed to, if any.
  let groups = [];
  let filter = null;
  let allGroups = false;
  // The group that was asked for and couldn't be read.
  let unreadGroup = null;
  // The latest dialog asked for. An answer about any other comes too late.
  let asking = 0;
  // The one of those still waiting for its rows to be counted, 0 when none is.
  // Any other press ends the wait.
  let counting = 0;
  // The ticked rows were asked about and couldn't be counted.
  let unreadSelection = false;
  // The ticks the owner left, until the list is read again: each row's id, and
  // what it held.
  let leftTicked = null;
  // The approval the last list read found at work, whoever started it.
  let runningNow = null;
  // An answer for a whole group, given in batches while this page is open.
  let run = null;
  let whenSeen = [];

  function escapeHtml(value) {
    return String(value ?? '').replace(/[&<>"']/g, (char) => ({
      '&': '&amp;',
      '<': '&lt;',
      '>': '&gt;',
      '"': '&quot;',
      "'": '&#39;'
    })[char]);
  }

  const { renderHtml, cardinalQuantity } = window.JournalI18n;

  function quantity(count) {
    return ['quantity', cardinalQuantity(count)];
  }

  function originalCount(count) {
    return ['original_count', String(count)];
  }

  function request(url, options) {
    if (!originalsCtx) return window.apiJson(url, options);
    // Anything but a read is sent once, whatever becomes of its answer.
    if (options?.method) return originalsCtx.write(url, options);
    // Every read of the list asks for the list as it is now.
    return originalsCtx.read(url, Object.assign({ fresh: true }, options));
  }

  function formatBytes(bytes) {
    const value = Number(bytes) || 0;
    if (value < 1000) return value + ' B';
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    let amount = value;
    let unit = 'KB';
    for (let index = 1; index < units.length; index += 1) {
      if (amount < 1000) break;
      amount /= 1000;
      unit = units[index];
    }
    return amount >= 1000 && unit === 'TB'
      ? window.JournalI18n.decimal(amount / 1000, 1) + ' PB'
      : window.JournalI18n.decimal(amount, 1) + ' ' + unit;
  }

  // The day the trash erases what moved there: always a date (`tue nov 17`),
  // because the sentence counts what it erases and can't also change for
  // "tomorrow". The journal's day. Empty when it can't be read, and the
  // sentence leaves the date out.
  function eraseDate(eraseAt) {
    const instant = new Date(eraseAt);
    if (!eraseAt || Number.isNaN(instant.getTime()) || !window.JournalClock) return '';
    return window.JournalI18n.dateInSentence(window.JournalFormat.dayFull(window.JournalClock.dayKey(instant)));
  }

  function streamLabel(stream, { sourceEnglish = false } = {}) {
    if (stream === '_default') return null;
    return typeof stream === 'string' ? window.JournalFormat.stream(stream, { sourceEnglish }) : null;
  }

  // The list is a deletion decision, so every row carries an anchored date
  // rather than the relative label the rest of the app uses, and the time of
  // the material it covers so two rows from one day and one stream are told
  // apart before anything is deleted. G1-30. The clock is the page's own:
  // seconds are noise on a decision made by the day, and a second convention
  // made the list read like a log file. G1-202.
  function identityLabel(row, { sourceEnglish = false } = {}) {
    const date = window.JournalFormat.dayFull(row.day, { sourceEnglish });
    const time = window.JournalFormat.segmentTimeOfDay(row.dir, { omitMissing: true, sourceEnglish });
    return time === null ? date : date + ' ' + time;
  }

  function identityText(row) {
    const stream = streamLabel(row.stream);
    if (stream === null) return escapeHtml(identityLabel(row));
    return renderHtml('journal.window.home.originals.row.identity.stream', [['date_and_time', identityLabel(row)], ['stream_name', stream]]);
  }

  // The label now names the source the way the owner would say it, so the
  // exact stream key rides along in the title where a deletion decision can
  // still be checked against it. G1-203.
  function identity(text, row) {
    const key = row && typeof row.stream === 'string' && row.stream !== '_default' ? row.stream : null;
    const title = key ? ' title="' + escapeHtml(key) + '"' : '';
    return '<p class="removals-card-identity" data-removal-identity' + title + '>' + text + '</p>';
  }

  // What the row's original says, or why there are no words to show.
  const LINES = {
    heard: 'journal.window.home.originals.row.says.heard',
    shown: 'journal.window.home.originals.row.says.shown',
    described: 'journal.window.home.originals.row.says.described',
    nothing_heard: 'journal.window.home.originals.row.says.nothing.heard',
    nothing_shown: 'journal.window.home.originals.row.says.nothing.shown',
    not_read: 'journal.window.home.originals.row.says.not.read',
    unreadable: 'journal.window.home.originals.row.says.unreadable',
    private: 'journal.window.home.originals.row.says.private'
  };

  function recordingHref(row) {
    return '/app/memories/' + encodeURIComponent(row.day ?? '') + '?stream=' + encodeURIComponent(row.stream ?? '')
      + '#' + encodeURIComponent(row.dir ?? '');
  }

  function lineHtml(row) {
    const says = row.line?.says;
    const key = Object.hasOwn(LINES, says ?? '') ? LINES[says] : null;
    const words = typeof row.line?.text === 'string' ? row.line.text : null;
    const line = key === null ? '' : '<p class="removals-card-line' + (words === null ? ' removals-card-line--none' : '') + '" data-removal-line="' + says + '">'
      + renderHtml(key, words === null ? [] : [['words', words]]) + '</p>';
    return line + '<p class="removals-card-open"><a data-place-part="open" data-look="moment" aria-haspopup="dialog" href="' + escapeHtml(recordingHref(row)) + '">'
      + renderHtml('journal.window.home.originals.row.preview') + '</a></p>';
  }

  function rowCount(row) {
    return Number(row.count) || 0;
  }

  // selection-wide originals count; for a one-row selection it equals today's rowCount(row); for a bulk selection it is never one selected row's count
  function selectionOriginals(rows) {
    return rows.reduce(function (total, row) {
      return total + rowCount(row);
    }, 0);
  }

  function origin(row) {
    return row.origin === 'offload' ? 'offload' : 'policy';
  }

  // Every row used to restate what marked it and the "nothing else goes with
  // it" clause, so four rows said the same two sentences four times. Those two
  // clauses are shared, not per-row: listNoteHtml() states them once above the
  // list. The row keeps only what actually differs between rows, which is the
  // date and stream, the count and size, and its own two actions.
  function selectionLabel(id, checked) {
    const checkbox = document.createElement('input');
    checkbox.type = 'checkbox';
    checkbox.setAttribute('data-removal-select', '');
    checkbox.setAttribute('data-place-part', 'select');
    checkbox.setAttribute('data-mark-id', id);
    if (checked) checkbox.setAttribute('checked', '');
    const label = document.createElement('span');
    label.append(...window.JournalI18n.renderMarkup('journal.window.home.originals.selection.label', [], {
      fixed: { checkbox }
    }));
    return label.innerHTML;
  }

  function markedRow(row) {
    const count = rowCount(row);
    const checked = selected.has(row.id);
    const rowSize = typeof row.bytes === 'number' && Number.isFinite(row.bytes)
      ? formatBytes(row.bytes)
      : String(row.size ?? '');
    return '<article class="removals-card-row" data-removal-row data-mark-id="' + escapeHtml(row.id) + '" data-place="' + escapeHtml(row.id) + '">'
      + identity(identityText(row), row)
      + lineHtml(row)
      + '<label class="removals-select">' + selectionLabel(row.id, checked) + '</label>'
      + '<p class="removals-card-what">' + renderHtml('journal.window.home.originals.row.contents.count', [quantity(count), originalCount(count), ['size', rowSize]]) + '</p>'
      + '<button type="button" data-place-part="delete" data-removal-action="approve" data-mark-id="' + escapeHtml(row.id) + '">'
      + renderHtml('journal.window.home.originals.copy.row.delete')
      + '</button>'
      + '<button type="button" data-place-part="keep" data-removal-action="decline" data-mark-id="' + escapeHtml(row.id) + '">'
      + renderHtml('journal.window.home.originals.copy.row.keep')
      + '</button>'
      + '</article>';
  }

  function failedRow(row) {
    return '<article class="removals-card-row" data-removal-row data-mark-id="' + escapeHtml(row.id) + '" data-place="' + escapeHtml(row.id) + '">'
      + identity(identityText(row), row)
      + lineHtml(row)
      + '<p class="removals-card-failed-badge">' + renderHtml('journal.window.home.originals.copy.failed.badge') + '</p>'
      + '<p class="removals-card-failed-body">'
      + renderHtml('journal.window.home.originals.copy.failed.body')
      + '</p>'
      + '</article>';
  }

  // The offer a tick was an answer to. A recording that was kept and is offered
  // again has the same id and the same files, and is another question: only the
  // time it was put on the list tells the two apart.
  function heldBy(row) {
    return [row.id, row.marked_at, row.bytes ?? row.size ?? null].join(' ');
  }

  function markedRows() {
    return rows.filter(function (row) {
      return row.state === 'marked';
    });
  }

  function selectedRows() {
    return markedRows().filter(function (row) {
      return selected.has(row.id);
    });
  }

  function cardRows() {
    return rows.map(function (row) {
      return row.state === 'failed' ? failedRow(row) : markedRow(row);
    }).join('');
  }

  function total() {
    return markedRows().reduce(function (value, row) {
      value.count += rowCount(row);
      value.bytes += Number(row.bytes) || 0;
      return value;
    }, { count: 0, bytes: 0 });
  }

  // Why these originals are here, before anything else on the page. When the
  // retention settings marked everything that waits, on every page and in every
  // group, it says so and links there. Otherwise it keeps the wider sentence.
  function subheadHtml() {
    if (!allFromRetention) return renderHtml('journal.window.home.originals.copy.card.subhead');
    const settings = document.createElement('a');
    settings.setAttribute('href', '/app/settings/#storage');
    const sentence = document.createElement('span');
    sentence.append(...window.JournalI18n.renderMarkup('journal.window.home.originals.copy.card.subhead.retention', [], {
      elements: { settings }
    }));
    return sentence.innerHTML;
  }

  // The clauses every marked row shares, stated once above the list: one
  // sentence per origin actually present, then the promise that deleting an
  // original takes nothing else with it. Each origin sentence carries its own
  // count, because on a mixed list a bare "this" or "these" leaves the reader
  // no way to tell which rows the sentence covers. Counted over every marked
  // row on this page, agreeing with its totals and selection scope.
  function listNoteHtml() {
    const marked = markedRows();
    if (marked.length === 0) return '';
    const present = { policy: false, offload: false };
    const originals = { policy: 0, offload: 0 };
    marked.forEach(function (row) {
      const key = origin(row);
      present[key] = true;
      originals[key] += rowCount(row);
    });
    const notes = [];
    if (present.policy) notes.push(renderHtml('journal.window.home.originals.row.marked.by.retention', [quantity(originals.policy), originalCount(originals.policy)]) + ' ' + renderHtml('journal.window.home.originals.row.marked.by.retention.detail'));
    if (present.offload) notes.push(renderHtml('journal.window.home.originals.row.copied.by.backup', [quantity(originals.offload), originalCount(originals.offload)]) + ' ' + renderHtml('journal.window.home.originals.row.copied.by.backup.detail', [quantity(originals.offload)]));
    notes.push(renderHtml('journal.window.home.originals.row.nothing.else.goes', [quantity(originals.policy + originals.offload)]));
    return '<p class="removals-card-origin" data-removals-note>' + notes.join(' ') + '</p>';
  }

  // The choices for a selection appear with one. The cap on it is stated where
  // it can act: on the live count, at the moment a selection passes it. G1-204.
  function toolbarHtml() {
    if (markedRows().length === 0) return '';
    const n = selected.size;
    const selectAll = '<button type="button" data-removal-action="select-all">' + renderHtml('journal.window.home.originals.copy.bulk.select.all') + '</button>';
    if (n === 0) return '<div class="removals-card-toolbar">' + selectAll + '</div>';
    const count = n > MAX_SELECTED_MARKS
      ? renderHtml('journal.window.home.originals.bulk.selection.over.cap', [['selected_count', String(n)], ['selection_limit', String(MAX_SELECTED_MARKS)]])
      : renderHtml('journal.window.home.originals.bulk.selection.count', [quantity(n), ['selected_count', String(n)]]);
    return '<div class="removals-card-toolbar removals-card-toolbar--selected">'
      + '<span role="status">' + count + '</span>'
      + '<button type="button" data-removal-action="delete-selected">' + renderHtml('journal.window.home.originals.copy.bulk.delete') + '</button>'
      + '<button type="button" data-removal-action="keep-selected">' + renderHtml('journal.window.home.originals.copy.bulk.keep') + '</button>'
      + selectAll
      + '<button type="button" data-removal-action="clear-selection">' + renderHtml('journal.window.home.originals.copy.bulk.clear') + '</button>'
      + (unreadSelection ? '<p class="removals-card-failed-badge" role="alert">' + renderHtml('journal.window.home.originals.group.unread') + '</p>' : '')
      + '<p class="removals-card-scope">' + renderHtml('journal.window.home.originals.copy.page.selection') + '</p>'
      + '</div>';
  }

  // Nothing is deleted or kept from here while a deletion is at work, whoever
  // started it, or while an answer for a group is being carried out.
  function busy() {
    return !!activeAction?.locked || !!run?.going;
  }

  // Why nothing can be deleted or kept just now, at the top of the page.
  function waitHtml() {
    if (run?.going || activeAction?.kind !== 'approve' || !activeAction.locked) return '';
    const over = ['held', 'unknown'].includes(activeAction.phase);
    return '<p class="removals-card-running" role="status">' + renderHtml(over
      ? 'journal.window.home.originals.copy.operation.' + activeAction.phase
      : 'journal.window.home.originals.group.wait') + '</p>';
  }

  function groupKey(group) {
    return group.month + '/' + group.device;
  }

  // A group is deleted by its name, so no name may cover more than the group:
  // one with no device recorded says that, never the month alone, and where
  // two devices carry one label the key behind it is part of the name.
  function groupName(group) {
    const label = window.JournalFormat.stream(group.device);
    const shared = group.device !== '_default' && groups.some(function (other) {
      return other.device !== group.device && window.JournalFormat.stream(other.device) === label;
    });
    return window.JournalI18n.render('journal.window.home.originals.row.identity.stream', [
      ['date_and_time', window.JournalFormat.month(group.month)], ['stream_name', shared ? label + ' (' + group.device + ')' : label]
    ]);
  }

  function counted(name, count) {
    return [name, Number(count).toLocaleString(window.JournalI18n.formatLocale)];
  }

  function unfinishedHtml(count) {
    return renderHtml('journal.window.home.originals.group.unfinished', [quantity(count), counted('recording_count', count)]);
  }

  function groupHtml(group, index) {
    const key = groupKey(group);
    const id = 'removals-group-' + index;
    const button = function (action, message) {
      return '<button type="button" data-removal-action="' + action + '" data-mark-id="' + escapeHtml(key) + '" aria-describedby="' + id + '">'
        + renderHtml(message) + '</button>';
    };
    const open = filter && groupKey(filter) === key;
    return '<article class="removals-group" data-removal-group>'
      + '<p class="removals-card-identity" id="' + id + '"' + (group.device === '_default' ? '' : ' title="' + escapeHtml(group.device) + '"') + '>' + escapeHtml(groupName(group)) + '</p>'
      + (group.originals > 0 ? '<p class="removals-card-what">' + renderHtml('journal.window.home.originals.row.contents.count',
        [quantity(group.originals), counted('original_count', group.originals), ['size', formatBytes(group.bytes)]]) + '</p>' : '')
      + (group.failed > 0 ? '<p class="removals-card-what">' + unfinishedHtml(group.failed) + '</p>' : '')
      + '<div class="removals-group-choices">'
      + (group.originals > 0 ? button('group-delete', 'journal.window.home.originals.copy.row.delete') + button('group-keep', 'journal.window.home.originals.copy.row.keep') : '')
      + (open ? '' : button('open-group', 'journal.window.home.originals.group.open'))
      + '</div>'
      + (unreadGroup === key ? '<p class="removals-card-failed-badge" role="alert">' + renderHtml('journal.window.home.originals.group.unread') + '</p>' : '')
      + (confirmation?.kind === 'group' && groupKey(confirmation.group) === key ? groupConfirmHtml() : '')
      + '</article>';
  }

  function groupsHtml() {
    if (groups.length === 0) return '';
    const listed = filter ? groups.filter(function (group) { return groupKey(group) === groupKey(filter); }) : groups;
    const shownGroups = allGroups ? listed : listed.slice(0, GROUPS_SHOWN);
    const more = listed.length - shownGroups.length;
    return '<section class="removals-groups"><h2>' + renderHtml('journal.window.home.originals.group.heading') + '</h2>'
      + shownGroups.map(groupHtml).join('')
      + (more > 0 ? '<button type="button" data-removal-action="more-groups">' + renderHtml('journal.window.home.originals.group.show.more', [counted('group_count', more)]) + '</button>' : '')
      + (filter ? '<button type="button" data-removal-action="show-all">' + renderHtml('journal.window.home.originals.group.show.all') + '</button>' : '')
      + '</section>';
  }

  function groupConfirmHtml() {
    const { act, group, set } = confirmation;
    const name = [['group_name', groupName(group)]];
    const moved = set.to_trash;
    const gone = set.permanent;
    const leftOut = set.failed + set.left_out.length;
    const sized = function (part) { return [quantity(part.count), counted('original_count', part.count), ['size', formatBytes(part.bytes)]]; };
    const last = [
      leftOut > 0 ? renderHtml('journal.window.home.originals.group.left.out', [quantity(leftOut), counted('recording_count', leftOut)]) : '',
      renderHtml('journal.window.home.originals.group.stay.open')
    ].filter(Boolean);
    let heading, paragraphs, go;
    if (act === 'decline') {
      heading = renderHtml('journal.window.home.originals.group.keep.heading', name);
      const back = [
        set.policy ? renderHtml('journal.window.home.originals.group.keep.retention') : '',
        set.backup ? renderHtml('journal.window.home.originals.group.keep.backup') : ''
      ].filter(Boolean);
      const all = moved.count + gone.count;
      paragraphs = [renderHtml('journal.window.home.originals.group.keep.count', sized({ count: all, bytes: moved.bytes + gone.bytes })), back.join(' ')];
      go = renderHtml('journal.window.home.originals.copy.row.keep');
    } else {
      heading = renderHtml('journal.window.home.originals.group.delete.heading', name);
      const days = set.trash_days === null ? [] : [['days_quantity', cardinalQuantity(set.trash_days)], ['retention_days', String(set.trash_days)]];
      paragraphs = [
        moved.count > 0 ? [
          renderHtml('journal.window.home.originals.group.delete.trash', sized(moved)),
          renderHtml(days.length ? 'journal.window.home.originals.confirm.trash.until.erase.named.stream.third' : 'journal.window.home.originals.confirm.trash.named.stream.third', [quantity(moved.count), ...days]),
          renderHtml('journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth', [quantity(moved.count)])
        ].join(' ') : '',
        gone.count > 0 ? [
          renderHtml('journal.window.home.originals.group.delete.permanent', sized(gone)),
          renderHtml('journal.window.home.originals.confirm.delete.named.stream.second'),
          renderHtml('journal.window.home.originals.confirm.delete.named.stream.fourth')
        ].join(' ') : '',
        renderHtml('journal.window.home.originals.group.delete.rest')
      ].filter(Boolean);
      go = gone.count > 0
        ? renderHtml('journal.window.home.originals.confirm.delete.action', [quantity(moved.count + gone.count)])
        : renderHtml('journal.window.home.originals.copy.confirm.go.trash');
    }
    return confirmSection(heading, paragraphs.concat(last), go, act === 'decline' || gone.count === 0);
  }

  // Files a deletion took that the journal couldn't place: the trash wasn't
  // readable, and they are never called deleted on a guess.
  function unplacedHtml(count) {
    return renderHtml('journal.window.home.originals.receipt.placed.unknown', [quantity(count), counted('original_count', count)]);
  }

  // Where a group's answer has got to, then what came of it. What was done is
  // counted from the receipts alone; what is left is what the list says.
  function runHtml() {
    if (!run) return '';
    if (run.halt?.why === 'left') {
      return '<section class="removals-card-outcome removals-card-outcome--trash" data-removal-run><p>'
        + renderHtml('journal.window.home.originals.group.stopped.left', [['group_name', run.name]]) + '</p></section>';
    }
    const done = run.trashed + run.removed + run.unplaced + run.kept;
    let html = '<h2>' + escapeHtml(run.name) + '</h2>';
    if (run.going) {
      const all = run.set.to_trash.count + run.set.permanent.count;
      html += '<p role="status">' + renderHtml(run.act === 'approve' ? 'journal.window.home.originals.group.progress.delete' : 'journal.window.home.originals.group.progress.keep',
        [counted('done_count', done), quantity(all), counted('original_count', all)]) + '</p>'
        + '<p>' + renderHtml(run.stopping ? 'journal.window.home.originals.group.stopping' : 'journal.window.home.originals.group.stay.open') + '</p>'
        + (activeAction?.observationUnavailable ? '<p>' + renderHtml('journal.window.home.originals.copy.operation.unavailable') + '</p>' : '')
        + '<button type="button" data-removal-action="stop-run"' + (run.stopping === 'owner' ? ' disabled' : '') + '>' + renderHtml('journal.window.home.originals.group.stop') + '</button>';
      return '<section class="removals-card-outcome removals-card-outcome--trash" data-removal-run>' + html + '</section>';
    }
    if (run.halt) {
      html += '<p>' + renderHtml('journal.window.home.originals.group.stopped.' + run.halt.why) + '</p>';
      if (run.halt.at) {
        const at = { day: run.halt.at.day, dir: run.halt.at.dir, stream: run.group.device };
        html += '<p class="removals-card-open">' + renderHtml('journal.window.home.originals.group.stopped.look')
          + ' <a href="' + escapeHtml(recordingHref(at)) + '">' + escapeHtml(identityLabel(at)) + '</a></p>';
      }
      html += refusalList(run.halt.said || []);
    }
    const did = [
      run.removed > 0 ? renderHtml('journal.window.home.originals.receipt.deleted', [quantity(run.removed), counted('original_count', run.removed)]) : '',
      run.trashed > 0 ? renderHtml('journal.window.home.originals.receipt.moved.to.trash', [quantity(run.trashed), counted('original_count', run.trashed)]) : '',
      run.unplaced > 0 ? unplacedHtml(run.unplaced) : '',
      run.kept > 0 ? renderHtml('journal.window.home.originals.receipt.kept', [quantity(run.kept), counted('original_count', run.kept)]) : '',
      done === 0 && run.halt && !run.sent ? renderHtml('journal.window.home.originals.group.nothing.done') : ''
    ].filter(Boolean);
    if (did.length) html += '<p>' + did.join(' ') + '</p>';
    if (run.trashed > 0) {
      const erase = eraseDate(run.eraseAt);
      html += '<p>' + (erase
        ? renderHtml('journal.window.home.originals.receipt.space.after.erase', [quantity(run.trashed), ['erase_day', erase]])
        : renderHtml('journal.window.home.originals.receipt.space.without.erase.day', [quantity(run.trashed)])) + '</p>';
    }
    if (run.left) {
      const { originals, failed } = run.left;
      const left = [
        originals > 0 ? renderHtml('journal.window.home.originals.group.left.count', [quantity(originals), counted('original_count', originals)]) : '',
        failed > 0 ? unfinishedHtml(failed) : ''
      ].filter(Boolean);
      html += '<p>' + (left.join(' ') || renderHtml('journal.window.home.originals.group.left.none')) + '</p>';
    }
    if (run.trashed > 0) {
      html += '<p><a href="' + TRASH_URL + '" data-removal-open-trash>' + renderHtml('journal.window.home.originals.copy.done.open.trash') + '</a></p>';
    }
    const quiet = run.removed + run.unplaced === 0 && (!run.halt || ['owner', 'hidden'].includes(run.halt.why));
    return '<section class="removals-card-outcome' + (quiet ? ' removals-card-outcome--trash' : '') + '" data-removal-run>' + html + '</section>';
  }

  function finishHtml() {
    if (!rows.some(function (row) { return row.state === 'failed'; })) return '';
    return '<p class="removals-card-finish"><button type="button" data-removal-action="finish">'
      + renderHtml('journal.window.home.originals.copy.failed.finish')
      + '</button></p>';
  }

  function confirmationHtml() {
    if (!confirmation || confirmation.kind === 'group') return '';
    if (confirmation.kind === 'recover') {
      return '<section class="removals-card-confirm" role="dialog">'
        + '<h2>' + renderHtml('journal.window.home.originals.copy.confirm.recover.heading') + '</h2>'
        + '<p>' + renderHtml('journal.window.home.originals.copy.confirm.recover.body') + '</p>'
        + '<button type="button" data-removal-action="confirm-finish">' + renderHtml('journal.window.home.originals.copy.confirm.recover.go') + '</button>'
        + '<button type="button" data-removal-action="cancel">' + renderHtml('journal.window.home.originals.copy.confirm.cancel') + '</button>'
        + '</section>';
    }
    const confirmRows = confirmation.rows;
    if (confirmRows.length === 1) return confirmSingleRow(confirmRows[0]);
    return confirmSelectedRows(confirmRows, confirmation.counts);
  }

  function retentionDaysArgs() {
    return [
      ['days_quantity', cardinalQuantity(trashDays)],
      ['retention_days', String(trashDays)]
    ];
  }

  function confirmSingleRow(row) {
    const count = rowCount(row);
    const numbered = [quantity(count)];
    const source = {};
    const scope = [quantity(count), originalCount(count), ['date_and_time', identityLabel(row, source)]];
    const stream = streamLabel(row.stream, source);
    if (stream !== null) scope.push(['stream_name', stream]);
    const policy = origin(row) === 'policy';
    const heading = renderHtml('journal.window.home.originals.confirm.delete.heading', numbered);
    const nothingElse = renderHtml('journal.window.home.originals.confirm.delete.named.stream.third', numbered);
    if (policy) {
      const move = stream === null
        ? 'journal.window.home.originals.confirm.trash.until.erase.default.stream.first'
        : 'journal.window.home.originals.confirm.trash.until.erase.named.stream.first';
      const erase = trashDays === null
        ? renderHtml('journal.window.home.originals.confirm.trash.named.stream.third', numbered)
        : renderHtml('journal.window.home.originals.confirm.trash.until.erase.named.stream.third',
          [...numbered, ...retentionDaysArgs()]);
      const sentences = [
        renderHtml(move, scope), nothingElse, erase,
        renderHtml('journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth', numbered)
      ];
      return confirmSection(heading, [sentences.join(' ')],
        renderHtml('journal.window.home.originals.copy.confirm.go.trash'), true);
    }
    const remove = stream === null
      ? 'journal.window.home.originals.confirm.delete.default.stream.first'
      : 'journal.window.home.originals.confirm.delete.named.stream.first';
    const sentences = [
      renderHtml(remove, scope),
      renderHtml('journal.window.home.originals.confirm.delete.named.stream.second'),
      nothingElse,
      renderHtml('journal.window.home.originals.confirm.delete.named.stream.fourth')
    ];
    return confirmSection(heading, [sentences.join(' ')],
      renderHtml('journal.window.home.originals.confirm.delete.action', numbered), false);
  }

  // The counts are the journal's for exactly these rows. The rows' own don't
  // add up to them: two rows can name one file, and it goes one way.
  function confirmSelectedRows(confirmRows, { to_trash: moved, permanent: deleted }) {
    const n = moved + deleted;
    // Every row names the same one file, so the row that says where it goes
    // speaks for all of them.
    const one = n === 1 && confirmRows.find(row => (origin(row) === 'offload') === (deleted === 1));
    if (one) return confirmSingleRow(one);
    const selectedRows = [quantity(confirmRows.length)];
    const heading = renderHtml('journal.window.home.originals.confirm.delete.heading', selectedRows);
    if (deleted === 0) {
      const erase = trashDays === null
        ? renderHtml('journal.window.home.originals.confirm.bulk.trash.third')
        : renderHtml('journal.window.home.originals.confirm.bulk.trash.until.erase.third', retentionDaysArgs());
      const sentences = [
        renderHtml('journal.window.home.originals.confirm.bulk.trash.until.erase.first', [originalCount(n)]),
        renderHtml('journal.window.home.originals.confirm.bulk.delete.third'),
        erase,
        renderHtml('journal.window.home.originals.confirm.bulk.trash.until.erase.fourth')
      ];
      return confirmSection(heading, [sentences.join(' ')],
        renderHtml('journal.window.home.originals.copy.confirm.go.trash'), true);
    }
    const unavailable = renderHtml('journal.window.home.originals.confirm.delete.named.stream.second');
    const go = renderHtml('journal.window.home.originals.confirm.delete.action', selectedRows);
    if (moved === 0) {
      const sentences = [
        renderHtml('journal.window.home.originals.confirm.bulk.delete.first', [originalCount(n)]),
        unavailable,
        renderHtml('journal.window.home.originals.confirm.bulk.delete.third'),
        renderHtml('journal.window.home.originals.confirm.delete.named.stream.fourth')
      ];
      return confirmSection(heading, [sentences.join(' ')], go, false);
    }
    const offload = [
      renderHtml('journal.window.home.originals.confirm.mixed.delete.first', [quantity(deleted)]),
      unavailable,
      renderHtml('journal.window.home.originals.confirm.mixed.delete.third', [quantity(deleted)])
    ];
    const erase = trashDays === null
      ? renderHtml('journal.window.home.originals.confirm.mixed.trash.first', [quantity(moved)])
      : renderHtml('journal.window.home.originals.confirm.mixed.trash.until.erase.first',
        [quantity(moved), ...retentionDaysArgs()]);
    const policy = [
      erase,
      renderHtml('journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth', [quantity(moved)])
    ];
    return confirmSection(heading, [
      renderHtml('journal.window.home.originals.confirm.mixed.summary', [
        ['deleted_count', String(deleted)], ['trashed_count', String(moved)]
      ]),
      offload.join(' '), policy.join(' ')
    ], go, false);
  }

  // A move to the trash is reversible, so its dialog isn't the warning box and
  // its button isn't danger.
  function confirmSection(heading, paragraphs, go, toTrash) {
    return '<section class="removals-card-confirm' + (toTrash ? ' removals-card-confirm--trash' : '') + '" role="dialog">'
      + '<h2>' + heading + '</h2>'
      + paragraphs.map(function (text) { return '<p>' + text + '</p>'; }).join('')
      + '<button type="button" data-removal-action="confirm"' + (toTrash ? ' class="removals-go-trash"' : '') + '>' + go + '</button>'
      + '<button type="button" data-removal-action="cancel">' + renderHtml('journal.window.home.originals.copy.confirm.cancel') + '</button>'
      + '</section>';
  }

  function pagesHtml() {
    return `<nav class="removals-card-pages" aria-label="${window.JournalI18n.renderHtml('journal.window.home.accessible.name.originals.pages')}"><button type="button" data-removal-action="previous"`
      + (previousOffsets.length === 0 ? ' disabled' : '') + `>${window.JournalI18n.renderHtml('journal.window.home.visible.text.previous')}</button><span>`
      + renderHtml('journal.window.home.originals.page.item.range', [['first_item', String(pageOffset + 1)], ['last_item', String(pageOffset + rows.length)], ['total_items', String(totalRows)]])
      + '</span><button type="button" data-removal-action="next"'
      + (nextOffset === null ? ' disabled' : '') + `>${window.JournalI18n.renderHtml('journal.window.home.visible.text.next')}</button></nav>`;
  }

  const FOCUSABLE = '[data-removal-action], [data-removal-select], a[href]';

  function controlKey(control) {
    return [control.dataset.removalAction, control.dataset.removalSelect, control.dataset.markId, control.getAttribute('href')]
      .map(function (part) { return part || '-'; }).join(' ');
  }

  function actionKey(action, markId) {
    return [action, '-', markId || '-', '-'].join(' ');
  }

  // The control the owner is on, null when they are outside the list.
  function focusedKey() {
    const at = document.activeElement;
    if (!at || !card.contains(at)) return null;
    if (at === card) return 'card';
    return at.matches(FOCUSABLE) ? controlKey(at) : '';
  }

  // Drawing the page again replaces its controls. The one the owner was on is
  // found again by what it does; when it is gone, focus goes to what came of it.
  function focusOn(key) {
    const same = Array.from(card.querySelectorAll(FOCUSABLE)).find(function (control) {
      return !control.disabled && controlKey(control) === key;
    });
    if (same) { same.focus({ preventScroll: true }); return; }
    const outcome = card.querySelector('.removals-card-outcome');
    const next = outcome || card;
    next.tabIndex = -1;
    // Already reading it: a new count in it must not pull the page back there.
    next.focus({ preventScroll: !outcome || key === '' });
  }

  function render(focusKey) {
    if (!card || retired || mountedRoot !== document.querySelector('[data-home-root]')) return;
    const pageHead = '<header class="removals-page-head">'
      + '<a class="removals-back-link" href="/app/home/"><span aria-hidden="true">←</span> ' + renderHtml('journal.window.home.originals.back.today') + '</a>'
      + '<h1 class="page-title removals-page-title">' + renderHtml('journal.window.home.originals.page.title') + '</h1>'
      + '</header>';
    const about = '<p>' + subheadHtml() + '</p>' + runHtml() + waitHtml();
    const one = groups.length ? '<h2>' + renderHtml('journal.window.home.originals.group.one.by.one') + '</h2>' : '';
    let body;
    if (listState === 'list.empty') {
      body = about + '<p>' + renderHtml('journal.window.home.originals.copy.card.empty') + '</p>' + outcomeHtml + operationHtml();
    } else if (listState === 'list.ready') {
      const totals = total();
      const totalItemsText = totalRows > 0
        ? renderHtml('journal.window.home.originals.card.items.total', [
            quantity(totalRows),
            ['total_count', Number(totalRows).toLocaleString(window.JournalI18n.formatLocale)],
          ])
        : '';
      const pageTotalText = totals.count > 0 || !totalItemsText
        ? renderHtml('journal.window.home.originals.card.page.total', [quantity(totals.count), originalCount(totals.count), ['size', formatBytes(totals.bytes)]])
        : '';
      const summaryLine = [totalItemsText, pageTotalText].filter(Boolean).join(' · ');
      body = about + groupsHtml() + one + '<p class="removals-card-total">' + summaryLine + '</p>'
        + listNoteHtml() + toolbarHtml() + cardRows()
        + pagesHtml() + finishHtml() + confirmationHtml() + outcomeHtml + operationHtml();
    } else if (listState === 'list.review_too_large') {
      body = about + groupsHtml() + one + rows.map(row => identity(identityText(row), row) + lineHtml(row)).join('')
        + '<p data-removals-list-unavailable>' + renderHtml('journal.window.home.originals.copy.card.too.large') + '</p>'
        + '<p><a href="/app/support/">' + renderHtml('journal.window.home.originals.copy.card.support') + '</a></p>'
        + pagesHtml() + outcomeHtml + operationHtml();
    } else if (listState === 'list.loading') {
      body = about + groupsHtml() + one + '<p role="status">' + renderHtml('journal.window.home.originals.copy.card.loading') + '</p>' + operationHtml();
    } else {
      body = about + '<p data-removals-list-unavailable>' + renderHtml('journal.window.home.originals.copy.card.unavailable') + '</p>' + outcomeHtml + operationHtml();
    }
    const html = pageHead + '<section class="removals-card">' + body + '</section>';
    const locked = busy();
    if (shown && shown.html === html && shown.reviewContext === reviewContext && shown.locked === locked) return;
    shown = { html, reviewContext, locked };
    renderGeneration += 1;
    const was = focusedKey();
    card.innerHTML = html;
    wire();
    const confirm = card.querySelector('.removals-card-confirm');
    if (confirm) { confirm.tabIndex = -1; confirm.focus(); } else if (was !== null) focusOn(focusKey ?? was);
  }

  function refusalItems(response) {
    const items = Array.isArray(response.refusals) ? response.refusals : [];
    return items.reduce(function (rendered, item) {
      if (item.state === 'refusal.item_named') {
        rendered.push('<li>' + renderHtml('journal.window.home.originals.receipt.refused.named', [['original_name', String(item.name ?? '')], ['reason', String(item.reason ?? '')]]) + '</li>');
      } else if (item.state === 'refusal.item_unnamed') {
        rendered.push('<li>' + renderHtml('journal.window.home.originals.receipt.refused.reason', [['reason', String(item.reason ?? '')]]) + '</li>');
      }
      return rendered;
    }, []);
  }

  function refusalList(items) {
    return items.length === 0 ? '' : '<ul>' + items.join('') + '</ul>';
  }

  function setOutcome(html) {
    outcomeHtml = html ? '<section class="removals-card-outcome">' + html + '</section>' : '';
  }

  function approveOutcome(response, rows, items) {
    const removed = Number(response.removed_count) || 0;
    const notRemoved = Number(response.not_removed_count) || 0;
    const clauses = [
      removed > 0
        ? renderHtml('journal.window.home.originals.receipt.deleted', [quantity(removed), originalCount(removed)])
        : renderHtml('journal.window.home.originals.receipt.none.deleted', [quantity(selectionOriginals(rows))]),
      notRemoved > 0
        ? renderHtml('journal.window.home.originals.receipt.not.removed', [quantity(notRemoved), ['remaining_count', String(notRemoved)]])
        : '',
      response.halted ? renderHtml('journal.window.home.originals.copy.done.clause.halted') : ''
    ].filter(Boolean);
    setOutcome('<p>' + clauses.join(' ') + '</p>' + refusalList(items));
  }

  // Some kept, some couldn't be taken off the list: say both, not a total failure.
  function declinedPartialOutcome(response) {
    const kept = Number(response.declined_count) || 0;
    const notKept = (Number(response.refused_count) || 0) + (Number(response.unavailable_count) || 0);
    const clauses = [
      renderHtml('journal.window.home.originals.receipt.kept', [quantity(kept), originalCount(kept)]),
      notKept > 0 ? renderHtml('journal.window.home.originals.receipt.not.kept', [quantity(notKept), ['remaining_count', String(notKept)]]) : '',
      renderHtml('journal.window.home.originals.copy.done.clause.nothing.deleted')
    ].filter(Boolean);
    setOutcome('<p>' + clauses.join(' ') + '</p>');
  }

  // Another window can have deleted or kept it first. Then it's off the list
  // already, and what became of it isn't known here.
  function declineRefused(response, rows) {
    if (response.mutation?.error?.reason !== 'missing') return renderHtml('journal.window.home.originals.copy.done.declined.failed');
    return renderHtml(rows.length === 1
      ? 'journal.window.home.originals.copy.done.declined.gone'
      : 'journal.window.home.originals.copy.done.declined.gone.some');
  }

  function showOutcome(response, context) {
    const found = adoptRunning();
    const items = refusalItems(response);
    const rows = context.rows;
    const decline = context.action === 'decline';
    const originals = selectionOriginals(rows);
    const nothingRan = decline
      ? renderHtml('journal.window.home.originals.copy.done.declined.failed')
      : renderHtml('journal.window.home.originals.receipt.none.deleted', [quantity(originals)]);
    const anyOffload = rows.some(function (row) { return origin(row) === 'offload'; });
    switch (response.state) {
      case 'outcome.unknown':
        setOutcome('<p>' + renderHtml(decline ? 'journal.window.home.originals.copy.done.declined.unknown' : 'journal.window.home.originals.copy.done.unknown') + '</p>');
        break;
      case 'approve.refused_before_start':
        setOutcome('<p>' + renderHtml('journal.window.home.originals.receipt.none.deleted', [quantity(originals)]) + '</p>');
        break;
      case 'approve.refused_after_start':
        setOutcome('<p>' + renderHtml('journal.window.home.originals.receipt.none.deleted', [quantity(originals)]) + '</p>' + refusalList(items));
        break;
      case 'approve.deleted':
      case 'approve.partial':
      case 'approve.halted':
        approveOutcome(response, rows, items);
        break;
      case 'declined.done':
        setOutcome('<p>' + renderHtml(anyOffload ? 'journal.window.home.originals.copy.done.kept.offload' : 'journal.window.home.originals.copy.done.kept.policy') + '</p>');
        break;
      case 'tool.unavailable':
      case 'approve.policy_keeps':
        setOutcome('<p>' + nothingRan + '</p>');
        break;
      case 'request.too_large':
        setOutcome('<p>' + renderHtml('journal.window.home.originals.bulk.limit', [['selection_limit', String(MAX_SELECTED_MARKS)]]) + '</p>');
        break;
      case 'declined.partial':
        declinedPartialOutcome(response);
        break;
      case 'declined.refused':
        setOutcome('<p>' + declineRefused(response, rows) + '</p>');
        break;
      case 'declined.unknown':
        setOutcome('<p>' + renderHtml('journal.window.home.originals.copy.done.declined.unknown') + '</p>');
        break;
      case 'request.invalid':
        setOutcome('');
        break;
      default:
        setOutcome('');
    }
    // One row kept is one of many to go through: on to the row now in its place.
    const next = response.state === 'declined.done' && context.rows.length === 1
      ? markedRows()[Math.min(context.at, markedRows().length - 1)] : undefined;
    render(next && actionKey('decline', next.id));
    if (found) poll(found);
    return response.state;
  }

  function showRecoverOutcome(response, trustworthy) {
    if (response.state === 'outcome.unknown') {
      setOutcome('<p>' + renderHtml('journal.window.home.originals.copy.done.recover.unknown') + '</p>');
    } else if (response.state === 'tool.unavailable') {
      setOutcome('<p>' + renderHtml('journal.window.home.originals.copy.done.recover.failed') + '</p>');
    } else if (!trustworthy) {
      setOutcome('<p>' + renderHtml('journal.window.home.originals.copy.done.recover.unknown') + '</p>');
    } else {
      const leftover = response.state === 'recover.failed' || rows.some(function (row) {
        return row.state === 'failed';
      });
      const finished = Number(response.finished_count) || 0;
      if (leftover) {
        setOutcome('<p>' + renderHtml(finished > 0 ? 'journal.window.home.originals.copy.done.recovered.leftover' : 'journal.window.home.originals.copy.done.recover.failed') + '</p>');
      } else if (response.state === 'recover.done') {
        setOutcome('<p>' + renderHtml('journal.window.home.originals.copy.done.recovered') + '</p>');
      } else if (response.state === 'recover.none') {
        setOutcome('<p>' + renderHtml('journal.window.home.originals.copy.done.recovered.none') + '</p>');
      } else {
        setOutcome('');
      }
    }
    render();
  }

  function listUrl(offset, group) {
    return LIST_URL + '?offset=' + offset
      + (group ? '&month=' + encodeURIComponent(group.month) + '&device=' + encodeURIComponent(group.device) : '');
  }

  async function refresh() {
    const generation = ++refreshGeneration;
    const epoch = mountEpoch;
    const root = mountedRoot;
    let response;
    try {
      response = await request(listUrl(pageOffset, filter));
    } catch (_) {
      response = { state: 'list.register_unavailable' };
    }
    if (retired || epoch !== mountEpoch || root !== document.querySelector('[data-home-root]')
        || generation !== refreshGeneration) return false;
    return takeList(response);
  }

  function takeList(response) {
    const validPage = Number.isSafeInteger(response?.offset) && response.offset >= 0
      && Number.isSafeInteger(response.total_rows) && response.total_rows >= 0
      && (response.next_offset === null || (Number.isSafeInteger(response.next_offset) && response.next_offset > response.offset));
    const oversized = validPage && response?.state === 'list.review_too_large'
      && Array.isArray(response.removals) && response.removals.length === 1 && response.review_context === null;
    const trustworthy = validPage && (response?.state === 'list.ready' || response?.state === 'list.empty')
      && Array.isArray(response.removals)
      && typeof response.review_context === 'string' && response.review_context.length > 0;
    if (trustworthy && filter && response.total_rows === 0) {
      // The group is done with: back to all of them.
      filter = null;
      pageOffset = 0;
      previousOffsets = [];
      return refresh();
    }
    const nextContext = trustworthy ? response.review_context : null;
    if (nextContext !== reviewContext || !trustworthy) {
      selected = new Set();
      confirmation = null;
    }
    reviewContext = nextContext;
    trashDays = trustworthy && Number.isInteger(response.trash_days)
      && response.trash_days >= 1 && response.trash_days <= 30 ? response.trash_days : null;
    listState = trustworthy || oversized ? response.state : 'list.register_unavailable';
    allFromRetention = (trustworthy || oversized) && response.all_from_retention === true;
    rows = trustworthy || oversized ? response.removals : [];
    groups = (trustworthy || oversized) && Array.isArray(response.groups) ? response.groups.filter(validGroup) : [];
    if (confirmation?.kind === 'group' && !groups.some(group => groupKey(group) === groupKey(confirmation.group))) confirmation = null;
    // What is left of a group's answer is what this list says, each time one
    // is read: a deletion still at work when the answer ended goes on changing it.
    if (run?.group) {
      run.left = trustworthy
        ? groups.find(group => groupKey(group) === groupKey(run.group)) || { originals: 0, failed: 0 }
        : null;
    }
    runningNow = canonicalGeneration(response?.running) ? response.running : null;
    const found = adoptRunning();
    if (trustworthy || oversized) {
      if (pageOffset !== response.offset) previousOffsets = [];
      pageOffset = response.offset;
      nextOffset = response.next_offset;
      totalRows = response.total_rows;
    }
    // A tick is put back only on a row that is still waiting and holds just what it
    // did. Deleting asks again, as for any other.
    if (leftTicked && trustworthy) {
      if (!busy()) selected = new Set(markedRows().filter(function (row) { return leftTicked.includes(heldBy(row)); }).map(function (row) { return row.id; }));
      leftTicked = null;
    }
    const markedIds = new Set(markedRows().map(function (row) { return row.id; }));
    selected = new Set(Array.from(selected).filter(function (id) { return markedIds.has(id); }));
    render();
    if (found) poll(found);
    reportHomeReady(trustworthy || oversized ? (rows.length ? 'content' : 'empty') : 'error');
    return trustworthy;
  }

  function validGroup(group) {
    return /^[0-9]{6}$/.test(group?.month) && typeof group.device === 'string'
      && [group.originals, group.bytes, group.failed].every(function (count) { return Number.isSafeInteger(count) && count >= 0; });
  }

  function track(kind, selectionRows, context, more) {
    return Object.assign({
      kind: kind, rows: selectionRows.slice(), at: 0, reviewContext: context, mountEpoch: mountEpoch,
      generation: null, phase: 'submitting', settled: false, locked: true,
      pollInFlight: false, stopInFlight: false, cancellationRequested: false,
      observationUnavailable: false, report: null, timer: null, run: null
    }, more);
  }

  // A deletion this page didn't start, or no longer knew of, is watched like
  // its own until it settles.
  function adoptRunning() {
    if (runningNow === null || busy()) return null;
    activeAction = track('approve', [], null, { generation: runningNow, phase: 'running' });
    confirmation = null;
    selected = new Set();
    return activeAction;
  }

  function currentAction(action) {
    return !!action && !retired && activeAction === action && action.mountEpoch === mountEpoch
      && mountedRoot === document.querySelector('[data-home-root]');
  }

  function canonicalGeneration(value) {
    // This is transport, including values beyond JavaScript's exact integers.
    return typeof value === 'string' && /^(0|[1-9][0-9]*)$/.test(value)
      && value.length <= 20
      && (value.length < 20 || value <= '18446744073709551615');
  }

  // What an approval that ended with every outcome known came to. Its first
  // sentence says that, not only that it ended: all gone, some still there,
  // all still there, or nothing begun. The journal names the originals that
  // were gone before it began. `named` when that sentence already counts what
  // is listed below it, or when nothing listed is still there.
  function cameOf(targets, alreadyGone) {
    const gone = new Set(Array.isArray(alreadyGone) ? alreadyGone : []);
    const went = targets.some(target => [target.removed, target.trashed, target.unplaced].some(names => names?.length > 0));
    const listed = targets.flatMap(target => target.not_removed);
    const left = listed.filter(item => !gone.has(item.entry)).length;
    if (left === 0) return { key: went || listed.length ? 'completed' : 'refused', named: true };
    return went ? { key: 'held' } : { key: 'none', left: listed.length, named: true };
  }

  function operationHtml() {
    const action = activeAction;
    if (!action || action.kind !== 'approve' || action.run) return '';
    let key = action.phase;
    if (!action.settled && action.cancellationRequested) key = 'stopping';
    else if (!action.settled && action.stopInFlight) key = 'stop.pending';
    const targets = action.report?.outcome?.targets;
    const listed = Array.isArray(targets) && targets.every(target => Array.isArray(target.removed) && Array.isArray(target.not_removed));
    const came = key === 'completed' && listed ? cameOf(targets, action.report.already_gone) : { key: key };
    let html = '<p>' + (came.key === 'none'
      ? renderHtml('journal.window.home.originals.receipt.none.deleted', [quantity(came.left)])
      : renderHtml('journal.window.home.originals.copy.operation.' + came.key)) + '</p>';
    if (action.observationUnavailable) html += '<p>' + renderHtml('journal.window.home.originals.copy.operation.unavailable') + '</p>';
    let toTrashOnly = false;
    if (listed) {
      // Deleted outright (copied off by your backup), then moved to the trash
      // (marked by your retention settings), then what wasn't deleted.
      const removed = targets.flatMap(target => target.removed);
      const trashed = targets.flatMap(target => Array.isArray(target.trashed) ? target.trashed : []);
      if (removed.length) {
        html += '<p>' + renderHtml('journal.window.home.originals.receipt.deleted', [quantity(removed.length), originalCount(removed.length)]) + '</p>';
        html += '<ul>' + removed.map(name => '<li>' + escapeHtml(name) + '</li>').join('') + '</ul>';
      }
      if (trashed.length) {
        html += '<p>' + renderHtml('journal.window.home.originals.receipt.moved.to.trash', [quantity(trashed.length), originalCount(trashed.length)]) + '</p>';
        html += '<ul>' + trashed.map(name => '<li>' + escapeHtml(name) + '</li>').join('') + '</ul>';
        const erase = eraseDate(action.report?.trash?.erase_at);
        html += '<p data-removal-space>' + (erase
          ? renderHtml('journal.window.home.originals.receipt.space.after.erase', [quantity(trashed.length), ['erase_day', erase]])
          : renderHtml('journal.window.home.originals.receipt.space.without.erase.day', [quantity(trashed.length)])) + '</p>';
      }
      const unplaced = targets.flatMap(target => Array.isArray(target.unplaced) ? target.unplaced : []);
      if (unplaced.length) {
        html += '<p>' + unplacedHtml(unplaced.length) + '</p>';
        html += '<ul>' + unplaced.map(name => '<li>' + escapeHtml(name) + '</li>').join('') + '</ul>';
      }
      const refusals = targets.flatMap(target => target.not_removed);
      if (refusals.length) {
        if (!came.named) html += '<p>' + renderHtml('journal.window.home.originals.receipt.not.removed', [quantity(refusals.length), ['remaining_count', String(refusals.length)]]) + '</p>';
        html += '<ul>' + refusals.map(item => '<li>' + renderHtml('journal.window.home.originals.receipt.refused.named', [['original_name', String(item.entry ?? '')], ['reason', String(item.reason ?? '')]]) + '</li>').join('') + '</ul>';
      }
      if (trashed.length) {
        html += '<p><a href="' + TRASH_URL + '" data-removal-open-trash>' + renderHtml('journal.window.home.originals.copy.done.open.trash') + '</a></p>';
      }
      toTrashOnly = trashed.length > 0 && removed.length + unplaced.length + refusals.length === 0
        && !action.observationUnavailable && (key === 'running' || key === 'completed');
    } else if (action.settled) {
      html += '<p>' + renderHtml('journal.window.home.originals.copy.operation.record.unavailable') + '</p>';
    }
    if (action.generation && !action.settled) {
      html += '<button type="button" data-removal-action="stop"'
        + (action.stopInFlight || action.cancellationRequested ? ' disabled' : '') + '>' + renderHtml('journal.window.home.originals.copy.operation.stop') + '</button>';
    }
    // A result that only moved originals to the trash takes the neutral box.
    return '<section class="removals-card-outcome' + (toTrashOnly ? ' removals-card-outcome--trash' : '')
      + '" data-removal-operation>' + html + '</section>';
  }

  // While the page is out of view, a group's answer asks for nothing at all.
  function outOfView(action) {
    return !!action.run && document.visibilityState === 'hidden';
  }

  function schedulePoll(action) {
    if (!currentAction(action) || action.settled || action.timer !== null || outOfView(action)) return;
    // With the link lost or the page away, the return asks.
    if (window.solContinuity.resting()) return;
    action.timer = window.setTimeout(function () {
      action.timer = null;
      poll(action);
    }, POLL_INTERVAL_MS);
  }

  async function poll(action) {
    // With no generation yet there is nothing to ask about, and the answer
    // about nothing would read as this one's.
    if (!currentAction(action) || !canonicalGeneration(action.generation)
        || action.settled || action.pollInFlight || outOfView(action)) return;
    action.pollInFlight = true;
    try {
      const response = await request(APPROVE_URL + '/' + action.generation, { cache: 'no-store' });
      if (!currentAction(action)) return;
      if (response?.generation !== action.generation
          || !['running', 'refused', 'held', 'unknown', 'completed'].includes(response.state)
          || typeof response.worker_settled !== 'boolean'
          || typeof response.cancellation_requested !== 'boolean') {
        action.observationUnavailable = true;
      } else {
        action.observationUnavailable = false;
        action.cancellationRequested ||= response.cancellation_requested;
        // A missing later report cannot erase earlier recorded effects.
        if (Array.isArray(response.report?.outcome?.targets)
            && response.report.outcome.targets.every(target => Array.isArray(target.removed)
              && target.removed.every(name => typeof name === 'string')
              && [target.trashed, target.unplaced].every(names => names === undefined
                || (Array.isArray(names) && names.every(name => typeof name === 'string')))
              && Array.isArray(target.not_removed)
              && target.not_removed.every(item => typeof item?.entry === 'string' && typeof item.reason === 'string'))) {
          action.report = response.report;
        }
        action.phase = response.state === 'completed' && !response.worker_settled ? 'running' : response.state;
        action.settled = response.worker_settled && response.state !== 'running';
        action.locked = !action.settled || !(response.let_go === true || ['completed', 'refused'].includes(response.state));
        if (action.settled && action.onSettled) {
          action.onSettled(response);
        } else if (action.settled) {
          render();
          await refresh();
          if (!currentAction(action)) return;
        }
      }
    } catch (error) {
      if (!currentAction(action)) return;
      if (error?.payload?.state === 'approve.stale') {
        // The journal restarted, or has moved on to another deletion, so there
        // will never be an answer about this one. What it did is unknown; the
        // list read again is what is still there.
        action.observationUnavailable = false;
        action.phase = 'unknown';
        action.settled = true;
        if (action.onSettled) { action.onSettled(null); return; }
        action.locked = false;
        await refresh();
        return;
      }
      action.observationUnavailable = true;
    } finally {
      if (currentAction(action)) {
        action.pollInFlight = false;
        render();
        schedulePoll(action);
      }
    }
  }

  async function stop(action) {
    if (!currentAction(action) || !action.generation || action.settled
        || action.stopInFlight || action.cancellationRequested) return;
    action.stopInFlight = true;
    render();
    try {
      const response = await request(APPROVE_URL + '/' + action.generation + '/cancel', {
        method: 'POST', cache: 'no-store',
        headers: { 'Content-Type': 'application/json' }, body: '{}'
      });
      if (!currentAction(action) || action.settled) return;
      // Stop replies only acknowledge the original sticky negative flag.
      // They never replace a newer poll's settlement or effect report.
      if (response?.generation === action.generation && response.cancellation_requested === true) {
        action.cancellationRequested = true;
      }
    } catch (_) {
      // A failed request does not acknowledge cancellation or erase effects.
    } finally {
      if (currentAction(action)) {
        action.stopInFlight = false;
        render();
      }
    }
  }

  async function submit(action, selectionRows, context) {
    if (busy() || typeof context !== 'string' || !context || context !== reviewContext) return;
    const endpoint = action === 'approve' ? APPROVE_URL : DECLINE_URL;
    const tracking = track(action, selectionRows, context, {
      at: markedRows().findIndex(function (row) { return row.id === selectionRows[0].id; })
    });
    const chosen = selected;
    run = null;
    activeAction = tracking;
    confirmation = null;
    selected = new Set();
    setOutcome('');
    render();
    try {
      const response = await request(endpoint, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ review_context: context, mark_ids: tracking.rows.map(function (row) { return row.id; }) })
      });
      if (!currentAction(tracking)) return;
      if (action === 'approve' && response?.state === 'approve.started') {
        if (!canonicalGeneration(response.generation)) {
          tracking.phase = 'unknown'; render(); return;
        }
        tracking.generation = response.generation;
        tracking.phase = 'running';
        render();
        await poll(tracking);
        return;
      }
      await refresh();
      if (!currentAction(tracking)) return;
      if (action === 'approve' && ![
        'approve.refused_before_start', 'approve.refused_after_start', 'approve.deleted',
        'approve.partial', 'approve.halted', 'tool.unavailable', 'approve.policy_keeps',
        'request.too_large', 'request.invalid'
      ].includes(response?.state)) {
        tracking.phase = 'unknown'; render(); return;
      }
      activeAction = null;
      showOutcome(response, { action: action, rows: tracking.rows, at: tracking.at });
    } catch (error) {
      if (!currentAction(tracking)) return;
      // The journal says it is busy before it takes anything off the list.
      const outcome = window.writeOutcome(error, { refused: action === 'decline' ? [409] : [] });
      if (outcome === 'not_sent') {
        activeAction = null;
        selected = chosen;
        notSent();
      } else if (outcome !== 'unknown') {
        activeAction = null;
        showOutcome({ state: action === 'approve' ? 'approve.refused_before_start' : 'declined.refused' }, { action: action, rows: tracking.rows });
      } else if (action === 'approve') {
        tracking.phase = 'unknown';
        render();
      } else {
        await refresh();
        if (!currentAction(tracking)) return;
        activeAction = null;
        showOutcome({ state: 'declined.unknown' }, { action: action, rows: tracking.rows });
      }
    }
  }

  // Nothing left the page, so the list and what was chosen in it stand.
  function notSent() {
    setOutcome('<p>' + escapeHtml(window.SolWrites.unsettledText('not_sent')) + '</p>');
    render();
  }

  async function submitRecover() {
    if (busy()) return;
    const chosen = selected;
    run = null;
    confirmation = null;
    selected = new Set();
    render();
    let response;
    try {
      response = await request(RECOVER_URL, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: '{}'
      });
    } catch (error) {
      if (window.writeOutcome(error) === 'not_sent') {
        choose(chosen);
        notSent();
        return;
      }
      response = { state: 'outcome.unknown' };
    }
    const trustworthy = await refresh();
    showRecoverOutcome(response, trustworthy);
  }

  function validSet(set) {
    const count = function (value) { return Number.isSafeInteger(value) && value >= 0; };
    return set?.state === 'group.ready' && Array.isArray(set.batches) && Array.isArray(set.left_out) && count(set.failed)
      && [set.to_trash, set.permanent].every(function (part) { return count(part?.count) && count(part.bytes); })
      && (set.trash_days === null || (Number.isInteger(set.trash_days) && set.trash_days >= 1))
      && set.batches.every(function (batch) {
        return Array.isArray(batch) && batch.length > 0 && batch.every(function (mark) {
          return typeof mark?.id === 'string' && typeof mark.revision === 'string';
        });
      });
  }

  // The dialog's numbers and everything sent after it come from this one
  // answer. Nothing marked later can join it.
  async function askGroup(act, group) {
    if (busy()) return;
    const opener = focusedKey();
    const epoch = mountEpoch;
    const generation = refreshGeneration;
    const number = ++asking;
    confirmation = null;
    run = null;
    unreadGroup = null;
    setOutcome('');
    render();
    let set;
    try {
      set = await request(GROUP_URL + '?month=' + encodeURIComponent(group.month) + '&device=' + encodeURIComponent(group.device));
    } catch (_) {
      set = null;
    }
    if (retired || epoch !== mountEpoch || generation !== refreshGeneration
        || number !== asking || busy()) return;
    if (!validSet(set)) {
      unreadGroup = groupKey(group);
      render();
      return;
    }
    if (set.batches.length === 0) {
      // Nothing here can be answered for together, so look at them one by one.
      turnTo({ group: { month: group.month, device: group.device } }, '[data-removal-action="show-all"]');
      return;
    }
    confirmation = { kind: 'group', act: act, group: group, set: set, opener: opener };
    render();
  }

  function currentRun(going) {
    return !retired && run === going && going.epoch === mountEpoch
      && mountedRoot === document.querySelector('[data-home-root]');
  }

  // What keeps the rest of a run from going out, if anything does. A lock counts
  // as out of view, also one that came and went while a request was out.
  function stopped(going) {
    if (!going.still() || window.solDashboardLock?.covered === true) going.stopping ||= 'hidden';
    return going.stopping;
  }

  // Rejects when the reply takes longer than `ms`. The request itself is left
  // alone: a write may still be done, and is never sent a second time. A reply
  // that comes after that goes to `late`.
  function post(url, body, ms, late) {
    return new Promise(function (resolve, reject) {
      let over = false;
      const timer = window.setTimeout(function () { over = true; reject(new Error('no answer')); }, ms);
      request(url, {
        method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body)
      }).then(function (response) {
        if (over) late?.(response); else resolve(response);
      }, reject).finally(function () { window.clearTimeout(timer); });
    });
  }

  // Resolves once the page can be seen.
  async function inView() {
    if (document.visibilityState === 'hidden') await new Promise(function (seen) { whenSeen.push(seen); });
  }

  // The reply came after the page had stopped waiting for it. A deletion the
  // owner had already stopped is told so, and the list says what was done.
  async function repliedLate(going, response) {
    if (going.stopping === 'owner' && response?.state === 'approve.started' && canonicalGeneration(response.generation)) {
      try {
        await request(APPROVE_URL + '/' + response.generation + '/cancel', {
          method: 'POST', cache: 'no-store',
          headers: { 'Content-Type': 'application/json' }, body: '{}'
        });
      } catch (_) {
        // The list read next shows whether it is still at work.
      }
    }
    await inView();
    // Anything at work reads the list again itself when it ends.
    if (retired || going.epoch !== mountEpoch || busy()) return;
    await refresh();
  }

  async function startRun() {
    const { act, group, set } = confirmation;
    const going = {
      act: act, group: group, set: set, name: groupName(group), epoch: mountEpoch, still: window.solContinuity.visit(),
      going: true, stopping: null, sent: false, removed: 0, trashed: 0, unplaced: 0, kept: 0, eraseAt: null, halt: null, left: null
    };
    run = going;
    activeAction = null;
    confirmation = null;
    selected = new Set();
    setOutcome('');
    render();
    const halt = await workThrough(going);
    if (!currentRun(going)) return;
    await inView();
    if (!currentRun(going)) return;
    going.halt = halt;
    activeAction = null;
    if (halt) {
      // What it stopped at is among the first still listed for the group.
      filter = { month: group.month, device: group.device };
      pageOffset = 0;
      previousOffsets = [];
    }
    await refresh();
    if (!currentRun(going)) return;
    going.going = false;
    const found = adoptRunning();
    render();
    if (found) poll(found);
  }

  // One batch at a time, each asked for again and sent once. It goes on only
  // from a batch that is wholly accounted for; anything else ends it, and
  // nothing is ever sent a second time. Answers null when all of it is done.
  async function workThrough(going) {
    for (const batch of going.set.batches) {
      if (stopped(going)) return { why: going.stopping };
      let review;
      try {
        review = await post(REVIEW_URL, { marks: batch.map(function (mark) { return { id: mark.id, revision: mark.revision }; }) }, READ_WAIT_MS);
      } catch (_) {
        review = null;
      }
      if (!currentRun(going)) return { why: 'left' };
      if (stopped(going)) return { why: going.stopping };
      if (review?.state === 'review.changed') {
        return { why: 'changed', at: batch.find(function (mark) { return review.changed?.includes(mark.id); }) };
      }
      if (review?.state !== 'review.ready' || typeof review.review_context !== 'string'
          || !Array.isArray(review.to_trash) || !Array.isArray(review.permanent)) return { why: 'unread' };
      if (review.trash_days !== going.set.trash_days) return { why: 'days' };
      going.sent = true;
      const halt = going.act === 'approve' ? await deleteBatch(going, batch, review) : await keepBatch(going, batch, review);
      if (halt) return halt;
    }
    return null;
  }

  async function keepBatch(going, batch, review) {
    let response;
    try {
      response = await post(DECLINE_URL, { review_context: review.review_context, mark_ids: batch.map(function (mark) { return mark.id; }) },
        WRITE_WAIT_MS, function (late) { repliedLate(going, late); });
    } catch (error) {
      // The journal says it is busy before it touches anything.
      return { why: window.writeOutcome(error, { refused: [409] }) === 'unknown' ? 'unknown' : 'refused' };
    }
    if (!currentRun(going)) return { why: 'left' };
    if (response?.state === 'declined.refused') return { why: 'notkept' };
    if (response?.state !== 'declined.done' || response.requested_count !== batch.length || response.declined_count !== batch.length) {
      return { why: 'unknown' };
    }
    going.kept += review.to_trash.length + review.permanent.length;
    render();
    return null;
  }

  async function deleteBatch(going, batch, review) {
    const action = track('approve', [], review.review_context, { run: going });
    // Before anything can settle it: the page can be hidden and shown again
    // while the approval is still being asked for.
    const settled = new Promise(function (resolve) { action.onSettled = resolve; });
    activeAction = action;
    let started;
    try {
      started = await post(APPROVE_URL, { review_context: review.review_context, mark_ids: batch.map(function (mark) { return mark.id; }) },
        WRITE_WAIT_MS, function (late) { repliedLate(going, late); });
    } catch (error) {
      return { why: window.writeOutcome(error) === 'unknown' ? 'unknown' : 'refused' };
    }
    if (!currentAction(action)) return { why: 'left' };
    if (started?.state === 'approve.refused_before_start') return { why: 'refused' };
    if (started?.state !== 'approve.started' || !canonicalGeneration(started.generation)) return { why: 'unknown' };
    action.generation = started.generation;
    action.phase = 'running';
    if (going.stopping === 'owner') stop(action);
    poll(action);
    const status = await settled;
    if (!currentAction(action)) return { why: 'left' };
    if (status === null) return { why: 'unknown' };
    const report = ownReport(action.report, batch, review, going.group.device);
    going.removed += report.removed.length;
    going.trashed += report.trashed.length;
    going.unplaced += report.unplaced.length;
    const eraseAt = report.trashed.length ? action.report.trash?.erase_at : null;
    if (eraseAt && (!going.eraseAt || eraseAt < going.eraseAt)) going.eraseAt = eraseAt;
    render();
    // Another deletion's report: it says nothing about this batch.
    if (report.foreign) return { why: 'unknown' };
    if (accountedFor(status, batch, review, going.group.device)) return null;
    const done = [...report.removed, ...report.trashed, ...report.unplaced];
    const problem = done.length > 0 || !!action.report?.outcome?.halted || report.targets.some(inTrouble);
    if (status.state === 'refused' && !problem) return { why: going.stopping === 'owner' ? 'owner' : 'refused' };
    return {
      why: ['completed', 'refused'].includes(status.state) ? 'partial' : 'unknown',
      at: stoppedAt(report.targets, batch, done, going.group.device),
      said: whatItSaid(action.report?.outcome)
    };
  }

  // What a report says about this batch's own recordings and files. Approvals
  // are numbered from 1 again when the journal restarts, so one with the right
  // number can still be about another page's deletion.
  function ownReport(report, batch, review, device) {
    const rows = report?.outcome?.targets || [];
    const sent = new Set(batch.map(function (mark) { return targetKey({ day: mark.day, stream: device, dir: mark.dir }); }));
    const files = new Set([...review.to_trash, ...review.permanent]);
    const targets = rows.filter(function (row) { return sent.has(targetKey(row.target)); });
    const own = function (place) {
      return targets.flatMap(function (row) { return row[place] || []; }).filter(function (path) { return files.has(path); });
    };
    const foreign = targets.length !== rows.length || rows.some(function (row) {
      return ['removed', 'trashed', 'unplaced'].some(function (place) {
        return (row[place] || []).some(function (path) { return !files.has(path); });
      });
    });
    return { foreign: foreign, targets: targets, removed: own('removed'), trashed: own('trashed'), unplaced: own('unplaced') };
  }

  function inTrouble(row) {
    return !!row.post_commit_failure || row.not_removed.length > 0;
  }

  function sameNames(found, expected) {
    return found.length === expected.length && new Set(found).size === found.length
      && expected.every(function (name) { return found.includes(name); });
  }

  function targetKey(target) {
    return JSON.stringify([target?.day, target?.stream, target?.dir]);
  }

  // Whether every file of the batch went exactly where the dialog said, and
  // nothing else happened. ⛔ Anything short of this ends the run.
  function accountedFor(status, batch, review, device) {
    const outcome = status.report?.outcome;
    const targets = outcome?.targets;
    if (status.state !== 'completed' || status.worker_settled !== true || status.actor_phase !== 'done'
        || !Array.isArray(targets) || outcome.halted !== null || status.report.post_commit_failure) return false;
    const sent = batch.map(function (mark) { return targetKey({ day: mark.day, stream: device, dir: mark.dir }); }).sort();
    const reported = targets.map(function (row) { return targetKey(row.target); }).sort();
    return sent.length === reported.length && sent.every(function (key, index) { return key === reported[index]; })
      && targets.every(function (row) {
        return !row.post_commit_failure && Array.isArray(row.not_removed) && row.not_removed.length === 0;
      })
      && sameNames(targets.flatMap(function (row) { return row.trashed || []; }), review.to_trash)
      && sameNames(targets.flatMap(function (row) { return row.removed; }), review.permanent);
  }

  // The reasons the journal gave for what it didn't delete.
  function whatItSaid(outcome) {
    const items = (outcome?.targets || []).flatMap(function (row) { return row.not_removed; })
      .map(function (item) { return { state: 'refusal.item_named', name: item.entry, reason: item.reason }; });
    if (outcome?.halted?.reason) items.push({ state: 'refusal.item_unnamed', reason: outcome.halted.reason });
    return refusalItems({ refusals: items });
  }

  // The recording to look at by itself: the first that kept something or
  // reported a problem. None when the journal said nothing about any of them.
  function stoppedAt(targets, batch, done, device) {
    if (targets.length === 0) return undefined;
    const trouble = targets.find(inTrouble);
    if (trouble) {
      return batch.find(function (mark) {
        return targetKey({ day: mark.day, stream: device, dir: mark.dir }) === targetKey(trouble.target);
      });
    }
    return batch.find(function (mark) {
      return !done.some(function (path) { return path.includes('/' + mark.dir + '/') && path.includes('/' + mark.day + '/'); });
    });
  }

  function viewChanged() {
    if (document.visibilityState === 'hidden') {
      if (run?.going) run.stopping ||= 'hidden';
      return;
    }
    const seen = whenSeen;
    whenSeen = [];
    seen.forEach(function (resolve) { resolve(); });
    if (activeAction?.run) poll(activeAction);
    if (run) render();
  }

  // Another stretch of the list: a page of it, one group, or all of it again.
  // The one on the page stays, with what is selected in it, until the next has
  // been read. Something the owner began on it meanwhile keeps it. A deletion
  // already at work doesn't: it goes on wherever they look. When it ends while
  // the next is being read, that read is from before, and is made again.
  function turnTo(next, focusAt) {
    const pageCard = card;
    const pageEpoch = mountEpoch;
    const pageAction = activeAction;
    const pageRun = run;
    // Moving on is not a yes to what the page was asking.
    if (confirmation) {
      confirmation = null;
      render();
    }
    const label = window.JournalI18n.render('journal.window.home.originals.page.title');
    originalsCtx.move(null, { mode: 'replace', label }, async function (move) {
      let response;
      let asked;
      do {
        asked = refreshGeneration;
        response = await move.read(listUrl(next.offset || 0, next.group), { fresh: true });
      } while (asked !== refreshGeneration);
      if (!Number.isSafeInteger(response?.offset)) throw new Error('home: the originals list could not be read');
      // One that was found at work has no rows of the owner's choosing.
      const began = confirmation || counting || run !== pageRun || (activeAction !== pageAction && activeAction?.rows.length);
      if (card !== pageCard || mountEpoch !== pageEpoch || began || !move.commit()) return;
      refreshGeneration += 1;
      filter = next.group;
      pageOffset = next.offset || 0;
      previousOffsets = next.previous || [];
      selected = new Set();
      confirmation = null;
      await takeList(response);
      if (card === pageCard && mountEpoch === pageEpoch) card?.querySelector(focusAt)?.focus();
    });
  }

  // On the return: a deletion still at work is asked about again, and a list
  // that couldn't be read is read.
  function returned() {
    if (activeAction && !activeAction.settled) return poll(activeAction);
    return listState === 'list.register_unavailable' && !busy() ? refresh() : undefined;
  }

  // A question about the ticked rows ends when they change, so a yes is only
  // ever to the rows still ticked. One opened from a row's own button, a group
  // or what a deletion left unfinished isn't about the ticks, and stays.
  function choose(ids) {
    const next = new Set(ids);
    if (confirmation?.fromSelection && !sameNames(Array.from(next), Array.from(selected))) confirmation = null;
    selected = next;
  }

  function openDeleteConfirmation(rows, fromSelection) {
    if (busy() || !reviewContext) return;
    if (rows.length > 1) { askSelection(rows); return; }
    asking += 1;
    confirmation = { kind: 'delete', fromSelection: fromSelection, rows: rows, reviewContext: reviewContext, opener: focusedKey() };
    render();
  }

  function validCounts(counts) {
    return counts?.state === 'selection.ready'
      && [counts.to_trash, counts.permanent].every(function (count) { return Number.isSafeInteger(count) && count >= 0; })
      && counts.to_trash + counts.permanent > 0;
  }

  // Several rows are counted by the journal before the dialog opens, from the
  // very body an approval of them would send.
  async function askSelection(rows) {
    const opener = focusedKey();
    const context = reviewContext;
    const ids = rows.map(function (row) { return row.id; });
    const number = ++asking;
    counting = number;
    confirmation = null;
    render();
    let counts;
    try {
      counts = await post(SELECTION_URL, { review_context: context, mark_ids: ids }, READ_WAIT_MS);
    } catch (_) {
      counts = null;
    }
    if (number !== counting) return;
    counting = 0;
    // No longer the rows the owner chose. A deletion found at work takes every
    // tick off, so it ends here too.
    if (context !== reviewContext || !sameNames(selectedRows().map(function (row) { return row.id; }), ids)) return;
    if (validCounts(counts)) confirmation = { kind: 'delete', fromSelection: true, rows: rows, counts: counts, reviewContext: context, opener: opener };
    else unreadSelection = true;
    render();
  }

  function tooManySelected() {
    setOutcome('<p>' + renderHtml('journal.window.home.originals.bulk.limit', [['selection_limit', String(MAX_SELECTED_MARKS)]]) + '</p>');
    render();
  }

  function wire() {
    if (!card) return;
    const generation = renderGeneration;
    const context = reviewContext;
    const renderedRows = rows;
    card.querySelectorAll('[data-removal-action]').forEach(function (control) {
      const looking = ['previous', 'next', 'open-group', 'show-all', 'more-groups'].includes(control.dataset.removalAction);
      if (busy() && !looking && !['stop', 'stop-run'].includes(control.dataset.removalAction)) control.disabled = true;
      control.addEventListener('click', function () {
        if (generation !== renderGeneration || context !== reviewContext) return;
        counting = 0;
        if (unreadSelection) {
          unreadSelection = false;
          render();
        }
        const action = control.dataset.removalAction;
        if (action === 'stop') { stop(activeAction); return; }
        if (action === 'stop-run') {
          // Also after the page was out of view: only the owner's own stop
          // asks the part under way to stop too.
          if (!run?.going || run.stopping === 'owner') return;
          run.stopping = 'owner';
          if (activeAction?.run === run) stop(activeAction);
          render();
          return;
        }
        if (busy() && !looking) return;
        const row = renderedRows.find(function (candidate) {
          return candidate.id === control.dataset.markId;
        });
        if (action === 'previous' || action === 'next') {
          if (action === 'next' ? nextOffset === null : !previousOffsets.length) return;
          turnTo(action === 'next'
            ? { group: filter, offset: nextOffset, previous: previousOffsets.concat(pageOffset) }
            : { group: filter, offset: previousOffsets.at(-1), previous: previousOffsets.slice(0, -1) },
          '.removals-card-pages button:not(:disabled)');
          return;
        }
        const group = groups.find(function (candidate) { return groupKey(candidate) === control.dataset.markId; });
        if (action === 'open-group' && group) {
          turnTo({ group: { month: group.month, device: group.device } }, '[data-removal-action="show-all"]');
          return;
        }
        if (action === 'show-all') {
          turnTo({ group: null }, '[data-removal-action="open-group"]');
          return;
        }
        if (action === 'more-groups') {
          allGroups = true;
          render(groups[GROUPS_SHOWN] && actionKey('group-delete', groupKey(groups[GROUPS_SHOWN])));
          return;
        }
        if (action === 'group-delete' && group) askGroup('approve', group);
        if (action === 'group-keep' && group) askGroup('decline', group);
        if (action === 'confirm' && confirmation?.kind === 'group') { startRun(); return; }
        if (action === 'approve' && row) openDeleteConfirmation([row], false);
        if (action === 'decline' && row) submit('decline', [row], context);
        if (action === 'cancel') {
          const opener = confirmation?.opener;
          confirmation = null;
          render(opener);
        }
        if (action === 'confirm' && confirmation && confirmation.kind === 'delete') {
          submit('approve', confirmation.rows, confirmation.reviewContext);
        }
        if (action === 'select-all') {
          choose(markedRows().map(function (item) { return item.id; }));
          render();
        }
        if (action === 'clear-selection') {
          choose([]);
          render(actionKey('select-all'));
        }
        if (action === 'delete-selected') {
          if (selected.size === 0) return;
          if (selected.size > MAX_SELECTED_MARKS) {
            tooManySelected();
            return;
          }
          openDeleteConfirmation(selectedRows(), true);
        }
        if (action === 'keep-selected') {
          if (selected.size === 0) return;
          if (selected.size > MAX_SELECTED_MARKS) {
            tooManySelected();
            return;
          }
          submit('decline', selectedRows(), context);
        }
        if (action === 'finish') {
          asking += 1;
          confirmation = { kind: 'recover', opener: focusedKey() };
          render();
        }
        if (action === 'confirm-finish') submitRecover();
      });
    });
    card.querySelectorAll('[data-removal-select]').forEach(function (control) {
      control.disabled = busy();
      control.addEventListener('click', function () {
        if (busy() || generation !== renderGeneration || context !== reviewContext || !context) return;
        const id = control.dataset.markId;
        if (!id) return;
        const ids = Array.from(selected);
        choose(selected.has(id) ? ids.filter(function (other) { return other !== id; }) : ids.concat(id));
        unreadSelection = false;
        render();
      });
    });
  }

  function detach() {
    // The batch in flight finishes on its own and no other starts. The next
    // visit, which can run a new copy of this script, says so.
    if (run?.going && window.HomeOriginals) window.HomeOriginals.left = run.name;
    run = null;
    whenSeen = [];
    mountEpoch += 1;
    refreshGeneration += 1;
    renderGeneration += 1;
    if (activeAction?.timer !== null && activeAction?.timer !== undefined) window.clearTimeout(activeAction.timer);
    activeAction = null;
    counting = 0;
    unreadSelection = false;
    card = null;
    mountedRoot = null;
  }

  // Where the owner is in the list: the group, the page and the ticks. Never a
  // question that is open, or an answer that has been sent.
  function place() {
    const ticked = leftTicked || (busy() ? [] : selectedRows().map(heldBy));
    return {
      state: { group: filter, offset: pageOffset, previous: previousOffsets, groups: allGroups, ticked: ticked },
      unfinished: ticked.length > 0,
    };
  }

  function mount(left) {
    // The originals list has its own page; the first page shows only a row
    // that links to it.
    const pathname = window.location.pathname || '';
    const root = document.querySelector('[data-home-root]');
    if (!pathname.startsWith('/app/home/originals/') || !root) { detach(); return; }
    if (root === mountedRoot && card) { refresh(); return; }
    detach();
    reviewContext = null;
    pageOffset = left?.offset || 0;
    nextOffset = null;
    totalRows = 0;
    allFromRetention = false;
    previousOffsets = left?.previous || [];
    selected = new Set();
    leftTicked = left?.ticked?.length ? left.ticked : null;
    confirmation = null;
    outcomeHtml = '';
    shown = null;
    groups = [];
    filter = left?.group || null;
    allGroups = Boolean(left?.groups);
    unreadGroup = null;
    runningNow = null;
    if (window.HomeOriginals.left) run = { name: window.HomeOriginals.left, going: false, halt: { why: 'left' } };
    window.HomeOriginals.left = null;
    mountedRoot = root;
    card = document.createElement('div');
    card.setAttribute('data-removals-card', '');
    root.appendChild(card);
    refresh();
  }

  window.HomeOriginals = {
    // A list the journal couldn't read is said with a 200 and has no place in it.
    async needs(read, left) {
      const list = await read(listUrl(left?.offset || 0, left?.group));
      if (!Number.isSafeInteger(list.offset)) throw new Error('home: the originals list could not be read');
    },
    // The group whose answer was cut short by leaving the page, if any.
    left: window.HomeOriginals?.left || null,
    mount(ctx) {
      originalsCtx = ctx;
      reportHomeReady = ctx.ready;
      retired = false;
      ctx.on(document, 'visibilitychange', viewChanged);
      ctx.onReturn(returned);
      ctx.keep?.({ save: place });
      window.SolGlance?.listen(document.querySelector('[data-home-root]'), { signal: ctx.signal });
      ctx.onDispose(function () {
        detach();
        if (originalsCtx === ctx) {
          originalsCtx = null;
          reportHomeReady = function () {};
        }
      });
      mount(ctx.place);
    },
    // The list read again, on the page it is already on.
    refresh() {
      mount();
    }
  };
})();
