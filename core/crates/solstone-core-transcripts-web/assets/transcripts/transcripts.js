// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Transcripts on the view contract: everything below runs when the view is
// mounted, and what it adds to the page goes when it is disposed. A day step
// is taken in place (`update`), so the view, its journal-wide reads and the
// date picker's calendar stay.
(() => {
  const dayAddress = (view, day) => (view === 'memories'
    ? `/app/transcripts/api/browser/day/${day}` : `/app/transcripts/api/day/${day}`);
  // An address with no day has been given one before the view opens.
  const needs = async (route, read) => {
    if (route.day) await read(dayAddress(route.view, route.day));
  };
  window.SolViews.register('transcripts', { needs, mount: mountTranscripts, staged: true });
  window.SolViews.register('memories', { needs, mount: mountTranscripts, staged: true });

  // A delete's receipt can stay up after this view is gone, or after the day
  // has changed. The button looks the view up when it is clicked. It does not
  // keep the view. While that day is showing, the view puts the segment back.
  // Otherwise the same recover runs and only the receipt is shown.
  let transcriptHooks = null;

  function transcriptsShowing(day) {
    const current = window.SolViews && window.SolViews.current && window.SolViews.current();
    if (!current || !['transcripts', 'memories'].includes(current.name) || !current.ctx || current.ctx.disposed) return false;
    if (!transcriptHooks || transcriptHooks.shown() !== day) return false;
    const routeDay = current.ctx.route && current.ctx.route.day;
    return routeDay === day;
  }

  function openPage(url) {
    if (!window.solRouter?.navigate?.(url)) window.location.href = url;
  }

  function goToSettingsTrash() {
    openPage('/app/settings#trash');
  }

  function transcriptCount(name, amount, display = String(amount)) {
    return [[name + '_quantity', window.JournalI18n.cardinalQuantity(amount)], [name, display]];
  }

  // Owner copy for deleting a segment: the dialog, its erase step and the receipt.
  function transcriptTrashCopy() {
    return {
      select: window.JournalI18n.render('journal.window.transcripts.trash.copy.select.select'),
      selectAll: window.JournalI18n.render('journal.window.transcripts.trash.copy.selectall.select.all'),
      selected: ({ n }) => window.JournalI18n.render('journal.window.transcripts.trash.selection.count', transcriptCount('segments', n)),
      delete: window.JournalI18n.render('journal.window.transcripts.trash.copy.delete.delete'),
      done: window.JournalI18n.render('journal.window.transcripts.trash.copy.done.done'),
      pickRange: ({ start, end }) => window.JournalFormat.clockSpan(start, end),
      set: {
        moveTitle: ({ n }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.selection.move.title', transcriptCount('segments', n)),
        eraseTitle: ({ n }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.selection.erase.title', transcriptCount('segments', n)),
        more: ({ n }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.selection.more', transcriptCount('segments', n)),
        moveReach: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.movereach.they.leave.your.journal.now.and'),
        eraseReach: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.erasereach.they.leave.your.journal.now.and'),
        moveLead: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.movelead.this.moves.each.segment.s.own'),
        eraseLead: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.eraselead.this.erases.each.segment.s.own'),
        moveStays: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.movestays.activities.made.from.them.drop.them'),
        moveFound: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.movefound.detected.entities.drop.them.too.and'),
        eraseStays: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.erasestays.activities.made.from.them.drop.them'),
        eraseFound: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.erasefound.detected.entities.drop.them.too.and'),
        size: ({ size }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.media.size', [['media_size', String(size ?? '')]]),
      },
      notes: {
        busy: window.JournalI18n.render('journal.window.transcripts.trash.copy.busy.this.is.already.being.moved.or'),
        importing: window.JournalI18n.render('journal.window.transcripts.trash.copy.importing.this.wasn.t.moved.because.it'),
        other: window.JournalI18n.render('journal.window.transcripts.trash.copy.other.this.wasn.t.moved.try.again'),
        eraseImporting: window.JournalI18n.render('journal.window.transcripts.trash.copy.eraseimporting.this.wasn.t.erased.because.it'),
        eraseOther: window.JournalI18n.render('journal.window.transcripts.trash.copy.eraseother.this.wasn.t.erased.try.again'),
        sourceImporting: window.JournalI18n.render('journal.window.transcripts.trash.copy.waits.move'),
        eraseSourceImporting: window.JournalI18n.render('journal.window.transcripts.trash.copy.waits.erase'),
      },
      setReceipt: {
        moved: { title: ({ n }) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.segments.moved', transcriptCount('segments', n)), message: ({ date }) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.segments.erase.when', window.JournalFormat.eraseArgs(date)) },
        partMoved: { title: ({ done, n }) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.partial.move', [...transcriptCount('processed', done), ...transcriptCount('segments', n)]) },
        still: (count) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.marked.remaining', transcriptCount('remaining', count)),
        noneMoved: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.couldn.t.move.those.to.the') },
        noneStill: (count) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.keep.remaining', transcriptCount('remaining', count)),
        erased: { title: ({ n }) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.segments.erased', transcriptCount('segments', n)) },
        partErased: { title: ({ done, n }) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.partial.erase', [...transcriptCount('processed', done), ...transcriptCount('segments', n)]) },
        partErasedMessage: (count) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.erase.partial.help', [['remaining_quantity', window.JournalI18n.cardinalQuantity(count)]]),
        noneErased: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.couldn.t.erase.those') },
        noneErasedMessage: (count) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.erase.none.help', [['remaining_quantity', window.JournalI18n.cardinalQuantity(count)]]),
        recovered: { title: ({ n }) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.segments.recovered', transcriptCount('segments', n)), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.they.re.back.in.your.journal') },
        partRecovered: { title: ({ done, n }) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.partial.recovery', [...transcriptCount('processed', done), ...transcriptCount('segments', n)]) },
        partRecoveredMessage: (count) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.recovery.partial.help', [['remaining_quantity', window.JournalI18n.cardinalQuantity(count)]]),
        notSent: { title: window.SolWrites.unsettledText('not_sent') },
        recoverFailed: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.couldn.t.recover.those'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.they.re.still.in.the.trash') },
        noAnswerMove: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.they.may.already.be.in.the') },
        noAnswerErase: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.they.may.already.be.erased.reload') },
        noAnswerRecover: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.they.may.already.be.back.in') },
      },
      move: {
        title: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.title.delete.segment'),
        reach: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and.variant2'),
        lead: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.lead.this.moves.the.segment.s.own'),
        stays: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.stays.activities.made.from.it.drop.it'),
        found: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and'),
        size: ({ size }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.media.size', [['media_size', String(size ?? '')]]),
      },
      // A segment from an import: its last takes the import and the file it
      // kept; any other leaves them. Keyed on `kept`, the files the import's
      // own record holds.
      imports: {
        importGoes: {
          label: ({ label }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.import.move.named', [['import_name', String(label ?? '')]]),
          one: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from.variant2'),
          many: ({ n }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.import.move.files.count', transcriptCount('retained_files', n)),
          none: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from.variant2'),
          unknown: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from.variant2'),
        },
        importErased: {
          label: ({ label }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.import.erase.named', [['import_name', String(label ?? '')]]),
          one: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from'),
          many: ({ n }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.import.erase.files.count', transcriptCount('retained_files', n)),
          none: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from'),
          unknown: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from'),
        },
        waitingErased: {
          one: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.one.the.import.s.other.segment.in'),
          many: ({ w }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.import.pending.count', transcriptCount('waiting_segments', w)),
        },
        importStays: {
          label: ({ label }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.import.stay.named', [['import_name', String(label ?? '')]]),
          one: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.one.the.file.it.came.from.stays'),
          many: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.many.the.files.its.import.kept.stay'),
          unknown: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.unknown.any.file.its.import.kept.stays'),
        },
        openImport: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.openimport.open.the.import'),
        importMaybe: {
          move: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.move.if.it.s.the.last.segment'),
          erase: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.erase.if.it.s.the.last.segment'),
        },
        setTakes: {
          label: ({ label }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.import.set.move.named', [['import_name', String(label ?? '')]]),
          one: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the.variant2'),
          oneNone: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the.variant2'),
          many: ({ k }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.imports.set.move.count', transcriptCount('imports', k)),
          manyNone: ({ k }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.imports.set.move.without.files.count', transcriptCount('imports', k)),
        },
        setErases: {
          label: ({ label }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.import.set.erase.named', [['import_name', String(label ?? '')]]),
          one: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the'),
          oneNone: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the'),
          many: ({ k }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.imports.set.erase.count', transcriptCount('imports', k)),
          manyNone: ({ k }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.imports.set.erase.without.files.count', transcriptCount('imports', k)),
        },
        setWaiting: {
          oneOne: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.oneone.other.segment.from.that.import.in'),
          oneMany: ({ w }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.import.set.pending.count', transcriptCount('waiting_segments', w)),
          manyOne: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.manyone.other.segment.from.those.imports.in'),
          manyMany: ({ w }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.imports.set.pending.count', transcriptCount('waiting_segments', w)),
        },
        setStays: {
          label: ({ label }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.imports.stay.named', [['import_name', String(label ?? '')]]),
          one: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.one.the.file.import.kept.stays.in'),
          many: ({ j }) => window.JournalI18n.render('journal.window.transcripts.consent.trash.imports.stay.count', transcriptCount('imports', j)),
        },
        setMaybe: {
          move: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.move.if.these.include.the.last.segments'),
          erase: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.erase.if.these.include.the.last.segments'),
        },
      },
      erase: {
        title: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.title.erase.this.segment.now'),
        reach: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and'),
        lead: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.lead.this.erases.the.segment.s.own'),
        stays: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.stays.activities.made.from.it.drop.it'),
        found: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and.variant2'),
      },
      parts: {
        audio: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.audio.audio'),
        screen: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.screen.screen.frames'),
        transcript: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.transcript.transcript'),
        analysis: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.analysis.analysis.stored.with.it'),
        location: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.location.location'),
        // J8 in the design system's screenshots copy file: a screenshot's
        // segment holds its screenshot, not audio or frames.
        screenshot: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.screenshot.screenshot'),
        photo: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.photo.photo'),
        imported: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.imported.content'),
        message: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.messages.message'),
        messages: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.messages.messages'),
        conversation: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.conversation.conversation'),
        folderActivity: window.JournalI18n.render('journal.window.transcripts.folder.delete.part'),
        notes: window.JournalI18n.render('journal.window.sources.folders.kind.notes'),
        documents: window.JournalI18n.render('journal.window.sources.folders.kind.documents'),
        transcripts: window.JournalI18n.render('journal.window.sources.folders.kind.transcripts'),
        screenshots: window.JournalI18n.render('journal.window.sources.folders.kind.screenshots'),
        photos: window.JournalI18n.render('journal.window.sources.folders.kind.photos'),
        cameraFrames: window.JournalI18n.render('journal.window.transcripts.glow.delete.part.frames'),
        typedWords: window.JournalI18n.render('journal.window.transcripts.glow.delete.part.typed'),
        tappedNotes: window.JournalI18n.render('journal.window.transcripts.glow.delete.part.tapped'),
      },
      photoLibraryStays: window.JournalI18n.render('journal.window.transcripts.consent.trash.photo.library.stays'),
      folderStays: window.JournalI18n.render('journal.window.transcripts.folder.delete.reassurance'),
      socialStays: window.JournalI18n.render('journal.window.transcripts.social.trash.note'),
      buttons: {
        eraseNow: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.erasenow.erase.now'),
        cancel: window.JournalI18n.render('journal.window.transcripts.trash.copy.cancel.cancel'),
        moveToTrash: window.JournalI18n.render('journal.window.transcripts.consent.trash.copy.movetotrash.move.to.trash'),
        back: window.JournalI18n.render('journal.window.transcripts.trash.copy.back.back'),
        recover: window.JournalI18n.render('journal.window.transcripts.trash.copy.recover.recover'),
        openTrash: window.JournalI18n.render('journal.window.transcripts.trash.copy.opentrash.open.trash'),
      },
      receipt: {
        moved: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.moved.to.the.trash'), message: ({ date }) => window.JournalI18n.render('journal.window.transcripts.trash.receipt.segment.erase.when', window.JournalFormat.eraseArgs(date)) },
        recovered: { title: window.JournalI18n.render('journal.window.transcripts.trash.receipt.segment.recovered'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.it.s.back.in.your.journal') },
        erased: { title: window.JournalI18n.render('journal.window.transcripts.trash.receipt.segment.erased') },
        notSent: { title: window.SolWrites.unsettledText('not_sent') },
        recoverFailed: { title: window.JournalI18n.render('journal.window.transcripts.trash.receipt.segment.recovery.failed'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.it.s.still.in.the.trash') },
        moveRefused: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.couldn.t.move.that.to.the'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.it.s.still.in.your.journal') },
        eraseRefused: { title: window.JournalI18n.render('journal.window.transcripts.trash.receipt.segment.erase.failed'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.it.s.still.in.your.journal') },
        eraseFailed: { title: window.JournalI18n.render('journal.window.transcripts.trash.receipt.segment.erase.failed'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.it.s.in.the.trash.you') },
        noAnswerMove: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.it.may.already.be.in.the') },
        noAnswerErase: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.it.may.already.be.erased.reload') },
        noAnswerRecover: { title: window.JournalI18n.render('journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer'), message: window.JournalI18n.render('journal.window.transcripts.trash.copy.message.it.may.already.be.back.in') },
      },
    };
  }

  function plainSegment(seg) {
    if (!seg || typeof seg !== 'object') return seg;
    const copy = {};
    Object.keys(seg).forEach((key) => {
      const value = seg[key];
      if (typeof value === 'function') return;
      if (value && typeof value === 'object' && typeof value.nodeType === 'number') return;
      copy[key] = value;
    });
    return copy;
  }

  function renderTranscriptCopy(message, values) {
    return typeof message === 'function' ? message(values) : message;
  }

  function showTranscriptNotice(notice) {
    window.AppServices.notifications.show(notice);
  }

  function awayTrashReceipt(copy, kind, fill = {}, buttons = []) {
    const card = copy.receipt[kind];
    const settled = kind === 'moved' || kind === 'recovered' || kind === 'erased';
    const notice = {
      app: 'memories',
      icon: settled ? (kind === 'recovered' ? 'undo-2' : 'trash-2') : 'triangle-alert',
      title: renderTranscriptCopy(card.title, fill),
      dismissible: true,
      buttons,
    };
    if (card.message && (kind !== 'moved' || fill.date)) notice.message = renderTranscriptCopy(card.message, fill);
    if (settled) notice.autoDismiss = 10000;
    showTranscriptNotice(notice);
  }

  function awaySetReceipt(copy, card, fill = {}, buttons = [], options = {}) {
    const notice = {
      app: 'memories',
      icon: options.icon || (options.settled ? 'trash-2' : 'triangle-alert'),
      title: renderTranscriptCopy(card.title, fill),
      dismissible: true,
      buttons,
    };
    const message = options.message !== undefined ? options.message : card.message && renderTranscriptCopy(card.message, fill);
    if (message) notice.message = message;
    if (options.settled) notice.autoDismiss = 10000;
    showTranscriptNotice(notice);
  }

  function awayOpenTrash(copy) {
    return { label: copy.buttons.openTrash, onClick: goToSettingsTrash };
  }

  function segmentRecoverClick(trashId, seg, segDay, copy) {
    const snapshot = plainSegment(seg);
    return async function () {
      if (transcriptHooks && transcriptsShowing(segDay)) {
        await transcriptHooks.recoverSegment(trashId, snapshot, segDay);
        return;
      }
      await recoverSegmentAway(trashId, snapshot, segDay, copy);
    };
  }

  // A change to the trash is sent once. Its receipt comes wherever the owner is
  // by then, so it belongs to the page and not to the day it was made on. The
  // same one pressed again meanwhile shares its answer, which is told once.
  const trashActs = new WeakSet();
  function changeTrash({ write = window.apiJson, url, method = 'POST', body, ...change }) {
    const act = window.SolWrites.settle(window.SolWrites.page(), {
      ...change,
      intent: JSON.stringify(body || {}),
      send: () => write(url, {
        method,
        noAuthRedirect: true,
        ...(body ? { headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) } : {}),
      }),
    });
    if (trashActs.has(act)) return { state: 'dropped' };
    trashActs.add(act);
    return act;
  }

  // Which of these segments their day lists. The trash turns down a recover of
  // what an earlier press already brought back, and only the day tells that from
  // one that still waits there.
  const listOf = (seg, day) => (seg.locationRow
    ? `/app/transcripts/api/location/${day}` : dayAddress('transcripts', day));
  async function listedAgain(segs, day) {
    const lists = new Map();
    for (const url of new Set(segs.map((seg) => listOf(seg, day)))) {
      const list = await window.apiJson(url, { fresh: true, scope: 'shell' });
      lists.set(url, Array.isArray(list?.segments) ? list.segments : []);
    }
    return segs.map((seg) => lists.get(listOf(seg, day)).some((row) => row.key === seg.key && row.stream === seg.stream));
  }

  // What came back from the trash, and which receipt says so when not all of it
  // did. The trash can answer with an error after it has moved things back.
  // `listed` reads, for each id, whether its segment is in the journal again.
  async function recoverFromTrash(ids, write, listed = null) {
    let shown = [];
    const look = async () => {
      shown = await listed();
      return shown;
    };
    const { state, value } = await changeTrash({
      write,
      subject: `trash ${ids.join()}`,
      kind: 'recover',
      url: '/app/settings/api/trash/recover',
      body: { ids, page: 'transcripts' },
      refused: ['invalid_config_value'],
      ...(listed ? { check: look, shown: (read) => read.every(Boolean) } : {}),
    });
    if (state === 'dropped') return null;
    if (state === 'not_sent') return { back: [], failed: [], kind: 'notSent' };
    if (state === 'refused' || state === 'denied') return { back: [], failed: [], kind: 'recoverFailed' };
    const answered = Array.isArray(value?.done);
    const cameBack = () => ids.filter((id, index) => (answered && value.done.includes(id)) || shown[index]);
    if (state === 'saved' && listed && cameBack().length < ids.length) await look().catch(() => {});
    const back = cameBack();
    const kind = back.length === ids.length ? 'recovered' : answered ? 'recoverFailed' : 'noAnswerRecover';
    return { back, failed: Array.isArray(value?.failed) ? value.failed : [], kind };
  }

  async function recoverSegmentAway(trashId, seg, segDay, copy) {
    const result = await recoverFromTrash([trashId], undefined, () => listedAgain([seg], segDay));
    if (!result) return;
    awayTrashReceipt(copy, result.kind, {}, result.kind === 'recoverFailed' ? [awayOpenTrash(copy)] : []);
  }

  function setRecoverClick(items, segDay, copy) {
    const snapshot = items.map(({ seg, entry }) => ({
      seg: plainSegment(seg),
      entry: { trash: { id: entry && entry.trash && entry.trash.id } },
    }));
    return async function () {
      if (transcriptHooks && transcriptsShowing(segDay)) {
        await transcriptHooks.recoverSet(snapshot, segDay);
        return;
      }
      await recoverSetAway(snapshot, segDay, copy);
    };
  }

  async function recoverSetAway(moved, segDay, copy) {
    const cards = copy.setReceipt;
    const ids = moved.map(({ entry }) => entry.trash.id);
    const one = ids.length === 1;
    const result = await recoverFromTrash(ids, undefined, () => listedAgain(moved.map(({ seg }) => seg), segDay));
    if (!result) return;
    if (result.kind === 'notSent' || result.kind === 'noAnswerRecover') {
      if (one) awayTrashReceipt(copy, result.kind);
      else awaySetReceipt(copy, cards[result.kind]);
      return;
    }
    const { back } = result;
    if (back.length && back.length === ids.length) {
      if (one) awayTrashReceipt(copy, 'recovered');
      else awaySetReceipt(copy, cards.recovered, { n: ids.length }, [], { settled: true, icon: 'undo-2' });
    } else if (back.length) {
      const others = ids.length - back.length;
      awaySetReceipt(copy, cards.partRecovered, { done: back.length, n: ids.length }, [awayOpenTrash(copy)], {
        message: cards.partRecoveredMessage(others),
      });
    } else if (one) {
      awayTrashReceipt(copy, 'recoverFailed', {}, [awayOpenTrash(copy)]);
    } else {
      awaySetReceipt(copy, cards.recoverFailed, {}, [awayOpenTrash(copy)]);
    }
  }

  function mountTranscripts(ctx) {
    // The receipt of a delete looks this mount up by this object, and only
    // while it is still the one showing. A throw before it is published leaves
    // none, including one a previous mount published.
    transcriptHooks = null;
    let noticeHooks = null;
    ctx.onDispose(() => {
      if (transcriptHooks === noticeHooks) transcriptHooks = null;
    });

    // Timers, observers and reads belong to this mount.
    const setTimeout = ctx.setTimeout;
    const clearTimeout = ctx.clearTimeout;
    const fetch = ctx.fetch;
    const apiJson = ctx.read;
    const scopedObserver = (Kind) => (Kind ? function (callback, options) {
      return ctx.observe(new Kind(callback, options));
    } : Kind);
    const ResizeObserver = scopedObserver(window.ResizeObserver);
    const MutationObserver = scopedObserver(window.MutationObserver);
    const IntersectionObserver = scopedObserver(window.IntersectionObserver);

    // A read of the day on the page. After a day step its answer is never
    // drawn, and it is aborted. Each of those reads is its own pending
    // promise, so one shared promise cannot keep every day that moved on.
    let dayScope = window.SolStore.createAbort();
    let dayEpoch = 0;
    let nowTimer = null;
    const dayInit = (init) => Object.assign({}, init, {
      signal: window.SolStore.eitherSignal(init?.signal || null, dayScope.signal)
    });
    const unsettled = () => new Promise(() => {});
    const forTheDay = (request) => {
      const asked = dayEpoch;
      return request.then(
        (value) => (asked === dayEpoch ? value : unsettled()),
        (error) => (asked === dayEpoch ? Promise.reject(error) : unsettled())
      );
    };
    // After a Back another journal may answer at this address by now, so what is read
    // next waits until this one has said that it is still the same. Asking may end in
    // a question to the owner. After a no, only a read they press for asks again, and
    // nothing timed or told by the link does.
    let named = true;
    let naming = null;
    let refused = false;
    let pressed = false;
    for (const type of ['click', 'keydown']) {
      // The answer to that question is no press on this page.
      ctx.on(window, type, (event) => { pressed ||= !event.target?.closest?.('.convey-question'); }, true);
    }
    function askName() {
      named = false;
      refused = false;
      pressed = false;
      const asked = ctx.sameJournal().then((same) => {
        if (naming === asked) {
          named = same;
          refused = !same;
        }
        return same;
      });
      naming = asked;
      return asked;
    }
    const onceNamed = async (read) => {
      if (refused && pressed) askName();
      if (await naming) return read();
      if (ctx.disposed) return unsettled();
      throw new TypeError('the journal has not said its name');
    };
    const readOfDay = (via) => (url, init) => {
      const own = dayInit(init);
      return forTheDay(named ? via(url, own) : onceNamed(() => via(url, own)));
    };
    const dayFetch = readOfDay(fetch);
    const dayRead = readOfDay(apiJson);

    // A change made on this page, sent once. `segment` is where it was made:
    // what becomes of it is drawn only while that is still what is open.
    const postJson = (url, body, headers = {}) => ctx.write(url, {
      method: 'POST',
      noAuthRedirect: true,
      headers: { 'Content-Type': 'application/json', ...headers },
      body: JSON.stringify(body),
    });
    const segmentUrl = (seg, segDay = day) => `/app/transcripts/api/segment/${segDay}/${seg.stream}/${seg.key}`;
    const readSegment = (url) => apiJson(url, { fresh: true });
    const analysisRefused = () => window.JournalI18n.render('journal.window.transcripts.analysis.request.failed');
    // Whether the day a change was made on is still the one on the page. The
    // owner is always told what became of it, but it touches the page only then.
    const stillOn = (segDay) => !ctx.disposed && day === segDay;
    // Whether what became of a change can still be drawn where it was made. If
    // the owner has something else open by then, or `control` has been drawn
    // anew, it's said over the page, in the words `refused` for a change the
    // journal wouldn't make.
    function drawnAt(seg, segDay, state, control, refused = analysisRefused()) {
      if (state === 'dropped' || ctx.disposed) return false;
      if (stillOn(segDay) && isOpenSegment(seg) && (state === 'saved' || !control || control.isConnected)) return true;
      if (state !== 'saved') {
        window.AppServices.notifications.show({
          app: 'memories',
          icon: 'triangle-alert',
          title: window.SolWrites.unsettledText(state) || refused,
          action: `/app/memories/${segDay}?stream=${encodeURIComponent(seg.stream)}#${seg.key}`,
          dismissible: true,
        });
      }
      return false;
    }

    let reportTranscriptsReady = ctx.ready;

    const escapeHtml = (value) => window.AppServices.escapeHtml(value);
    // An audio line's words as captured, with each possible name the journal
    // suggests shown right after the words it may refer to, as tentative.
    // `at` is a UTF-16 offset into the words; the words themselves never change.
    const renderAudioText = (item) => {
      const text = item.markdown || '';
      const marks = Array.isArray(item.possible_names) ? item.possible_names : [];
      let html = '';
      let cursor = 0;
      marks.forEach((mark) => {
        const at = Math.min(text.length, Math.max(cursor, Number(mark.at) || 0));
        html += escapeHtml(text.slice(cursor, at));
        html += ` <span class="tr-possible-name">${window.JournalI18n.renderHtml('journal.window.transcripts.entry.possible.name', [['entity_name', String(mark.name || '')]])}</span>`;
        cursor = at;
      });
      return html + escapeHtml(text.slice(cursor));
    };
    // Timeline bounds - computed dynamically from content
    const DEFAULT_START = 8 * 60;   // 8:00 AM default
    const DEFAULT_END = 20 * 60;    // 8:00 PM default
    const MIN_SPAN = 12 * 60;       // Minimum 12-hour span
    const BUFFER = 30;              // 30-minute buffer on each side

    let timelineStart = DEFAULT_START;
    let timelineEnd = DEFAULT_END;

    const STEP = 15;
    const DEFAULT_LEN = 60;
    const MIN_LEN = 15;
    // .tr-timeline-label / .tr-zoom-timeline-label height. trGrid/trLabels/
    // trSegments/trBodyEvents (and zoom-rail equivalents) sit below it via
    // their own CSS top inset, but trSelWrap and .tr-now-marker render directly
    // against the rail's padding box and must add this offset themselves.
    const HEADER_HEIGHT = 16;

    // The day on the page. A day step changes it in place (changeDay).
    let day = ctx.route.day;
    let TR_COPY = {};

    // This view uses sentence case for these two headings on every day step.
    const dayHeading = document.querySelector('[data-date-nav-heading]');
    if (dayHeading) {
      const dayLabels = new Map([
        [window.JournalI18n.render('journal.window.date.today'), window.JournalI18n.render('journal.window.transcripts.date.today')],
        [window.JournalI18n.render('journal.window.date.yesterday'), window.JournalI18n.render('journal.window.transcripts.date.yesterday')]
      ]);
      const setDayHeadingLabel = () => {
        const text = dayHeading.textContent;
        const label = dayLabels.get(text);
        if (label && label !== text) dayHeading.textContent = label;
      };
      setDayHeadingLabel();
      new MutationObserver(setDayHeadingLabel).observe(dayHeading, { childList: true, characterData: true, subtree: true });
    }

    // Elements - main timeline
    const timeline = document.getElementById('trTimeline');
    const grid = document.getElementById('trGrid');
    const labels = document.getElementById('trLabels');
    const segmentsLane = document.getElementById('trSegments');
    const bodyEventsLane = document.getElementById('trBodyEvents');
    const selWrap = document.getElementById('trSelWrap');
    const sel = selWrap.querySelector('.tr-sel');

    // Elements - zoom timeline
    const zoom = document.getElementById('trZoom');
    const zoomGrid = document.getElementById('trZoomGrid');
    const zoomLabels = document.getElementById('trZoomLabels');
    const zoomSegments = document.getElementById('trZoomSegments');
    // The device heading each stream column of the detail rail.
    const zoomStreams = document.getElementById('trZoomStreams');
    // The card widens the detail rail for a day with several streams.
    const railCard = document.querySelector('.tr-card');
    const segmentPicker = document.getElementById('trSegmentPicker');
    const segmentPickerLabel = document.getElementById('trSegmentPickerLabel');
    const segmentChoiceId = seg => JSON.stringify([seg.stream, seg.key]);
    segmentPicker.addEventListener('change', () => {
      const seg = allSegments.find(item => segmentChoiceId(item) === segmentPicker.value);
      if (seg) selectSegment(seg);
      window.SolFocus.keepAfterPick(segmentPicker, ctx);
    });

    // Elements - content panel
    const titleEl = document.querySelector('.tr-title');
    const copyStreamBtn = document.getElementById('trCopyStreamBtn');
    const toastEl = document.getElementById('trToast');
    let toastTimer = null;
    function showToast(msg) {
      if (!toastEl) return;
      toastEl.textContent = msg;
      toastEl.hidden = false;
      clearTimeout(toastTimer);
      toastTimer = setTimeout(() => { toastEl.hidden = true; }, 2500);
    }

    async function clipboardWriteText(text) {
      if (!navigator.clipboard || typeof navigator.clipboard.writeText !== 'function') {
        return false;
      }
      try {
        await navigator.clipboard.writeText(text);
        return true;
      } catch (err) {
        window.logError?.(err, { context: 'transcripts: clipboard write failed' });
        return false;
      }
    }

    if (copyStreamBtn) {
      copyStreamBtn.addEventListener('click', async () => {
        const stream = (selectedSegment && selectedSegment.stream) || (titleEl ? titleEl.title : '') || '';
        if (!stream) return;
        const ok = await clipboardWriteText(stream);
        showToast(ok ? window.JournalI18n.render('journal.window.transcripts.owner.status.or.action.stream.id.copied') : window.JournalI18n.render('journal.window.transcripts.owner.status.or.action.couldn.t.copy.stream.id'));
      });
    }
    const rangeText = document.getElementById('trRangeText');
    const momentBar = document.getElementById('trMomentBar');
    const momentPrevBtn = document.getElementById('trMomentPrev');
    const momentNextBtn = document.getElementById('trMomentNext');
    const momentPosEl = document.getElementById('trMomentPos');
    if (momentPrevBtn) momentPrevBtn.addEventListener('click', () => stepMoment(-1));
    if (momentNextBtn) momentNextBtn.addEventListener('click', () => stepMoment(1));
    if (momentBar) {
      momentBar.addEventListener('keydown', e => {
        if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
        e.preventDefault();
        stepMoment(e.key === 'ArrowRight' ? 1 : -1);
      });
    }
    const tabsContainer = document.getElementById('trTabs');
    tabsContainer.addEventListener('keydown', e => {
      if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return;
      e.preventDefault();
      const tabs = [...tabsContainer.querySelectorAll('.tr-tab')];
      const idx = tabs.indexOf(e.target);
      if (idx < 0) return;
      const next = e.key === 'ArrowRight'
        ? tabs[(idx + 1) % tabs.length]
        : tabs[(idx - 1 + tabs.length) % tabs.length];
      activateTab(next.dataset.tab);
      next.focus();
    });
    const panel = document.getElementById('trPanel');
    const damagedNotice = document.getElementById('trDamagedNotice');
    const warningNotice = document.getElementById('trWarningNotice');
    const warningText = document.getElementById('trWarningText');
    const warningDetails = document.getElementById('trWarningDetails');
    const warningCaret = document.getElementById('trWarningCaret');
    const deleteBtn = document.getElementById('trDeleteBtn');
    // Select mode: several segments in this range chosen together.
    const contentEl = document.getElementById('trContent');
    const selectBtn = document.getElementById('trSelectBtn');
    const pickPanel = document.getElementById('trPickPanel');
    const pickBar = document.getElementById('trPickBar');
    const pickIdle = document.getElementById('trPickIdle');
    const pickSome = document.getElementById('trPickSome');
    const pickAll = document.getElementById('trPickAll');
    const pickAllLabel = document.getElementById('trPickAllLabel');
    const pickCount = document.getElementById('trPickCount');
    const pickDelete = document.getElementById('trPickDelete');
    const pickDoneIdle = document.getElementById('trPickDoneIdle');
    const pickDoneSome = document.getElementById('trPickDoneSome');
    const pickList = document.getElementById('trPickList');
    // Whether select mode is on, the chosen segments by choice id, and the note
    // a refused one carries.
    const segPick = { on: false, chosen: new Map(), notes: new Map() };
    const bodyPanel = document.getElementById('trBodyPanel');
    const bodyPanelTitle = document.getElementById('trBodyPanelTitle');
    const bodyPanelRange = document.getElementById('trBodyPanelRange');
    const bodyPanelBody = document.getElementById('trBodyPanelBody');
    const bodyPanelClose = document.getElementById('trBodyPanelClose');
    const deleteSegmentModal = document.getElementById('trDeleteSegmentModal');
    const deleteSegmentModalBody = document.getElementById('trDeleteSegmentModalBody');
    const deleteSegmentModalHeader = document.getElementById('trDeleteSegmentModalHeader');
    const deleteSegmentModalTitle = document.getElementById('trDeleteSegmentModalTitle');
    const deleteSegmentModalClose = document.getElementById('trDeleteSegmentModalClose');
    const deleteSegmentModalMoveFoot = document.getElementById('trDeleteSegmentModalMoveFoot');
    const deleteSegmentModalEraseFoot = document.getElementById('trDeleteSegmentModalEraseFoot');
    const deleteSegmentModalErase = document.getElementById('trDeleteSegmentModalErase');
    const deleteSegmentModalCancel = document.getElementById('trDeleteSegmentModalCancel');
    const deleteSegmentModalConfirm = document.getElementById('trDeleteSegmentModalConfirm');
    const deleteSegmentModalBack = document.getElementById('trDeleteSegmentModalBack');
    const deleteSegmentModalEraseConfirm = document.getElementById('trDeleteSegmentModalEraseConfirm');
    // The "pick a time of day" invitation is for a day that has loaded.
    // While the day is read the panel says so; on a slow link the invitation
    // read as an empty day.
    const dayInvitationHtml = window.SurfaceState.empty({
      icon: window.ConveyIcons.svg('clock'),
      heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.your.day.at.a.glance'),
      desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.pick.part.of.the.day.on')
    });

    function emptyIconForModality(modality) {
      switch (modality) {
        case 'audio':
          return window.ConveyIcons.svg('volume-2');
        case 'screen':
          return window.ConveyIcons.svg('monitor');
        case 'image':
          return window.ConveyIcons.svg('eye');
        case 'signals':
          return window.ConveyIcons.svg('activity');
        case 'transcript':
        default:
          return window.ConveyIcons.svg('file-text');
      }
    }

    const BTN_LABEL_PENDING = window.JournalI18n.render('journal.window.transcripts.btn.label.pending.label.analyze.now');
    const BTN_LABEL_FAILED = window.JournalI18n.render('journal.window.transcripts.btn.label.failed.label.try.again');
    const ANALYZING_LABEL = window.JournalI18n.render('journal.window.transcripts.analyzing.label.label.analyzing');
    const AWAITING_THINKING_LABEL = window.JournalI18n.render('journal.window.transcripts.awaiting.thinking.label.label.awaiting.thinking');
    const BTN_TITLE = modality => ({
      image: window.JournalI18n.render('journal.window.transcripts.btn.title.image.describe.this.segment.s.photos.and'),
      audio: window.JournalI18n.render('journal.window.transcripts.btn.title.audio.transcribe.this.segment.s.audio.and'),
      screen: window.JournalI18n.render('journal.window.transcripts.btn.title.screen.describe.this.segment.s.screen.and'),
    })[modality] || window.JournalI18n.render('journal.window.transcripts.btn.title.label.process.this.segment.and.add.the');
    // A Granola meeting's own strings. Granola's notes sit apart from its
    // speech, and its speaker labels are shown as Granola's, never as a voice
    // the journal recognised.
    const GRANOLA_COPY = Object.freeze({
      heading: window.JournalI18n.render('journal.window.transcripts.granola.copy.heading.granola.s.notes.on.this.meeting'),
      summary: window.JournalI18n.render('journal.window.transcripts.granola.copy.summary.summary'),
      privateNotes: window.JournalI18n.render('journal.window.transcripts.granola.copy.privatenotes.your.notes'),
      attendees: window.JournalI18n.render('journal.window.transcripts.granola.copy.attendees.attendees'),
      calendar: window.JournalI18n.render('journal.window.transcripts.granola.copy.calendar.calendar.event'),
      open: window.JournalI18n.render('journal.window.transcripts.granola.copy.open.open.in.granola'),
      speakerAssistive: window.JournalI18n.render('journal.window.transcripts.granola.copy.speakerassistive.as.granola.labelled.the.speaker'),
      noTranscript: window.JournalI18n.render('journal.window.transcripts.granola.copy.notranscript.granola.has.no.transcript.for.this'),
    });

    // The screenshots source's owner strings, keyed to their ids in the design
    // system's screenshots copy file. Owner copy: voice-checked there.
    const SCREENSHOT_COPY = Object.freeze({
      J1: window.JournalI18n.render('journal.window.transcripts.screenshot.copy.j1.screenshot'),
      J3: window.JournalI18n.render('journal.window.transcripts.screenshot.copy.j3.the.text.in.this.screenshot.isn'),
      J4: window.JournalI18n.render('journal.window.transcripts.screenshot.copy.j4.screenshots'),
      J5: window.JournalI18n.render('journal.window.transcripts.screenshot.copy.j5.screenshot'),
      J6: window.JournalI18n.render('journal.window.transcripts.screenshot.copy.j6.thinking.isn.t.set.up.yet'),
      J6_ACTION: window.JournalI18n.render('journal.window.transcripts.screenshot.copy.j6.action.set.up.thinking'),
      J7: window.JournalI18n.render('journal.window.transcripts.screenshot.copy.j7.the.text.in.this.screenshot.couldn'),
    });
    const SCREENSHOT_GLYPH = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 8.5V5.5A1.5 1.5 0 0 1 5.5 4h3M15.5 4h3A1.5 1.5 0 0 1 20 5.5v3M20 15.5v3a1.5 1.5 0 0 1-1.5 1.5h-3M8.5 20h-3A1.5 1.5 0 0 1 4 18.5v-3"/><circle cx="12" cy="12" r="2.2"/></svg>';

    // Shared / imported photo owner copy. Owner copy: voice-checked.
    const PHOTO_COPY = Object.freeze({
      label: window.JournalI18n.render('journal.window.transcripts.photo.copy.label.photo'),
      viewerLabel: window.JournalI18n.render('journal.window.transcripts.photo.copy.viewerlabel.photo.viewer'),
      captionLabel: window.JournalI18n.render('journal.window.transcripts.photo.copy.captionlabel.your.note'),
      descriptionLabel: window.JournalI18n.render('journal.window.transcripts.photo.copy.descriptionlabel.generated.description'),
      pending: window.JournalI18n.render('journal.window.transcripts.photo.copy.pending'),
      noProcessing: window.JournalI18n.render('journal.window.transcripts.photo.copy.noprocessing.thinking.isn.t.set.up.yet'),
      noProcessingAction: window.JournalI18n.render('journal.window.transcripts.photo.copy.noprocessingaction.set.up.thinking'),
      unavailable: window.JournalI18n.render('journal.window.transcripts.photo.copy.unavailable.this.photo.couldn.t.be.described'),
      uploadFallback: window.JournalI18n.render('journal.window.transcripts.photo.copy.uploadfallback.no.date.in.photo.placed.at'),
    });
    const PHOTO_GLYPH = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3.5" y="5" width="17" height="14" rx="2"/><circle cx="9" cy="10" r="1.5"/><path d="M20.5 16l-4.5-4.5-6.5 6.5"/></svg>';
    const FOLDER_GLYPH = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>';
    const GLOW_GLYPH = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="4.5"/><path d="M12 2.5v2.2M12 19.3v2.2M4.9 4.9l1.6 1.6M17.5 17.5l1.6 1.6M2.5 12h2.2M19.3 12h2.2M4.9 19.1l1.6-1.6M17.5 6.5l1.6-1.6"/></svg>';

    function isGlowSegment(seg) {
      return Boolean(seg) && (seg.kind === 'glow' || (Array.isArray(seg.types) && seg.types.includes('glow')));
    }

    function isGlowDetail(data) {
      return Boolean(data && (data.kind === 'glow' || (data.glow && Array.isArray(data.glow.items))));
    }

    function glowDeviceLabel(stream) {
      const label = humanizeStreamName(stream || '');
      return String(label || '').replace(/\s*·\s*glow$/i, '').trim() || String(stream || '');
    }

    function glowHeaderTitle(seg) {
      return window.JournalI18n.render('journal.window.transcripts.glow.heading', [
        ['device', glowDeviceLabel(seg?.stream || '')],
      ]);
    }

    function glowLensLabel(lens) {
      return lens === 'front'
        ? window.JournalI18n.render('journal.window.transcripts.glow.frame.front')
        : window.JournalI18n.render('journal.window.transcripts.glow.frame.rear');
    }

    // Parse literal civil HH:MM:SS[.mmm] from opened_at (falling back to
    // segment_key HHMMSS_), never reinterpreting in browser/journal timezone.
    // Folder events have no opened_at, so theirs is segment_key plus offset_ms.
    function glowItemClock(data, atMs) {
      const offsetMs = Math.max(0, Math.round(Number(atMs) || 0));
      let baseMs = 0;
      const opened = typeof data?.glow?.opened_at === 'string' ? data.glow.opened_at : '';
      const isoMatch = /T(\d{2}):(\d{2}):(\d{2})(?:\.(\d{1,3}))?/.exec(opened);
      if (isoMatch) {
        const hh = Number(isoMatch[1]);
        const mm = Number(isoMatch[2]);
        const ss = Number(isoMatch[3]);
        const ms = isoMatch[4] ? Number(isoMatch[4].padEnd(3, '0')) : 0;
        baseMs = (((hh * 60 + mm) * 60) + ss) * 1000 + ms;
      } else {
        const key = String(data?.segment_key || selectedSegment?.key || '');
        const keyMatch = /^(\d{2})(\d{2})(\d{2})_/.exec(key);
        if (keyMatch) {
          baseMs = (((Number(keyMatch[1]) * 60 + Number(keyMatch[2])) * 60) + Number(keyMatch[3])) * 1000;
        }
      }
      const totalSec = Math.floor(((baseMs + offsetMs) % 86400000) / 1000);
      const hh = Math.floor(totalSec / 3600) % 24;
      const mm = Math.floor((totalSec % 3600) / 60);
      const ss = totalSec % 60;
      return `${String(hh).padStart(2, '0')}:${String(mm).padStart(2, '0')}:${String(ss).padStart(2, '0')}`;
    }

    function defaultTabForSegment(seg, data = null) {
      return (isGlowSegment(seg) || isGlowDetail(data)) ? 'glow' : 'transcript';
    }

    let glowExpandedBursts = new Set();
    let glowLastItemsJson = '';
    const glowPaneControllers = new WeakMap();

    const screenshotStreamKind = 'screenshots';
    const photosStreamKind = 'photos';
    const folderStreamKind = 'folder';

    // A screenshots stream, by what its label says.
    function isScreenshotsStream(stream) {
      return Boolean(stream) && window.JournalFormat.streamSays(stream).what === screenshotStreamKind;
    }

    function isFolderStream(stream) {
      return Boolean(stream) && window.JournalFormat.streamSays(stream).what === folderStreamKind;
    }

    function isFolderSegment(seg) {
      return Boolean(seg) && (isFolderStream(seg.stream) || Boolean(seg.folder) || (seg.types || []).includes('folder_activity'));
    }

    function isBlueskyStream(stream) {
      return typeof stream === 'string' && stream.startsWith('import.bluesky.');
    }

    function isSocialSegment(seg) {
      return Boolean(seg) && (Boolean(seg.social_item) || isBlueskyStream(seg.stream));
    }

    function isSocialReactionSegment(seg) {
      const k = seg && seg.social_item && seg.social_item.item_kind;
      return k === 'repost' || k === 'like';
    }

    function isPhotosLibraryStream(stream) {
      if (!stream) return false;
      if (stream === photosStreamKind) return true;
      return window.JournalFormat.streamSays(stream).what === photosStreamKind;
    }

    function photosStreamDevice(stream) {
      if (!stream || stream === photosStreamKind) return '';
      const label = humanizeStreamName(stream);
      const suffix = ' · ' + photosStreamKind;
      return label.endsWith(suffix) ? label.slice(0, -suffix.length) : '';
    }

    function photoEntryLabel(photo, seg) {
      if (photo && photo.is_screenshot) return SCREENSHOT_COPY.J1;
      const isLibrary = Boolean((photo && photo.source_kind === photosStreamKind) || isPhotosLibraryStream(seg && seg.stream));
      if (!isLibrary) return PHOTO_COPY.label;
      const device = (photo && typeof photo.device_name === 'string' && photo.device_name.trim())
        ? photo.device_name.trim()
        : photosStreamDevice(seg && seg.stream);
      return device ? `${PHOTO_COPY.label} · ${device}` : PHOTO_COPY.label;
    }

    // A photo moment: an imported image segment, library photo segment, or image-only non-folder segment.
    function isPhotoSegment(seg) {
      if (!seg || isFolderSegment(seg) || isGlowSegment(seg)) return false;
      if (seg.stream === 'import.image' || isPhotosLibraryStream(seg.stream)) return true;
      const types = Array.isArray(seg.types) ? seg.types : [];
      return types.includes('image') && !['audio', 'screen', 'markdown', 'browser'].some((kind) => types.includes(kind));
    }

    function isMomentSegment(seg) {
      return Boolean(seg) && !isFolderSegment(seg) && !isDateOnlyImport(seg)
        && (isScreenshotsStream(seg.stream) || isPhotoSegment(seg));
    }

    // The device a screenshot came from, by the name the journal already
    // shows for its stream, without the stream's own "· screenshots".
    function screenshotDevice(stream) {
      const label = humanizeStreamName(stream);
      const suffix = ' · ' + screenshotStreamKind;
      return label.endsWith(suffix) ? label.slice(0, -suffix.length) : label;
    }

    const ANALYZE_POLL_INTERVAL_MS = 3000;
    const ANALYZE_POLL_MAX_MS = 30 * 60 * 1000;

    function dataStateCopy(modality, state) {
      if (state !== 'pending' && state !== 'analyzing' && state !== 'failed') return '';
      if (modality === 'audio' || modality === 'screen' || modality === 'image') {
        return window.JournalI18n.render(`journal.window.transcripts.analysis.${state}.${modality}`);
      }
      return window.JournalI18n.render(`journal.window.transcripts.analysis.${state}.other`, [['modality', String(modality)]]);
    }

    function modalityReasonCode(source, modality) {
      const code = source?.processing_reason_code?.[modality] || source?.reason_code?.[modality];
      return typeof code === 'string' ? code : '';
    }

    function modalityStateLabel(modality, state, reason = '') {
      if (state === 'analyzing') {
        return window.JournalI18n.render('journal.window.transcripts.analysis.state.analyzing');
      }
      if (state === 'pending') {
        return window.JournalI18n.render('journal.window.transcripts.analysis.state.pending');
      }
      if (state === 'waiting_for_language') {
        return window.JournalI18n.render('journal.window.transcripts.analysis.state.waiting.language');
      }
      if (state === 'empty') {
        if (modality === 'audio' && reason === 'no_decodable_audio') {
          return window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.no.audio');
        }
        if (modality === 'screen' && reason === 'no_decodable_frames') {
          return window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.no.frames');
        }
        if (modality === 'audio') {
          return window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.no.speech');
        }
        if (modality === 'screen') {
          return window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.screen');
        }
        if (modality === 'image') {
          return window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.image');
        }
        return window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.other');
      }
      if (state === 'failed_final') {
        return reason === 'corrupt_input'
          ? window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.final')
          : window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.other');
      }
      if (state === 'failed') {
        if (modality === 'audio') {
          return window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.audio');
        }
        if (modality === 'screen') {
          return window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.screen');
        }
        return window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.other');
      }
      if (state === 'purged') {
        return window.JournalI18n.render('journal.window.transcripts.analysis.state.purged');
      }
      return '';
    }

    function segmentTimelineState(seg) {
      const dataState = seg.data_state || {};
      const types = seg.types || [];
      const findState = (target) => types.find(type => dataState[type] === target);
      const analyzingMod = findState('analyzing');
      if (analyzingMod) {
        return { kind: 'analyzing', label: modalityStateLabel(analyzingMod, 'analyzing') };
      }
      const failedFinalMod = findState('failed_final');
      if (failedFinalMod) {
        return {
          kind: 'failed',
          label: modalityStateLabel(failedFinalMod, 'failed_final', modalityReasonCode(seg, failedFinalMod)),
        };
      }
      const failedMod = findState('failed');
      if (failedMod) {
        return {
          kind: 'failed',
          label: modalityStateLabel(failedMod, 'failed', modalityReasonCode(seg, failedMod)),
        };
      }
      const pendingMod = findState('pending');
      if (pendingMod) {
        return { kind: 'pending', label: modalityStateLabel(pendingMod, 'pending') };
      }
      const waitingMod = findState('waiting_for_language');
      if (waitingMod) {
        return { kind: 'pending', label: modalityStateLabel(waitingMod, 'waiting_for_language') };
      }
      const hasAnalyzed = types.some(type => dataState[type] === 'analyzed');
      if (!hasAnalyzed) {
        const emptyMod = findState('empty');
        if (emptyMod) {
          return {
            kind: 'empty',
            label: modalityStateLabel(emptyMod, 'empty', modalityReasonCode(seg, emptyMod)),
          };
        }
        const purgedMod = findState('purged');
        if (purgedMod) {
          return { kind: 'purged', label: modalityStateLabel(purgedMod, 'purged') };
        }
      }
      if (seg.think === 'awaiting') {
        return { kind: 'awaiting', label: AWAITING_THINKING_LABEL };
      }
      return { kind: 'analyzed', label: '' };
    }

    function isSetAsideEligiblePath(rel) {
      if (typeof rel !== 'string' || !rel || rel.startsWith('/') || rel.includes('\\') || rel.includes('\0')) {
        return false;
      }
      const parts = rel.split('/');
      if (parts.length !== 4 && parts.length !== 5) return false;
      if (parts.some(part => !part || part === '.' || part === '..')) return false;
      if (parts[0] !== 'chronicle' || !/^\d{8}$/.test(parts[1])) return false;
      if (parts[2] === 'observer' || parts[2] === 'health') return false;
      const leaf = parts[parts.length - 1];
      // The lines a repair set aside are not a transcript.
      if (!leaf.endsWith('.jsonl') || leaf.includes('.wedged-')) return false;
      // audio.jsonl or screen.jsonl, alone or named for a source, a display or a segment.
      const recording = leaf.replace(/^\d{6}_\d+_(?=.)/, '');
      return recording === 'audio.jsonl'
        || recording === 'screen.jsonl'
        || recording.endsWith('_audio.jsonl')
        || recording.endsWith('_screen.jsonl')
        || leaf === 'conversation_transcript.jsonl'
        || leaf === 'imported_audio.jsonl'
        || leaf.startsWith('browser_')
        || leaf.endsWith('_desktop_activity.jsonl')
        || (leaf.startsWith('p') && leaf.length > 7 && /^\d/.test(leaf.slice(1)));
    }

    function clearDamagedNotice() {
      if (!damagedNotice) return;
      damagedNotice.innerHTML = '';
      damagedNotice.hidden = true;
      damagedNotice.classList.remove('visible');
    }

    function renderDamagedNotice(data) {
      if (!damagedNotice) return;
      const entries = Array.isArray(data?.damaged_lines)
        ? data.damaged_lines.filter(entry => entry && Number(entry.damaged) > 0)
        : [];
      if (entries.length === 0) {
        clearDamagedNotice();
        return;
      }
      damagedNotice.innerHTML = '';

      const totalDamaged = entries.reduce((sum, entry) => sum + Math.max(0, Number(entry.damaged) || 0), 0);
      const totalValid = entries.reduce((sum, entry) => sum + Math.max(0, Number(entry.valid) || 0), 0);
      const tailOnly = entries.every(entry => entry.truncated_tail === true && (Number(entry.interior) || 0) === 0);

      const eligibleEntries = entries.filter(entry => isSetAsideEligiblePath(entry.file));
      const eligiblePaths = [...new Set(eligibleEntries.map(entry => entry.file))];
      const eligibleDamaged = eligibleEntries.reduce((sum, entry) => sum + Math.max(0, Number(entry.damaged) || 0), 0);

      const head = document.createElement('div');
      head.className = 'tr-damaged-head';
      head.textContent = window.JournalI18n.render(
        'journal.window.transcripts.damaged.headline',
        transcriptCount('damaged', totalDamaged)
      );
      damagedNotice.appendChild(head);

      const body = document.createElement('p');
      body.className = 'tr-damaged-body';
      if (totalValid > 0) {
        body.textContent = window.JournalI18n.render(
          tailOnly ? 'journal.window.transcripts.damaged.body.kept.tail' : 'journal.window.transcripts.damaged.body.kept',
          [...transcriptCount('valid', totalValid), ['damaged_quantity', window.JournalI18n.cardinalQuantity(totalDamaged)]]
        );
      } else {
        body.textContent = window.JournalI18n.render(
          tailOnly ? 'journal.window.transcripts.damaged.body.none.tail' : 'journal.window.transcripts.damaged.body.none',
          [['damaged_quantity', window.JournalI18n.cardinalQuantity(totalDamaged)]]
        );
      }
      damagedNotice.appendChild(body);

      if (eligiblePaths.length > 0) {
        const actions = document.createElement('div');
        actions.className = 'tr-damaged-actions';
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'tr-damaged-set-aside';
        btn.dataset.action = 'set-aside-damaged';
        const btnCount = eligibleDamaged || totalDamaged;
        const idleLabel = window.JournalI18n.render(
          'journal.window.transcripts.damaged.set.aside.action',
          [['damaged_quantity', window.JournalI18n.cardinalQuantity(btnCount)]]
        );
        btn.textContent = idleLabel;
        btn.addEventListener('click', async () => {
          const seg = selectedSegment;
          if (!seg || !window.SolQuestion || typeof window.SolQuestion.ask !== 'function') return;
          const confirmTitle = window.JournalI18n.render(
            'journal.window.transcripts.damaged.set.aside.confirm.title',
            transcriptCount('damaged', btnCount)
          );
          const confirmBody = window.JournalI18n.render(
            'journal.window.transcripts.damaged.set.aside.confirm.body',
            [['damaged_quantity', window.JournalI18n.cardinalQuantity(btnCount)]]
          );
          const confirmAction = window.JournalI18n.render(
            'journal.window.transcripts.damaged.set.aside.confirm.action'
          );
          const approved = await window.SolQuestion.ask({
            message: `${confirmTitle}\n\n${confirmBody}`,
            action: confirmAction,
            signal: ctx.signal,
            opener: btn
          });
          if (!approved || ctx.disposed) return;
          if (!selectedSegment || selectedSegment.key !== seg.key || selectedSegment.stream !== seg.stream) return;

          btn.disabled = true;
          btn.setAttribute('aria-busy', 'true');
          btn.textContent = window.JournalI18n.render('journal.window.transcripts.damaged.set.aside.busy');
          damagedNotice.querySelectorAll('.tr-damaged-error').forEach(el => el.remove());

          const segDay = day;
          const url = segmentUrl(seg);
          const tell = async ({ state }) => {
            const refused = window.JournalI18n.render('journal.window.transcripts.damaged.set.aside.failed');
            if (!drawnAt(seg, segDay, state, btn, refused)) return;
            if (state === 'saved') {
              const fresh = await readSegment(url).catch(() => null);
              if (!stillOn(segDay) || !isOpenSegment(seg)) return;
              if (fresh) {
                rerenderSegmentAfterAnalysis(fresh, activeTab);
                return;
              }
            }
            btn.disabled = false;
            btn.removeAttribute('aria-busy');
            btn.textContent = idleLabel;
            damagedNotice.querySelectorAll('.tr-damaged-error').forEach(el => el.remove());
            const errEl = document.createElement('p');
            errEl.className = 'tr-damaged-error';
            errEl.setAttribute('role', 'alert');
            // Reading it back is its own question, with its own words.
            errEl.textContent = state === 'saved'
              ? window.JournalI18n.render('journal.window.transcripts.speech.retarget.error.refresh.failed')
              : window.SolWrites.unsettledText(state) || refused;
            actions.insertAdjacentElement('afterend', errEl);
          };
          await tell(await window.SolWrites.settle(ctx, {
            subject: `damaged lines ${url}`,
            intent: JSON.stringify(eligiblePaths),
            kind: 'set-aside',
            refused: [400, 404],
            send: () => postJson('/app/health/api/integrity/set-aside-lines', { paths: eligiblePaths }),
            check: () => readSegment(url),
            shown: (read) => Boolean(read?.data_state)
              && !(read.damaged_lines || []).some((row) => eligiblePaths.includes(row.file)),
            late: tell,
          }));
        });
        actions.appendChild(btn);
        damagedNotice.appendChild(actions);
      }

      const details = document.createElement('details');
      details.className = 'tr-damaged-details';
      const summary = document.createElement('summary');
      summary.textContent = window.JournalI18n.render('journal.window.transcripts.damaged.details.trigger');
      details.appendChild(summary);
      const list = document.createElement('ul');
      list.className = 'tr-damaged-list';
      for (const entry of entries) {
        const item = document.createElement('li');
        const entryTailOnly = entry.truncated_tail === true && (Number(entry.interior) || 0) === 0;
        const entryDamaged = Math.max(0, Number(entry.damaged) || 0);
        const entryValid = Math.max(0, Number(entry.valid) || 0);
        item.textContent = window.JournalI18n.render(
          entryTailOnly ? 'journal.window.transcripts.damaged.details.row.tail' : 'journal.window.transcripts.damaged.details.row',
          [
            ['file', String(entry.file || '')],
            ...transcriptCount('damaged', entryDamaged),
            ...transcriptCount('valid', entryValid)
          ]
        );
        list.appendChild(item);
      }
      details.appendChild(list);
      damagedNotice.appendChild(details);

      damagedNotice.hidden = false;
      damagedNotice.classList.add('visible');
    }

    function warningTimestampLabel(ts) {
      const parsed = new Date(ts);
      if (Number.isNaN(parsed.getTime())) return window.JournalI18n.render('journal.window.transcripts.warning.time.unknown');
      return relativeTime(Date.now() - parsed.getTime(), 'journal.window.home.time.ago');
    }

    function renderWarningNotice(data) {
      const count = data.warnings || 0;
      const details = Array.isArray(data.warning_details) ? data.warning_details : [];
      warningDetails.innerHTML = '';
      warningNotice.setAttribute('aria-expanded', 'false');
      warningDetails.hidden = true;
      warningCaret.textContent = '▾';
      if (count <= 0) {
        warningNotice.classList.remove('visible');
        return;
      }
      warningText.textContent = details.some(detail => detail.type === 'audio_capture')
        ? window.JournalI18n.render('journal.window.transcripts.visible.text.audio.may.be.incomplete.for.this')
        : details.some(detail => detail.type === 'audio_capture_history')
        ? window.JournalI18n.render('journal.window.transcripts.visible.text.an.earlier.audio.copy.attempt.had')
        : window.JournalI18n.render('journal.window.transcripts.warning.processing.count', transcriptCount('warnings', count));
      if (details.length === 0) {
        const item = document.createElement('li');
        item.textContent = window.JournalI18n.render('journal.window.transcripts.visible.text.warning.details.unavailable');
        warningDetails.appendChild(item);
      } else {
        for (const detail of details) {
          const item = document.createElement('li');
          const type = detail.type;
          const file = detail.file || window.JournalI18n.render('journal.window.transcripts.warning.file.unknown');
          if (type === 'audio_capture' || type === 'audio_capture_history') {
            item.textContent = window.JournalI18n.render('journal.window.transcripts.warning.audio.source', [['detail', String(detail.message || window.JournalI18n.render('journal.window.transcripts.window.explanation.audio.may.be.incomplete.for.this'))], ['source_file', String(file)]]);
          } else if (type === 'desktop_activity' && detail.message) {
            item.textContent = `${detail.message}: ${file}`;
          } else {
            item.textContent = `${type || window.JournalI18n.render('journal.window.transcripts.warning.detail.label')}: ${file} (${warningTimestampLabel(detail.ts)})`;
          }
          warningDetails.appendChild(item);
        }
      }
      warningNotice.classList.add('visible');
    }

    function toggleWarningDetails() {
      const expanded = warningNotice.getAttribute('aria-expanded') === 'true';
      warningNotice.setAttribute('aria-expanded', String(!expanded));
      warningDetails.hidden = expanded;
      warningCaret.textContent = expanded ? '▾' : '▴';
    }

    const warningSummary = warningNotice.querySelector('.tr-warning-summary');
    warningSummary.addEventListener('click', toggleWarningDetails);
    warningSummary.addEventListener('keydown', (event) => {
      if (event.key !== 'Enter' && event.key !== ' ') return;
      event.preventDefault();
      toggleWarningDetails();
    });

    // State
    let height = timeline.clientHeight;
    let ppm = height / (timelineEnd - timelineStart);
    let range = { start: 9 * 60, end: 10 * 60 };
    let drag = null;
    let allSegments = [];
    let socialDayFilter = 'all';
    let locationSegments = [];
    let locationSectionExpanded = false;
    let locationLoad = 'pending';
    let dayLoad = 'pending';
    let dayBodyWindow = null;
    let selectedSegment = null;
    let trashLink = null;
    let selectedSegmentZone = null;
    let updateNowPosition = null;
    // Today's day read again while the page is open: the one in flight, and
    // what the last answer drawn held.
    let todayRead = null;
    let drawnDayShape = '';
    let deleteModalReturnFocus = null;
    let deleteModalPrevOverflow = '';

    // Zoom state
    let zoomHeight = zoom.clientHeight;
    let zoomPpm = 0;

    // Modal state - all screen frames for navigation
    let allScreenFrames = [];
    let currentFrameIndex = -1;

    // ========================================
    // FrameCapture - Client-side thumbnail + on-demand full frame decoder
    // ========================================
    class FrameCapture {
      constructor() {
        // Map of video URL -> { video, ready, width, height, thumbs }
        this.videos = new Map();
        // Pending thumbnail promises per frame
        this.pendingThumbs = new Map();
        this.warnedUrls = new Set();
        this.unsupportedPlaceholderCanvases = new Set();
        // Map of `${videoUrl}|${frameId}` -> the frame's time in its video, in seconds
        this.frameTimes = new Map();
        this.disposed = false;
      }

      // WebKitGTK only paints a video into canvas.drawImage when the element
      // sits in the document with a non-zero in-viewport layout box. Keep it
      // invisible and out of focus, pointer, and assistive-technology trees.
      _attachVideo(video) {
        video.controls = false;
        video.tabIndex = -1;
        video.disablePictureInPicture = true;
        video.disableRemotePlayback = true;
        video.setAttribute('aria-hidden', 'true');
        Object.assign(video.style, {
          position: 'fixed',
          top: '0',
          left: '0',
          width: '1px',
          height: '1px',
          opacity: '0',
          pointerEvents: 'none',
          zIndex: '-1',
        });
        (document.body || document.documentElement).appendChild(video);
      }

      _releaseVideo(entry) {
        if (entry.released) return;
        entry.released = true;
        entry.video.remove();
        entry.video.removeAttribute('src');
        entry.video.load();
      }

      noteFrameTime(videoUrl, frameId, seconds) {
        if (!videoUrl || !frameId || !Number.isFinite(seconds) || seconds < 0) return;
        this.frameTimes.set(`${videoUrl}|${frameId}`, seconds);
      }

      // Where a frame sits in its video. Frame ids count every decoded frame, so
      // they only match seconds for a video recorded at one frame per second.
      frameSeconds(videoUrl, frameId) {
        const seconds = this.frameTimes.get(`${videoUrl}|${frameId}`);
        return seconds === undefined ? Math.max(0, frameId - 1) : seconds;
      }

      // Consume the initial presentation before any queued seek. A newly
      // registered frame callback can otherwise report an older presentation.
      loadVideo(url) {
        if (this.disposed) return Promise.reject(new Error('Video capture cancelled'));
        if (this.videos.has(url)) return this.videos.get(url).promise;
        const video = document.createElement('video');
        video.preload = 'auto';
        video.muted = true;
        video.playsInline = true;
        video.crossOrigin = 'anonymous';
        this._attachVideo(video);
        const entry = {
          url, video, ready: false, unsupported: false, errorCode: null,
          width: 0, height: 0, thumbs: new Map(), queue: Promise.resolve(),
          confirmedTime: null, confirmedTarget: null, presentedFrames: 0,
          disposed: false, released: false, cancelPending: null
        };
        this.videos.set(url, entry);
        entry.promise = this._waitForFrame(entry, null, () => { video.src = url; })
          .then(() => {
            entry.ready = true;
            entry.width = video.videoWidth;
            entry.height = video.videoHeight;
            return entry;
          }).catch((error) => {
            if (!entry.disposed && video.error?.code === MediaError.MEDIA_ERR_SRC_NOT_SUPPORTED) {
              entry.unsupported = true;
              entry.errorCode = video.error.code;
              entry.ready = true;
              this._releaseVideo(entry);
              if (!this.warnedUrls.has(url)) {
                this.warnedUrls.add(url);
                console.warn(`Video format not supported by this browser: ${url}`);
              }
              return entry;
            }
            this._retireVideo(entry);
            throw error;
          });
        return entry.promise;
      }

      async _withVideoQueue(videoUrl, task) {
        const entry = await this.loadVideo(videoUrl);
        const admitted = () => {
          if (entry.disposed) throw new Error('Video capture cancelled');
          return task();
        };
        const run = entry.queue.then(admitted, admitted);
        entry.queue = run.catch(() => {});
        return run;
      }

      _waitForFrame(entry, timestamp, start) {
        const video = entry.video;
        const initial = timestamp === null;
        if (entry.disposed) return Promise.reject(new Error('Video capture cancelled'));
        // The browser may round a requested time. Keep that request separate
        // from its confirmed readback so reopening it does not seek again.
        if (!initial && entry.confirmedTarget === timestamp && video.currentTime === entry.confirmedTime
            && !video.seeking && video.readyState >= 2) return Promise.resolve();
        entry.confirmedTime = null;
        entry.confirmedTarget = null;
        return new Promise((resolve, reject) => {
          let seekComplete = initial;
          let presented = typeof video.requestVideoFrameCallback !== 'function';
          let callbackId = null;
          let settled = false;
          const baseline = entry.presentedFrames;
          const cleanup = () => {
            clearTimeout(timer);
            for (const name of ['loadedmetadata', 'loadeddata']) video.removeEventListener(name, check);
            video.removeEventListener('seeked', onSeeked);
            video.removeEventListener('error', onError);
            if (callbackId !== null) video.cancelVideoFrameCallback(callbackId);
            entry.cancelPending = null;
          };
          const finish = (error) => {
            if (settled) return;
            settled = true;
            cleanup();
            if (error) {
              // A late presentation from a failed seek must never satisfy the
              // next request. Retire this decoder, including its queued work.
              if (!initial) this._retireVideo(entry);
              reject(error);
            } else {
              entry.confirmedTime = video.currentTime;
              entry.confirmedTarget = initial ? video.currentTime : timestamp;
              resolve();
            }
          };
          const check = () => {
            if (seekComplete && presented && video.readyState >= 2 && !video.seeking) finish();
          };
          const onSeeked = () => { seekComplete = true; check(); };
          const onError = () => finish(new Error('Video frame could not be decoded'));
          const onFrame = (_now, metadata) => {
            callbackId = null;
            if (settled) return;
            if (metadata.presentedFrames > baseline) {
              entry.presentedFrames = metadata.presentedFrames;
              presented = true;
              check();
            } else callbackId = video.requestVideoFrameCallback(onFrame);
          };
          const timer = setTimeout(() => finish(new Error('Video frame timed out')), 30000);
          entry.cancelPending = () => finish(new Error('Video capture cancelled'));
          for (const name of ['loadedmetadata', 'loadeddata']) video.addEventListener(name, check);
          video.addEventListener('seeked', onSeeked);
          video.addEventListener('error', onError);
          if (!presented) callbackId = video.requestVideoFrameCallback(onFrame);
          try {
            if (initial) start();
            else video.currentTime = timestamp;
            check();
          } catch (error) { finish(error); }
        });
      }

      async captureThumbnail(videoUrl, frameId, width, height) {
        const entry = await this.loadVideo(videoUrl);
        if (entry.unsupported) return null;
        const cacheKey = `${videoUrl}|${frameId}`;

        if (entry.thumbs.has(frameId)) {
          return entry.thumbs.get(frameId);
        }

        if (this.pendingThumbs.has(cacheKey)) {
          return this.pendingThumbs.get(cacheKey);
        }

        const pending = this._withVideoQueue(videoUrl, async () => {
          const video = entry.video;
          const timestamp = this.frameSeconds(videoUrl, frameId);
          await this._waitForFrame(entry, timestamp);
          if (entry.disposed) throw new Error('Video capture cancelled');

          const canvas = this._snapshot(video, width, height);
          entry.thumbs.set(frameId, canvas);
          return canvas;
        });

        this.pendingThumbs.set(cacheKey, pending);
        try {
          return await pending;
        } finally {
          if (this.pendingThumbs.get(cacheKey) === pending) this.pendingThumbs.delete(cacheKey);
        }
      }

      async captureFullFrame(videoUrl, frameId) {
        const entry = await this.loadVideo(videoUrl);
        if (entry.unsupported) return null;
        return this._withVideoQueue(videoUrl, async () => {
          const video = entry.video;
          const timestamp = this.frameSeconds(videoUrl, frameId);
          await this._waitForFrame(entry, timestamp);
          if (entry.disposed) throw new Error('Video capture cancelled');
          return this._snapshot(video);
        });
      }

      _snapshot(video, width, height) {
        // Draw only after frame readiness; seeked alone can still expose old
        // pixels on Android, and createImageBitmap can retain an older image.
        const canvas = document.createElement('canvas');
        canvas.width = width || video.videoWidth;
        canvas.height = height || video.videoHeight;
        const ctx = canvas.getContext('2d');
        ctx.imageSmoothingQuality = 'high';
        ctx.drawImage(video, 0, 0, canvas.width, canvas.height);
        return canvas;
      }

      async prefetchThumbnails(videoUrl, frameIds, onProgress = null, signal = null) {
        if (!frameIds || frameIds.length === 0) return null;

        const sorted = [...new Set(frameIds)].sort((a, b) => a - b);
        for (let i = 0; i < sorted.length; i += 1) {
          if (signal?.aborted) return this.videos.get(videoUrl);
          const frameId = sorted[i];
          await this.captureThumbnail(videoUrl, frameId, 120, 68);
          if (onProgress) onProgress(i + 1, sorted.length);
        }

        return this.videos.get(videoUrl);
      }

      _retireVideo(entry) {
        if (entry.disposed) return;
        entry.disposed = true;
        entry.cancelPending?.();
        entry.thumbs.clear();
        if (this.videos.get(entry.url) === entry) this.videos.delete(entry.url);
        this._releaseVideo(entry);
      }

      // Clear all loaded videos and cached thumbnails
      clear() {
        for (const canvas of [...this.unsupportedPlaceholderCanvases]) {
          this._clearUnsupportedPlaceholder(canvas);
        }
        for (const entry of this.videos.values()) {
          this._retireVideo(entry);
        }
        this.videos.clear();
        this.pendingThumbs.clear();
        this.warnedUrls.clear();
        this.frameTimes.clear();
      }

      dispose() {
        this.disposed = true;
        this.clear();
      }

      _drawUnsupportedPlaceholder(canvas, width, height, errorCode = null) {
        canvas.width = width;
        canvas.height = height;

        const ctx = canvas.getContext('2d');
        ctx.fillStyle = getComputedStyle(canvas).getPropertyValue('--cream-bright').trim() || '#FEFCF8';
        ctx.fillRect(0, 0, width, height);

        canvas.__unsupportedPlaceholderState = { errorCode };
        if (!canvas.__unsupportedPlaceholderRedraw) {
          const media = matchMedia('(prefers-color-scheme: dark)');
          const listener = () => {
            const state = canvas.__unsupportedPlaceholderState;
            if (!state) return;
            if (!canvas.isConnected) {
              this._clearUnsupportedPlaceholder(canvas);
              return;
            }
            this._drawUnsupportedPlaceholder(canvas, canvas.width, canvas.height, state.errorCode);
          };
          canvas.__unsupportedPlaceholderRedraw = { media, listener };
          ctx.on(media, 'change', listener);
          this.unsupportedPlaceholderCanvases.add(canvas);
        }

        const minDim = Math.min(width, height);
        const iconWidth = minDim * 0.42;
        const iconHeight = iconWidth * 0.68;
        const radius = Math.max(4, iconWidth * 0.08);
        const strokeWidth = Math.max(2, minDim * 0.03);
        const standHeight = Math.max(6, iconHeight * 0.22);
        const textSize = Math.max(10, Math.min(height > 120 ? 24 : 14, width / (height > 120 ? 9 : 12)));
        const gap = Math.max(10, height * 0.06);
        const totalHeight = iconHeight + standHeight + gap + textSize;
        const iconX = (width - iconWidth) / 2;
        const iconY = Math.max(height * 0.14, (height - totalHeight) / 2);

        ctx.strokeStyle = getComputedStyle(canvas).getPropertyValue('--ink-faint').trim() || '#6E6453';
        ctx.lineWidth = strokeWidth;
        ctx.lineCap = 'round';
        ctx.lineJoin = 'round';

        ctx.beginPath();
        ctx.moveTo(iconX + radius, iconY);
        ctx.lineTo(iconX + iconWidth - radius, iconY);
        ctx.quadraticCurveTo(iconX + iconWidth, iconY, iconX + iconWidth, iconY + radius);
        ctx.lineTo(iconX + iconWidth, iconY + iconHeight - radius);
        ctx.quadraticCurveTo(iconX + iconWidth, iconY + iconHeight, iconX + iconWidth - radius, iconY + iconHeight);
        ctx.lineTo(iconX + radius, iconY + iconHeight);
        ctx.quadraticCurveTo(iconX, iconY + iconHeight, iconX, iconY + iconHeight - radius);
        ctx.lineTo(iconX, iconY + radius);
        ctx.quadraticCurveTo(iconX, iconY, iconX + radius, iconY);
        ctx.stroke();

        const standY = iconY + iconHeight + standHeight * 0.45;
        const standWidth = iconWidth * 0.28;
        ctx.beginPath();
        ctx.moveTo(width / 2, iconY + iconHeight);
        ctx.lineTo(width / 2, standY);
        ctx.moveTo(width / 2 - standWidth / 2, standY);
        ctx.lineTo(width / 2 + standWidth / 2, standY);
        ctx.stroke();

        ctx.beginPath();
        ctx.moveTo(iconX + iconWidth * 0.18, iconY + iconHeight * 0.2);
        ctx.lineTo(iconX + iconWidth * 0.82, iconY + iconHeight * 0.84);
        ctx.stroke();

        ctx.fillStyle = getComputedStyle(canvas).getPropertyValue('--ink-soft').trim() || '#5B5246';
        ctx.font = `${textSize}px sans-serif`;
        ctx.textAlign = 'center';
        ctx.textBaseline = 'top';
        ctx.fillText(window.JournalI18n.render('journal.window.transcripts.media.audio.format.unsupported'), width / 2, standY + gap * 0.55);
        if (errorCode !== null) {
          ctx.font = '10px ui-monospace, SFMono-Regular, Menlo, monospace';
          ctx.fillText(
            window.JournalI18n.render('journal.window.transcripts.media.video.error.code', [['code', String(errorCode)]]),
            width / 2,
            standY + gap * 0.55 + textSize + 2
          );
        }

        canvas.classList.remove('loading');
      }

      _clearUnsupportedPlaceholder(canvas) {
        const redraw = canvas.__unsupportedPlaceholderRedraw;
        if (redraw) redraw.media.removeEventListener('change', redraw.listener);
        this.unsupportedPlaceholderCanvases.delete(canvas);
        delete canvas.__unsupportedPlaceholderRedraw;
        delete canvas.__unsupportedPlaceholderState;
      }

      // Draw thumbnail to canvas (no overlays - those are only for full frame view)
      async drawThumbnail(canvas, videoUrl, frameId, options = {}) {
        const { width, height } = options;

        try {
          const thumb = await this.captureThumbnail(videoUrl, frameId, width, height);
          if (!thumb) {
            this._drawUnsupportedPlaceholder(
              canvas,
              width || 120,
              height || 68,
              this.videos.get(videoUrl)?.errorCode ?? null
            );
            return false;
          }

          canvas.width = width || thumb.width;
          canvas.height = height || thumb.height;

          this._clearUnsupportedPlaceholder(canvas);
          const ctx = canvas.getContext('2d');
          ctx.drawImage(thumb, 0, 0, canvas.width, canvas.height);

          canvas.classList.remove('loading');
          return true;
        } catch (err) {
          canvas.classList.remove('loading');
          console.warn('Thumbnail draw failed:', err);
          return false;
        }
      }

      // Draw full-resolution frame to canvas (no caching)
      async drawFull(canvas, videoUrl, frameId, options = {}) {
        const { boxCoords, participants, objects } = options;
        let frame;

        try {
          frame = await this.captureFullFrame(videoUrl, frameId);
          if (!frame) {
            this._drawUnsupportedPlaceholder(
              canvas,
              640,
              360,
              this.videos.get(videoUrl)?.errorCode ?? null
            );
            return false;
          }

          canvas.width = frame.width;
          canvas.height = frame.height;

          this._clearUnsupportedPlaceholder(canvas);
          const ctx = canvas.getContext('2d');
          ctx.drawImage(frame, 0, 0, canvas.width, canvas.height);

          this._applyOverlays(ctx, canvas, frame.width, frame.height, { boxCoords, participants, objects });

          canvas.classList.remove('loading');
          return true;
        } catch (err) {
          canvas.classList.remove('loading');
          console.warn('Full frame draw failed:', err);
          return false;
        } finally {
          // This full-size snapshot is temporary; only thumbnails are cached.
          if (frame) { frame.width = 0; frame.height = 0; }
        }
      }

      // Draw a still photo with its overlays; used when there are boxes to show.
      async drawStill(canvas, imageUrl, options = {}) {
        try {
          const img = new Image();
          img.src = imageUrl;
          await img.decode();
          canvas.width = img.naturalWidth;
          canvas.height = img.naturalHeight;
          const ctx = canvas.getContext('2d');
          ctx.drawImage(img, 0, 0);
          this._applyOverlays(ctx, canvas, img.naturalWidth, img.naturalHeight, options);
          canvas.classList.remove('loading');
          return true;
        } catch (err) {
          canvas.classList.remove('loading');
          console.warn('Still draw failed:', err);
          return false;
        }
      }

      _applyOverlays(ctx, canvas, sourceWidth, sourceHeight, options = {}) {
        const { boxCoords, participants, objects } = options;
        const scaleX = canvas.width / sourceWidth;
        const scaleY = canvas.height / sourceHeight;

        // Detected objects: boxes are in the detector's image pixels, which can
        // differ from the decoded frame's size. When the shapes disagree (a photo
        // the browser rotated from its orientation tag), the boxes would land in
        // the wrong place, so none are drawn. Neutral ink, not a hue.
        const items = objects?.items || [];
        const detectorWidth = objects?.image?.width || sourceWidth;
        const detectorHeight = objects?.image?.height || sourceHeight;
        const sameShape = Math.abs(detectorWidth / detectorHeight - canvas.width / canvas.height)
          <= 0.02 * (canvas.width / canvas.height);
        if (items.length > 0 && sameShape) {
          const objectScaleX = canvas.width / detectorWidth;
          const objectScaleY = canvas.height / detectorHeight;
          const ink = '#6E6453';
          ctx.font = '12px system-ui, sans-serif';
          for (const item of items) {
            const [xMin, yMin, xMax, yMax] = item.bbox || [];
            if (![xMin, yMin, xMax, yMax].every(Number.isFinite)) continue;
            const x = xMin * objectScaleX;
            const y = yMin * objectScaleY;
            ctx.strokeStyle = ink;
            ctx.lineWidth = 2;
            ctx.strokeRect(x, y, (xMax - xMin) * objectScaleX, (yMax - yMin) * objectScaleY);
            const label = String(item.label || '');
            const textWidth = ctx.measureText(label).width;
            const labelTop = Math.max(0, y - 18);
            ctx.fillStyle = ink;
            ctx.fillRect(x, labelTop, textWidth + 8, 18);
            ctx.fillStyle = '#fff';
            ctx.fillText(label, x + 4, labelTop + 13);
          }
        }

        if (boxCoords && boxCoords.length === 4) {
          const [xMin, yMin, xMax, yMax] = boxCoords;
          ctx.strokeStyle = '#ef4444';
          ctx.lineWidth = 3;
          ctx.strokeRect(
            xMin * scaleX,
            yMin * scaleY,
            (xMax - xMin) * scaleX,
            (yMax - yMin) * scaleY
          );
        }

        if (participants && participants.length > 0) {
          for (const p of participants) {
            const x = (p.left / 100) * canvas.width;
            const y = (p.top / 100) * canvas.height;
            const w = (p.width / 100) * canvas.width;
            const h = (p.height / 100) * canvas.height;

            const colors = {
              speaking: '#fbbf24',
              active: '#4ade80',
              muted: '#f87171',
              presenting: '#6E6453', /* --ink-faint (G1-110): neutral, not a hue, per the no-hue-for-informational rule */
              unknown: '#9ca3af'
            };
            ctx.strokeStyle = colors[p.status] || colors.unknown;
            ctx.lineWidth = 2;
            ctx.setLineDash([5, 5]);
            ctx.strokeRect(x, y, w, h);
            ctx.setLineDash([]);

            const labelY = y + h + 16;
            ctx.font = '11px system-ui, sans-serif';
            const textWidth = ctx.measureText(p.name).width;
            ctx.fillStyle = colors[p.status] || colors.unknown;
            ctx.fillRect(x, y + h + 2, textWidth + 8, 16);

            ctx.fillStyle = '#000';
            ctx.fillText(p.name, x + 4, labelY - 3);
          }
        }
      }
    }

    // Global frame capture instance
    let frameCapture = new FrameCapture();
    let closeOpenImageModal = null;
    let viewerSegments = null;

    // Utilities
    const y = (m) => (m - timelineStart) * ppm;
    const mFromY = (py) => Math.max(timelineStart, Math.min(timelineEnd, Math.round(py / ppm) + timelineStart));
    const snap = (m) => Math.round(m / STEP) * STEP;
    const hhmm = (m) => String(Math.floor(m / 60)).padStart(2, '0') + ':' + String(m % 60).padStart(2, '0');
    // The day axis can run to minute 1440, which is the end of the day rather
    // than a 24th hour. "24:00" is not a clock time anyone reads, so name it --
    // and one instant carries one name, so minute 0 is the same midnight and
    // reads the same at both ends. S-12.
    const clockLabel = (m) => (m % 1440 === 0 ? window.JournalI18n.render('journal.window.transcripts.timeline.midnight') : readerClock(hhmm(m)));

    // The page keeps every time as a 24-hour one, for its addresses, keys and
    // matching. This says one the way the reader's own clock does. Anything
    // that isn't a time of day is said as it is.
    function readerClock(value) {
      const text = String(value ?? '');
      const [, hour, minute, second] = /^(\d{2}):(\d{2})(?::(\d{2})(?:\.\d+)?)?$/.exec(text) || [];
      if (hour === '24' && minute === '00') return clockLabel(1440);
      return hour === undefined ? text
        : window.JournalFormat.segmentTimeOfDay(hour + minute + (second || '00'), { omitMissing: true, seconds: Boolean(second) }) ?? text;
    }
    const readerSpan = (start, end) => window.JournalFormat.clockSpan(readerClock(start), readerClock(end));

    // A time where there is little room: `7p` or `7:15p` on a 12-hour clock. A
    // 24-hour clock has nothing to shorten and keeps `whole`.
    function shortClock(m, whole = readerClock(hhmm(m % 1440))) {
      const parts = new Intl.DateTimeFormat(window.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' })
        .formatToParts(new Date(2000, 0, 1, Math.floor(m / 60) % 24, m % 60));
      const part = type => parts.find(p => p.type === type)?.value || '';
      if (!/^[ap]/i.test(part('dayPeriod'))) return whole;
      return part('hour') + (m % 60 ? ':' + part('minute') : '') + part('dayPeriod')[0].toLowerCase();
    }
    const railLabel = (m) => (m % 1440 === 0 ? clockLabel(m) : shortClock(m));

    // Zoom utilities - map minutes to pixels within the zoomed range
    const zoomY = (m) => (m - range.start) * zoomPpm;

    function parseTime(timeStr) {
      if (!timeStr) return 0;
      const [hh, mm] = timeStr.split(':').map(Number);
      return hh * 60 + mm;
    }

    function dayParts() {
      return {
        year: Number(day.slice(0, 4)),
        month: Number(day.slice(4, 6)) - 1,
        date: Number(day.slice(6, 8))
      };
    }

    function minuteForIso(value, offsetSeconds = null) {
      let origin;
      if (typeof offsetSeconds === 'number') {
        const parts = dayParts();
        origin = Date.UTC(parts.year, parts.month, parts.date, 0, 0, 0) - offsetSeconds * 1000;
      } else if (window.JournalClock) {
        origin = window.JournalClock.dayStart(day);
      } else {
        const parts = dayParts();
        origin = new Date(parts.year, parts.month, parts.date, 0, 0, 0, 0).getTime();
      }
      const moment = new Date(value);
      return Math.round((moment.getTime() - origin) / 60000);
    }

    function bodyWindowUrl(fromIso, toIso) {
      const params = new URLSearchParams({ from: fromIso, to: toIso });
      return `/app/body/api/window?${params.toString()}`;
    }

    async function fetchBodyWindow(fromIso, toIso, signal = null) {
      const response = await dayFetch(bodyWindowUrl(fromIso, toIso), { signal });
      if (!response.ok) {
        throw new Error('body window failed: ' + response.status);
      }
      return response.json();
    }

    function fetchDayBodyWindow(signal = null) {
      let windowSpan;
      if (window.JournalClock) {
        windowSpan = window.JournalClock.span(day, 0, 1440, null);
      } else {
        const parts = dayParts();
        windowSpan = {
          fromMs: new Date(parts.year, parts.month, parts.date, 0, 0, 0, 0).getTime(),
          toMs: new Date(parts.year, parts.month, parts.date + 1, 0, 0, 0, 0).getTime(),
        };
      }
      return forTheDay(fetchBodyWindow(
        new Date(windowSpan.fromMs).toISOString(),
        new Date(windowSpan.toMs).toISOString(),
        signal
      ));
    }

    // `captureZone` is the segment's own, from its response: the segment's
    // times are that device's clock, so its body readings are fetched there.
    function fetchSegmentBodyWindow(seg, signal = null, captureZone = null) {
      if (!seg || !seg.start || !seg.end) {
        return Promise.resolve({ has_data: false });
      }
      const startMin = parseTime(seg.start);
      const endMin = parseTime(seg.end);
      const offset = typeof captureZone?.utc_offset_seconds === 'number'
        ? captureZone.utc_offset_seconds
        : null;
      let windowSpan;
      if (window.JournalClock) {
        windowSpan = window.JournalClock.span(day, startMin, endMin, offset);
      } else {
        const parts = dayParts();
        windowSpan = {
          fromMs: new Date(parts.year, parts.month, parts.date, 0, startMin, 0, 0).getTime(),
          toMs: new Date(parts.year, parts.month, parts.date, 0, endMin, 0, 0).getTime(),
        };
      }
      if (!Number.isFinite(windowSpan.fromMs) || !Number.isFinite(windowSpan.toMs)) {
        return Promise.resolve({ has_data: false });
      }
      // Point-in-time segments (such as synced photos) have identical start
      // and end minutes; query the 1-minute span covering that instant instead
      // of sending an empty window that /app/body/api/window rejects with 400.
      const toMs = windowSpan.toMs <= windowSpan.fromMs
        ? windowSpan.fromMs + 60_000
        : windowSpan.toMs;
      return fetchBodyWindow(
        new Date(windowSpan.fromMs).toISOString(),
        new Date(toMs).toISOString(),
        signal
      );
    }

    function isBodySummarySegment(seg = selectedSegment) {
      return seg?.stream === 'import.apple_health';
    }

    // The panel states counts, never a value: what the window holds, by kind.
    function bodyWindowParts(payload, limit = 4) {
      if (!payload || !payload.has_data) return [];
      const parts = (payload.signals || [])
        .filter(signal => signal.label && signal.count_label)
        .map(signal => `${signal.label} · ${signal.count_label}`);
      return parts.slice(0, limit);
    }

    function bodyHourSummary(hour) {
      const summary = (hour?.summary || []).filter(Boolean);
      if (summary.length) return summary.slice(0, 3).join(' · ');
      if (hour?.has_data && hour?.entry_total_label) return window.JournalI18n.render('journal.window.transcripts.body.entries.held', transcriptCount('entries', Number(hour.entry_total), String(hour.entry_total_label)));
      return '';
    }

    function bodyHourLevel(hour, maxEntries) {
      if (!hour?.has_data) return 0;
      const count = Number(hour.entry_total || 0);
      if (!maxEntries || count <= 0) return 1;
      const ratio = Math.log1p(count) / Math.log1p(maxEntries);
      return Math.max(1, Math.min(4, Math.ceil(ratio * 4)));
    }

    function renderBodyHourList(payload, limit = 12) {
      const hours = (payload?.hourly || []).filter(hour => hour.has_data);
      if (!hours.length) return '';
      const visible = hours.slice(0, limit);
      const more = hours.length > visible.length
        ? `<li><time></time><span>${window.JournalI18n.renderHtml('journal.window.transcripts.body.hours.remaining', transcriptCount('hours', hours.length - visible.length))}</span></li>`
        : '';
      return '<ul class="tr-body-hour-list">'
        + visible.map(hour => {
          const summary = bodyHourSummary(hour) || window.JournalI18n.render('journal.window.transcripts.visible.text.body.data.present');
          return `<li><time>${escapeHtml(hour.label || '')}</time><span>${escapeHtml(summary)}</span></li>`;
        }).join('\n')
        + more
        + '</ul>';
    }

    // Span gates for the day-rhythm block: the hourly strip only reads at day
    // scale, and hourly rows only add information beyond the brief when the
    // window would produce at least two rows.
    const BODY_RHYTHM_STRIP_MIN_HOURS = 6;
    const BODY_HOURLY_ROWS_MIN_HOURS = 1;

    function bodyWindowSpanHours(payload) {
      const start = Date.parse(payload?.from || '');
      const end = Date.parse(payload?.to || '');
      if (!Number.isFinite(start) || !Number.isFinite(end) || end <= start) return 0;
      return (end - start) / 3600000;
    }

    function renderBodyRhythm(payload, options = {}) {
      const hours = payload?.hourly || [];
      if (!hours.length) return '';
      const spanHours = bodyWindowSpanHours(payload);
      const showStrip = spanHours >= BODY_RHYTHM_STRIP_MIN_HOURS;
      const showRows = Boolean(options.rows) && spanHours > BODY_HOURLY_ROWS_MIN_HOURS;
      if (!showStrip && !showRows) return '';
      let grid = '';
      if (showStrip) {
        const maxEntries = hours.reduce((max, hour) => Math.max(max, Number(hour.entry_total || 0)), 0);
        const cells = hours.map((hour, index) => {
          const summary = bodyHourSummary(hour);
          const level = bodyHourLevel(hour, maxEntries);
          const classes = ['tr-body-hour', `tr-body-hour-level-${level}`];
          if (!hour.has_data) classes.push('tr-body-hour-empty');
          const hourLabel = index % 6 === 0
            ? `<span class="tr-body-hour-label">${escapeHtml(hour.label || '')}</span>`
            : '';
          const hourLabelText = hour.range_label || hour.label || window.JournalI18n.render('journal.window.transcripts.body.hour');
          const title = summary
            ? window.JournalI18n.render('journal.window.transcripts.body.hour.with.data', [['hour', hourLabelText], ['summary', summary]])
            : window.JournalI18n.render('journal.window.transcripts.body.hour.without.data', [['hour', hourLabelText]]);
          const actionAttrs = hour.has_data
            ? ` data-action="open-body-hour" data-from="${escapeHtml(hour.start || '')}" data-to="${escapeHtml(hour.end || '')}" data-range="${escapeHtml(hour.range_label || '')}"`
            : ' disabled';
          return `<button type="button" class="${classes.join(' ')}" title="${escapeHtml(title)}" aria-label="${escapeHtml(title)}"${actionAttrs}>${hourLabel}</button>`;
        }).join('\n');
        grid = `<div class="tr-body-rhythm-grid">${cells}</div>`;
      }
      const rows = showRows ? renderBodyHourList(payload, options.limit || 12) : '';
      const heading = options.title === false
        ? ''
        : `<div class="tr-body-rhythm-title">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.day.rhythm')}</div>`;
      return '<div class="tr-body-rhythm">'
        + heading
        + grid
        + rows
        + '</div>';
    }

    function renderBodyPanelSection(title, innerHtml) {
      if (!innerHtml) return '';
      return `<section class="tr-body-panel-section"><h4>${escapeHtml(title)}</h4>\n${innerHtml}\n</section>`;
    }

    // "1,234" -> "1,234 entries"; a count_label that already carries a noun
    // (e.g. "3 readings") passes through untouched. Never a bare number.
    function bodyCountText(item) {
      const label = String(item?.count_label ?? item?.count ?? '').trim();
      if (!label) return '';
      if (!/^[\p{Nd}\p{Zs}\p{P}]+$/u.test(label)) return label;
      return window.JournalI18n.render('journal.window.transcripts.body.entry.count', transcriptCount('entries', Number(item?.count), label));
    }

    function renderBodyPanelFooter() {
      return '<div class="tr-body-context-actions">'
        + `<a class="tr-body-link" href="/app/body/${day}">${window.JournalI18n.renderHtml('journal.window.transcripts.link.label.open.full.body.day')}</a>`
        + '</div>';
    }

    // Opening the docked panel moves focus to its close button, once: what it
    // was asked for can arrive later, and focus stays where the owner has it by
    // then. Closing returns focus to what was pressed, given by the press,
    // because a tap doesn't focus a button in every browser.
    let bodyPanelTrigger = null;
    let bodyPanelRead = null;
    function stopBodyPanelRead() {
      bodyPanelRead?.abort();
      bodyPanelRead = null;
    }
    ctx.onDispose(stopBodyPanelRead);

    function openBodyPanelSurface(pressed) {
      // What was pressed inside the panel goes with what it replaces.
      if (!bodyPanel.contains(pressed)) bodyPanelTrigger = pressed;
      bodyPanel.classList.add('visible');
      bodyPanel.inert = false;
      bodyPanelClose.focus();
    }

    function renderBodyPanel(payload, title, rangeLabel) {
      bodyPanelTitle.textContent = title || window.JournalI18n.render('journal.window.transcripts.visible.text.body.context');
      bodyPanelRange.textContent = rangeLabel || '';

      if (!payload || !payload.has_data) {
        bodyPanelBody.innerHTML = `<p>${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.no.body.context.in.this.window')}</p>`
          + renderBodyPanelFooter();
        return;
      }

      const briefRows = bodyWindowParts(payload, 10)
        .map(row => `<li>${escapeHtml(row)}</li>`)
        .join('\n');
      const briefExtra = (payload.signals || []).length - 10;
      const briefOverflow = briefExtra > 0
        ? `<li class="tr-body-panel-more"><a href="/app/body/${day}">${window.JournalI18n.renderHtml('journal.window.transcripts.body.panel.more.count', [['quantity', window.JournalI18n.cardinalQuantity(briefExtra)], ['count', String(briefExtra)]])}</a></li>`
        : '';
      const sources = (payload.sources?.chips || [])
        .map(source => `<span class="tr-signal-chip">${escapeHtml(source.name)} · ${escapeHtml(bodyCountText(source))}</span>`)
        .join('\n');
      const events = (payload.events || [])
        .map(event => `<li>${escapeHtml(event.label)} · ${escapeHtml(window.JournalFormat.clockSpan(event.start_label, event.end_label))}</li>`)
        .join('\n');
      const rhythm = renderBodyRhythm(payload, { rows: true, limit: 24, title: false });

      bodyPanelBody.innerHTML = ''
        + renderBodyPanelSection(window.JournalI18n.render('journal.window.transcripts.body.section.brief'), `<ul class="tr-body-panel-list">${briefRows || `<li>${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.body.data.present')}</li>`}${briefOverflow}</ul>`)
        + renderBodyPanelSection(window.JournalI18n.render('journal.window.transcripts.visible.text.day.rhythm'), rhythm)
        + renderBodyPanelSection(window.JournalI18n.render('journal.window.transcripts.body.section.events'), events ? `<ul class="tr-body-panel-list">${events}</ul>` : '')
        + renderBodyPanelSection(window.JournalI18n.render('journal.window.transcripts.body.section.sources'), sources ? `<div class="tr-body-chip-row">${sources}</div>` : '')
        + renderBodyPanelFooter();
      attachBodyWindowButtons(bodyPanelBody);
    }

    function closeBodyPanel() {
      stopBodyPanelRead();
      bodyPanel.classList.remove('visible');
      bodyPanel.inert = true;
      if (bodyPanelTrigger && document.contains(bodyPanelTrigger)) {
        bodyPanelTrigger.focus();
      }
      bodyPanelTrigger = null;
      settleDay();
    }

    // The page goes on beside the open panel, so the keyboard also reaches what
    // the panel covers. There it gives way, and focus stays where it went.
    function giveWayToFocus() {
      const at = document.activeElement;
      if (!bodyPanel.classList.contains('visible') || !at || bodyPanel.contains(at) || !at.matches(':focus-visible')) return;
      const { left, right, top, bottom } = at.getBoundingClientRect();
      const covered = [left + 1, (left + right) / 2, right - 1].some(x => [top + 1, (top + bottom) / 2, bottom - 1]
        .some(y => bodyPanel.contains(document.elementFromPoint(x, y))));
      if (!covered) return;
      bodyPanelTrigger = null;
      closeBodyPanel();
    }
    ctx.on(document, 'focusin', () => requestAnimationFrame(giveWayToFocus));
    // Focus can be there before the panel is, as it slides in or gets wider.
    bodyPanel.addEventListener('transitionend', giveWayToFocus);
    // As the window changes, things can still stand where they were for a moment.
    let resized = 0;
    ctx.on(window, 'resize', () => {
      clearTimeout(resized);
      resized = setTimeout(giveWayToFocus, 150);
    });

    bodyPanelClose.addEventListener('click', closeBodyPanel);
    bodyPanelClose.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); closeBodyPanel(); }
    });

    function openBodyWindow(payload, title, rangeLabel, pressed) {
      stopBodyPanelRead();
      openBodyPanelSurface(pressed);
      renderBodyPanel(payload, title, rangeLabel);
    }

    async function openBodyWindowFromIso(fromIso, toIso, title, rangeLabel, pressed) {
      stopBodyPanelRead();
      const request = new AbortController();
      bodyPanelRead = request;
      openBodyPanelSurface(pressed);
      bodyPanelTitle.textContent = title || window.JournalI18n.render('journal.window.transcripts.visible.text.body.context');
      bodyPanelRange.textContent = rangeLabel || '';
      bodyPanelBody.innerHTML = window.SurfaceState.loading({ text: window.JournalI18n.render('journal.window.transcripts.text.loading.body.context'), busy: false });
      try {
        const payload = await fetchBodyWindow(fromIso, toIso, request.signal);
        if (request !== bodyPanelRead) return;
        renderBodyPanel(payload, title, rangeLabel);
      } catch (_) {
        if (request !== bodyPanelRead) return;
        bodyPanelBody.innerHTML = window.SurfaceState.error({
          heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.couldn.t.load.body.context'),
          desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.try.again.in.a.moment')
        });
      }
    }

    // Sleep/workout event counts ("1 sleep session") for windows whose
    // compact summary is empty but which still hold body events.
    function bodyEventParts(payload) {
      const events = payload?.events || [];
      const counts = { sleep: 0, workout: 0 };
      events.forEach(event => {
        if (event.kind === 'sleep') counts.sleep += 1;
        else if (event.kind === 'workout') counts.workout += 1;
      });
      const parts = [];
      if (counts.sleep) {
        parts.push(window.JournalI18n.render('journal.window.transcripts.body.sleep.count', transcriptCount('sessions', counts.sleep)));
      }
      if (counts.workout) {
        parts.push(window.JournalI18n.render('journal.window.transcripts.body.workout.count', transcriptCount('workouts', counts.workout)));
      }
      return parts;
    }

    function renderBodyStrip(payload) {
      let parts = bodyWindowParts(payload, 4);
      if (parts.length === 0 && payload?.has_data) {
        parts = bodyEventParts(payload).slice(0, 4);
      }
      if (parts.length === 0) return '';
      return '<div class="tr-body-strip">'
        + `<span class="tr-body-strip-label">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.body.context')}</span>`
        + '\n'
        + parts.map(part => `<span>${escapeHtml(part)}</span>`).join('<span class="tr-body-strip-separator" aria-hidden="true"> · </span>')
        + '\n'
        + `<button type="button" class="tr-body-strip-button" data-action="open-body-window">${window.JournalI18n.renderHtml('journal.window.transcripts.button.label.open.details')}</button>`
        + '</div>';
    }

    // The owner hid this day's body data: the card says so, and keeps only the
    // way to the Body page, where its unhide is.
    const BODY_HIDDEN_COPY = { hidden: window.JournalI18n.render('journal.window.transcripts.body.hidden.copy.hidden.you.hid.this.day.s.body') };

    function renderBodyContextCard(data) {
      const payload = data.body_window;
      if (payload && payload.hidden === true) {
        return '<div class="tr-body-context-card">'
          + `<h3>${window.JournalI18n.renderHtml('journal.window.transcripts.section.heading.body.context')}</h3>`
          + '\n'
          + `<p data-copy-key="body-hidden">${escapeHtml(BODY_HIDDEN_COPY.hidden)}</p>`
          + '\n'
          + '<div class="tr-body-context-actions">'
          + `<a class="tr-body-link" href="/app/body/${day}">${window.JournalI18n.renderHtml('journal.window.transcripts.link.label.open.full.body.day')}</a>`
          + '</div>'
          + '</div>';
      }
      const parts = bodyWindowParts(payload, 6);
      let summary = window.JournalI18n.render('journal.window.transcripts.window.explanation.body.context.unavailable.for.this.day');
      if (payload) {
        summary = payload.has_data
          ? window.JournalI18n.render('journal.window.transcripts.window.explanation.body.data.present.for.this.day')
          : window.JournalI18n.render('journal.window.transcripts.window.explanation.no.compact.body.context.in.this');
      }
      const facts = parts.length
        ? '<div class="tr-body-context-facts">'
          + parts.map(part => `<span class="tr-body-context-fact">${escapeHtml(part)}</span>`).join('\n')
          + '</div>'
        : `<p>${escapeHtml(summary)}</p>`;
      const rhythm = payload ? renderBodyRhythm(payload) : '';
      const detailsButton = payload
        ? `<button type="button" class="tr-body-context-button" data-action="open-body-window">${window.JournalI18n.renderHtml('journal.window.transcripts.button.label.open.details')}</button>`
        : '';
      return '<div class="tr-body-context-card">'
        + `<h3>${window.JournalI18n.renderHtml('journal.window.transcripts.section.heading.body.context')}</h3>`
        + '\n'
        + facts
        + rhythm
        + '\n'
        + '<div class="tr-body-context-actions">'
        + detailsButton
        + `<a class="tr-body-link" href="/app/body/${day}">${window.JournalI18n.renderHtml('journal.window.transcripts.link.label.open.full.body.day')}</a>`
        + '</div>'
        + '</div>';
    }

    function attachBodyWindowButtons(targetEl) {
      targetEl.querySelectorAll('[data-action="open-body-window"]').forEach(button => {
        button.addEventListener('click', () => {
          const payload = segmentData?.body_window;
          if (payload) {
            const title = isBodySummarySegment() ? window.JournalI18n.render('journal.window.transcripts.body.context') : window.JournalI18n.render('journal.window.transcripts.window.explanation.body.during.this.segment');
            const label = isBodySummarySegment()
              ? window.JournalI18n.render('journal.window.transcripts.body.full.day')
              : readerSpan(selectedSegment?.start, selectedSegment?.end);
            openBodyWindow(payload, title, label, button);
          }
        });
      });
      targetEl.querySelectorAll('[data-action="open-body-hour"]').forEach(button => {
        button.addEventListener('click', () => {
          if (!button.dataset.from || !button.dataset.to) return;
          openBodyWindowFromIso(
            button.dataset.from,
            button.dataset.to,
            window.JournalI18n.render('journal.window.transcripts.window.explanation.body.during.this.hour'),
            button.dataset.range || '',
            button
          );
        });
      });
    }

    // Format bytes as human-readable size (KB, MB, GB)
    function formatSize(bytes) {
      if (!bytes) return '';
      if (bytes < 1000) return bytes + ' B';
      if (bytes < 1e6) return (bytes / 1000).toFixed(0) + ' KB';
      if (bytes < 1e9) return window.JournalI18n.decimal(bytes / 1e6, 1) + ' MB';
      return window.JournalI18n.decimal(bytes / 1e9, 2) + ' GB';
    }

    // seg.stream is a raw internal identifier (e.g. "device_watch-audio",
    // "iphone.mobile") — never show it verbatim in owner-facing text.
    function transactionTime(seg) {
      if (seg?.transaction_timing === 'mixed') return window.JournalI18n.render('journal.window.transcripts.transaction.mixed');
      if (seg?.transaction_timing === 'date_only') return window.JournalI18n.render('journal.window.transcripts.warning.time.unknown');
      return '';
    }

    function renderTransactions(data, pane) {
      const seg = selectedSegment;
      const signal = currentSegmentAbort.signal;
      const node = (tag, text) => {
        const el = document.createElement(tag);
        el.textContent = text;
        return el;
      };
      const summary = data.transaction.summary;
      const section = document.createElement('section');
      section.className = 'tr-transactions';
      if (summary) {
        section.appendChild(node('small', window.JournalI18n.render('journal.window.transcripts.transaction.summary')));
      }
      section.appendChild(node('p', summary || (data.data_state.transaction === 'failed'
        ? window.JournalI18n.render('journal.window.transcripts.transaction.failed')
        : window.JournalI18n.render('journal.window.transcripts.transaction.waiting'))));
      const disclosure = document.createElement('details');
      disclosure.appendChild(node('summary', window.JournalI18n.render('journal.window.transcripts.transaction.rows')));
      const content = document.createElement('div');
      content.setAttribute('aria-live', 'polite');
      disclosure.appendChild(content);
      section.appendChild(disclosure);
      pane.appendChild(section);
      let revision = 0;
      disclosure.addEventListener('toggle', async () => {
        const request = ++revision;
        content.replaceChildren();
        if (!disclosure.open) return;
        const current = () => !signal.aborted && disclosure.isConnected && disclosure.open && revision === request;
        content.textContent = window.JournalI18n.render('journal.window.transcripts.text.loading.segment');
        try {
          const rows = await dayRead(`/app/transcripts/api/segment/${day}/${seg.stream}/${seg.key}/transactions`, {
            signal, fresh: true, cache: 'no-store',
          });
          if (!current()) return;
          if (!Array.isArray(rows) || !rows.length) throw new Error();
          const list = document.createElement('ul');
          for (const row of rows) {
            const item = document.createElement('li');
            item.appendChild(node('bdi', row.payee || row.original_name || '—'));
            item.appendChild(node('strong', [row.amount, row.currency?.toUpperCase()].join(' ')));
            const time = readerClock(row.time) || window.JournalI18n.render('journal.window.transcripts.warning.time.unknown');
            const pending = row.is_pending && window.JournalI18n.render('journal.window.transcripts.analysis.state.pending');
            item.appendChild(node('small', [time, pending, row.category].filter(Boolean).join(' · ')));
            if (row.notes) item.appendChild(node('span', row.notes));
            list.appendChild(item);
          }
          content.replaceChildren(list);
        } catch {
          if (current()) content.textContent = window.JournalI18n.render('journal.window.transcripts.transaction.retry');
        }
      });
    }

    function humanizeStreamName(stream) {
      if (stream?.startsWith('lunchmoney.')) return window.JournalI18n.render('journal.window.transcripts.transaction.source');
      if (!stream) return '';
      return window.JournalFormat.stream(stream);
    }

    const segmentLabels = new Map([
      ['audio', window.JournalI18n.render('journal.window.transcripts.visible.text.audio')],
      ['screen', window.JournalI18n.render('journal.window.transcripts.visible.text.screen')],
      ['import', window.JournalI18n.render('journal.window.transcripts.visible.text.import')],
      ['pages', window.JournalI18n.render('journal.window.transcripts.kind.pages')],
      ['location', window.JournalI18n.render('journal.window.transcripts.kind.location')],
      ['photo', PHOTO_COPY.label],
      ['desktop activity', window.JournalI18n.render('journal.window.transcripts.kind.desktop.activity')],
      ['folder', window.JournalI18n.render('journal.window.transcripts.folder.rail.label')],
      ['glow', window.JournalI18n.render('journal.window.transcripts.glow.label')],
      ['audio + screen', window.JournalI18n.render('journal.window.transcripts.kind.audio.plus.screen')]
    ]);

    function segmentTypeLabel(kind) {
      return kind === screenshotStreamKind ? SCREENSHOT_COPY.J4 : (segmentLabels.get(kind) ?? kind);
    }

    // Don't say the type twice: omit a content type the stream's label already
    // says, either as its what word ("screen" beside a screen label) or as an
    // import. "audio + screen" beside a screen label keeps the type, since the
    // label says only half of it.
    function shouldOmitStreamType(stream, typeDesc) {
      if (!stream) return false;
      const says = window.JournalFormat.streamSays(stream);
      if (says.imported || isBlueskyStream(stream)) return true;
      return Boolean(says.what) && says.what === String(typeDesc || '').trim().toLowerCase();
    }

    // A saved conversation says what it is: spoken words (transcripts),
    // written ones (messages), or a conversation the journal can't place.
    // The journal decides that per file; the stream name can't.
    function conversationItem(seg) {
      const items = Array.isArray(seg?.conversation_items) ? seg.conversation_items : [];
      return items[0] || null;
    }

    function conversationKind(seg) {
      const item = conversationItem(seg);
      return item ? window.JournalFormat.conversationKind(item) : null;
    }

    function isWrittenOrUnplaced(seg) {
      const kind = conversationKind(seg);
      return kind === 'messages' || kind === 'conversation';
    }

    // Spoken transcripts keep the registry's label. Messages and a
    // conversation the journal can't place take their own word.
    function conversationLabel(seg) {
      return isWrittenOrUnplaced(seg) ? window.JournalFormat.conversationItem(conversationItem(seg)) : '';
    }

    // When a written item was sent, from the saved source. An item with no
    // send time is listed by its date, like a note: the time it was filed is
    // never shown as a send time.
    // An instant as this page writes times: the journal's zone, on the
    // reader's clock.
    function clockOf(instant) {
      const when = new Date(instant);
      if (Number.isNaN(when.getTime())) return '';
      if (window.JournalClock) {
        const p = window.JournalClock.parts(when);
        return readerClock(`${p.hour}:${p.minute}`);
      }
      return readerClock(hhmm(when.getHours() * 60 + when.getMinutes()));
    }

    function conversationWhen(seg) {
      if (!isWrittenOrUnplaced(seg)) return null;
      const item = conversationItem(seg);
      if (item.untimed) return null;
      if (item.first_sent_at) {
        const first = clockOf(item.first_sent_at);
        const last = item.last_sent_at ? clockOf(item.last_sent_at) : first;
        return window.JournalFormat.clockSpan(first, last);
      }
      if (item.shared_at) return clockOf(item.shared_at);
      return null;
    }

    function importItemLabel(seg) {
      if (seg?.transaction_timing) return humanizeStreamName(seg.stream);
      const label = conversationLabel(seg);
      if (label) return label;
      return seg?.item ? window.JournalFormat.importItem(seg.item) : '';
    }

    function isDateOnlyImport(seg) {
      if (isWrittenOrUnplaced(seg)) return conversationWhen(seg) === null;
      return Boolean(seg?.item) && window.JournalFormat.isDateOnlyImport(seg.item);
    }

    function importItemWhen(seg) {
      if (transactionTime(seg)) return transactionTime(seg);
      if (isDateOnlyImport(seg)) return window.JournalFormat.filedDay(day);
      const sent = conversationWhen(seg);
      if (sent) return sent;
      return isMomentSegment(seg) ? readerClock(seg.start) : readerSpan(seg.start, seg.end);
    }

    function datedImportLabel(label, date) {
      return window.JournalI18n.render('journal.window.shared.import.item.dated.label', [
        ['label', label], ['date', date]
      ]);
    }

    // Build range text with total media size
    // A segment's range is its recording device's own wall clock. When that
    // device reported a zone other than the one this journal shows times in,
    // name it beside the range so the times read as what they are.
    function segmentRangeLabel(seg) {
      if (transactionTime(seg)) return transactionTime(seg);
      if (seg.locationRow) return readerClock(seg.start);
      if (isDateOnlyImport(seg)) return window.JournalFormat.filedDay(day);
      const sent = conversationWhen(seg);
      if (sent) return sent;
      // A screenshot or photo is a moment, so its time alone.
      const range = isMomentSegment(seg) ? readerClock(seg.start) : readerSpan(seg.start, seg.end);
      if (!selectedSegmentZone?.differs || !selectedSegmentZone.label) return range;
      const note = window.JournalClock
        ? window.JournalClock.noteText(selectedSegmentZone.label)
        : '';
      return note ? `${range} · ${note}` : range;
    }

    function updateRangeText() {
      if (!selectedSegment || !segmentData) return;
      const seg = selectedSegment;
      if (isDateOnlyImport(seg)) {
        rangeText.textContent = segmentRangeLabel(seg);
        return;
      }
      let parts = [escapeHtml(segmentRangeLabel(seg))];


      const sizes = segmentData.media_sizes;
      if (sizes) {
        let total = 0;
        const breakdown = [];
        if (sizes.audio) {
          total += sizes.audio;
          breakdown.push(window.JournalI18n.render('journal.window.transcripts.media.size.audio', [['size', formatSize(sizes.audio)]]));
        }
        if (sizes.screen) {
          total += sizes.screen;
          breakdown.push(window.JournalI18n.render('journal.window.transcripts.media.size.screen', [['size', formatSize(sizes.screen)]]));
        }
        if (sizes.image) {
          total += sizes.image;
          breakdown.push(window.JournalI18n.render('journal.window.transcripts.media.size.photo', [['size', formatSize(sizes.image)]]));
        }
        if (total) {
          const title = window.JournalI18n.list(breakdown);
          parts.push(`<span title="${escapeHtml(title)}">${formatSize(total)}</span>`);
        }
      }

      rangeText.innerHTML = parts.join(' · ');
    }

    function computeTimelineBounds(ranges) {
      // Compute dynamic timeline bounds from content ranges
      // Returns {start, end} in minutes, snapped to hours
      const allRanges = [...(ranges.audio || []), ...(ranges.screen || []), ...(ranges.segments || [])];

      if (allRanges.length === 0) {
        return { start: DEFAULT_START, end: DEFAULT_END };
      }

      // Find min/max times across all ranges
      let minTime = Infinity;
      let maxTime = -Infinity;
      for (const rg of allRanges) {
        const s = parseTime(rg.start);
        const e = parseTime(rg.end);
        if (s < minTime) minTime = s;
        if (e > maxTime) maxTime = e;
      }

      // Add buffer and snap to hours
      let start = Math.floor((minTime - BUFFER) / 60) * 60;
      let end = Math.ceil((maxTime + BUFFER) / 60) * 60;

      // Enforce minimum span - extend end if needed
      if (end - start < MIN_SPAN) {
        end = start + MIN_SPAN;
      }

      // Clamp to valid day range (0:00 - 24:00)
      start = Math.max(0, start);
      end = Math.min(24 * 60, end);

      return { start, end };
    }

    function markdownOnlySegments(segments) {
      return (segments || []).filter(seg => {
        const types = seg.types || [];
        return !isDateOnlyImport(seg) && types.includes('markdown') && !types.includes('audio') && !types.includes('screen');
      });
    }

    // Messages and a conversation the journal can't place, at their send
    // time. One with no send time is listed by date and not drawn here.
    function writtenSegments(segments) {
      return (segments || []).filter(seg => {
        const types = seg.types || [];
        return isWrittenOrUnplaced(seg) && !isDateOnlyImport(seg) && !types.includes('markdown') && !types.includes('audio') && !types.includes('screen');
      });
    }

    function browserOnlySegments(segments) {
      return (segments || []).filter(seg => {
        const types = seg.types || [];
        return types.includes('browser') && !types.includes('audio') && !types.includes('screen');
      });
    }

    function desktopActivityOnlySegments(segments) {
      return (segments || []).filter(seg => {
        const types = seg.types || [];
        return types.includes('desktop_activity') && !types.includes('audio') && !types.includes('screen');
      });
    }

    function imageOnlySegments(segments) {
      return (segments || []).filter(seg => {
        const types = seg.types || [];
        return types.includes('image') && !types.includes('audio') && !types.includes('screen') && !types.includes('glow');
      });
    }

    function glowOnlySegments(segments) {
      return (segments || []).filter(seg => isGlowSegment(seg));
    }

    function addSegmentIndicator(type, startMin, endMin, column, streams = [], state = 'analyzed', think = null, segment = null, reason = '') {
      const el = document.createElement('div');
      el.className = 'tr-seg ' + (
        type === 'glow'
          ? 'tr-seg-glow'
          : type === 'screen' || type === 'desktop_activity'
            ? 'tr-seg-screen'
            : type === 'image'
              ? 'tr-seg-image'
              : type === 'markdown'
                ? 'tr-seg-markdown'
                : type === 'browser'
                  ? 'tr-seg-browser'
                  : 'tr-seg-audio'
      );
      if (state === 'pending' || state === 'waiting_for_language') {
        el.classList.add('tr-seg-pending');
      } else if (state === 'analyzing') {
        el.classList.add('tr-seg-analyzing');
      } else if (state === 'failed' || state === 'failed_final') {
        el.classList.add('tr-seg-failed');
      } else if (state === 'empty') {
        el.classList.add('tr-seg-empty');
      } else if (state === 'purged') {
        el.classList.add('tr-seg-purged');
      } else if (think === 'awaiting') {
        el.classList.add('tr-seg-awaiting');
      }
      if (isBlueskyStream(segment?.stream) || streams.some(isBlueskyStream)) el.classList.add('tr-seg-social');
      el.dataset.startMinute = startMin;
      el.dataset.endMinute = endMin;
      el.style.top = y(startMin) + 'px';
      const minHeight = (type === 'image' || type === 'glow') ? 5 : 2;
      el.style.height = Math.max(minHeight, y(endMin) - y(startMin)) + 'px';
      el.classList.add(column === 1 ? 'tr-seg-col-1' : 'tr-seg-col-0');
      const time = readerClock(hhmm(startMin));
      const _label = window.JournalI18n.render('journal.window.transcripts.timeline.segment.start', [['time', time]]);
      el.setAttribute('role', 'button');
      el.setAttribute('tabindex', '0');
      el.setAttribute('aria-label', _label);
      const sortedStreams = [...streams].sort();
      const humanizedStreams = sortedStreams.map(humanizeStreamName);
      const omitType = sortedStreams.length > 0 && sortedStreams.every(s => shouldOmitStreamType(s, type));
      const typeDisplay = segmentTypeLabel(type === 'desktop_activity' ? 'desktop activity' : type === 'image' ? 'photo' : type);
      const rawSuffix = sortedStreams.length ? ' (' + sortedStreams.join(', ') + ')' : '';
      const stateLabel = state !== 'analyzed'
        ? modalityStateLabel(type, state, reason)
        : (think === 'awaiting' ? AWAITING_THINKING_LABEL : '');
      const stateSuffix = stateLabel ? ' · ' + stateLabel : '';
      const isZeroLengthMoment = startMin === endMin && type === 'image';
      el.title = isZeroLengthMoment
        ? time + ' (' + window.JournalI18n.list([typeDisplay, ...humanizedStreams]) + stateSuffix + ')' + rawSuffix
        : window.JournalFormat.clockSpan(time, readerClock(hhmm(endMin))) + ' (' + window.JournalI18n.list([
            window.JournalI18n.render('journal.window.transcripts.timeline.duration.minute', [['quantity', window.JournalI18n.cardinalQuantity(endMin - startMin)], ['minutes', String(endMin - startMin)]]),
            ...(omitType ? [] : [typeDisplay]), ...humanizedStreams,
          ]) + stateSuffix + ')' + rawSuffix;
      const activate = () => {
        if (segment) {
          selectSegment(segment);
          return;
        }
        const midMin = (startMin + endMin) / 2;
        const start = snap(midMin - DEFAULT_LEN / 2);
        range = { start, end: start + DEFAULT_LEN };
        renderTimeline();
        updateZoom();
        // Picking a stretch on the DAY column narrows the DETAIL rail but
        // does not itself select a block — acknowledge step one is done so
        // the instructions don't read as if the click had no effect.
        if (!selectedSegment) {
          refreshUnselectedLocation(window.SurfaceState.empty({
            icon: window.ConveyIcons.svg('clock'),
            heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.your.day.at.a.glance'),
            desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.now.pick.a.block.in.the')
          }));
        }
      };
      el.addEventListener('click', e => {
        e.stopPropagation();
        activate();
      });
      el.addEventListener('keydown', e => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          activate();
        }
      });
      segmentsLane.appendChild(el);
      return el;
    }

    function renderBodyEvents(payload) {
      bodyEventsLane.innerHTML = '';
      if (!payload || !payload.has_data || !(payload.events || []).length) {
        return;
      }
      (payload.events || []).forEach(event => {
        const startMin = minuteForIso(event.start);
        const endMin = minuteForIso(event.end);
        const visStart = Math.max(startMin, timelineStart);
        const visEnd = Math.min(endMin, timelineEnd);
        if (visEnd <= visStart) {
          return;
        }
        const block = document.createElement('div');
        block.className = 'tr-body-event tr-body-event-' + (event.kind === 'sleep' ? 'sleep' : 'workout');
        block.dataset.startMinute = visStart;
        block.dataset.endMinute = visEnd;
        block.style.top = y(visStart) + 'px';
        block.style.height = Math.max(4, y(visEnd) - y(visStart)) + 'px';
        block.setAttribute('role', 'button');
        block.setAttribute('tabindex', '0');
        const title = `${event.label} · ${window.JournalFormat.clockSpan(event.start_label, event.end_label)}`;
        block.setAttribute('aria-label', title);
        block.title = title;
        const open = () => openBodyWindowFromIso(event.start, event.end, window.JournalI18n.render('journal.window.transcripts.body.context'), title, block);
        block.addEventListener('click', open);
        block.addEventListener('keydown', e => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            open();
          }
        });
        bodyEventsLane.appendChild(block);
      });
    }

    function buildGrid() {
      grid.innerHTML = '';
      labels.innerHTML = '';

      const startHour = timelineStart / 60;
      const endHour = timelineEnd / 60;
      const hourPx = endHour > startHour ? (y(timelineStart + 60) - y(timelineStart)) : 0;
      // On a short rail, label every second hour. The last label sits above its
      // line to stay inside the rail, so an hour close to the end gives way to it:
      // one line of text, half the next, and a gap.
      const labelStep = hourPx > 0 && hourPx < 22 ? 2 : 1;
      const crowdsEnd = h => hourPx > 0 && h < endHour && (endHour - h) * hourPx < 32;

      for (let h = startHour; h <= endHour; h++) {
        const hourLine = document.createElement('div');
        hourLine.className = 'tr-grid-hour';
        hourLine.style.top = y(h * 60) + 'px';
        grid.appendChild(hourLine);

        const isBoundary = h === startHour || h === endHour;
        if (isBoundary || (!crowdsEnd(h) && (h - startHour) % labelStep === 0)) {
          const lab = document.createElement('div');
          lab.className = 'tr-label';
          lab.style.top = y(h * 60) + 'px';
          lab.textContent = railLabel(h * 60);
          labels.appendChild(lab);
        }

        if (h < endHour) {
          [15, 30, 45].forEach(m => {
            const q = document.createElement('div');
            q.className = 'tr-grid-quarter';
            q.style.top = y(h * 60 + m) + 'px';
            grid.appendChild(q);
          });
        }
      }
    }

    function renderTimeline() {
      selWrap.style.top = (HEADER_HEIGHT + y(range.start)) + 'px';
      selWrap.style.height = (y(range.end) - y(range.start)) + 'px';
    }

    function buildZoomGrid() {
      zoomGrid.innerHTML = '';
      zoomLabels.innerHTML = '';

      const rangeLen = range.end - range.start;
      // Determine label interval based on range length
      let labelInterval = 5; // default 5 min
      if (rangeLen > 120) labelInterval = 15;
      else if (rangeLen > 60) labelInterval = 10;

      for (let m = range.start; m <= range.end; m++) {
        const yPos = zoomY(m);

        if (m % 60 === 0) {
          const line = document.createElement('div');
          line.className = 'tr-grid-hour';
          line.style.top = yPos + 'px';
          zoomGrid.appendChild(line);
        } else if (m % 15 === 0) {
          const line = document.createElement('div');
          line.className = 'tr-grid-quarter';
          line.style.top = yPos + 'px';
          zoomGrid.appendChild(line);
        }

        if (m % labelInterval === 0) {
          const lab = document.createElement('div');
          lab.className = 'tr-zoom-label';
          lab.style.top = yPos + 'px';
          lab.textContent = railLabel(m);
          zoomLabels.appendChild(lab);
        }
      }
    }

    function matchesSocialDayFilter(seg) {
      if (socialDayFilter === 'all') return true;
      if (socialDayFilter === 'reactions') return isSocialSegment(seg) && isSocialReactionSegment(seg);
      if (socialDayFilter === 'writing') return !(isSocialSegment(seg) && isSocialReactionSegment(seg));
      return true;
    }

    function filterSegmentsInRange() {
      return allSegments.filter(seg => {
        if (!matchesSocialDayFilter(seg)) return false;
        const segStart = parseTime(seg.start);
        const segEnd = parseTime(seg.end);
        // Zero-duration moments (e.g. a shared photo at 14:30) still belong to
        // a window starting at 14:30.
        if (segStart === segEnd) {
          return segStart >= range.start && segStart < range.end;
        }
        return segEnd > range.start && segStart < range.end;
      });
    }

    // What a pill on the detail rail is drawn as. The day rail's blocks and
    // the key above the rails use the same names, so a kind has one colour
    // wherever it is drawn.
    function pillKind(seg) {
      if (seg.transaction_timing) return 'markdown';
      if (isGlowSegment(seg)) return 'glow';
      if (isFolderSegment(seg)) return 'screen';
      const types = seg.types || [];
      const hasAudio = types.includes('audio');
      const hasScreen = types.includes('screen');
      if (hasAudio && hasScreen) return 'both';
      if (hasAudio) return 'audio';
      if (types.includes('markdown') || (isWrittenOrUnplaced(seg) && !hasScreen)) return 'markdown';
      if (types.includes('browser')) return 'browser';
      if (types.includes('image') && !hasScreen) return 'image';
      return 'screen';
    }

    // Each stream column on the detail rail is headed by its device's label.
    // The label can be cut short, so its whole text and the stream's own name
    // stay on hover.
    function renderStreamHeads(streams) {
      if (!zoomStreams) return;
      zoomStreams.innerHTML = '';
      const colWidth = 100 / Math.max(1, streams.length);
      streams.forEach((stream, idx) => {
        const head = document.createElement('div');
        head.className = 'tr-zoom-stream';
        const label = humanizeStreamName(stream);
        head.textContent = label;
        head.title = label + ' (' + stream + ')';
        head.dataset.streamHead = stream;
        if (streams.length > 1) {
          head.style.left = (idx * colWidth) + '%';
          head.style.right = 'auto';
          head.style.width = colWidth + '%';
        }
        zoomStreams.appendChild(head);
      });
    }

    const MOMENT_STACK_THRESHOLD = 4;
    const MOMENT_PILL_HEIGHT = 18;
    const MOMENT_OVERLAP_PX = 20;
    const MOMENT_STACK_MIN_HEIGHT = 24;
    const pillMembers = new WeakMap();

    function sameSegmentId(a, b) {
      return Boolean(a && b) && a.key === b.key && a.stream === b.stream;
    }

    function pillMatchesSegment(pill, key, stream) {
      if (!pill || pill.dataset.stream !== stream) return false;
      const members = pillMembers.get(pill);
      if (members) return members.some(m => m.key === key && m.stream === stream);
      return pill.dataset.key === key;
    }

    function isShotMoment(seg) {
      return Boolean(seg) && (seg.item?.kind === 'screen_text' || isScreenshotsStream(seg.stream));
    }

    function clusterStreamMoments(segments, stream) {
      const usePixels = Number.isFinite(zoomPpm) && zoomPpm > 0;
      const moments = segments
        .filter(seg => seg.stream === stream && isMomentSegment(seg))
        .map(seg => ({ seg, minute: parseTime(seg.start) }))
        .sort((a, b) => (a.minute - b.minute) || String(a.seg.key).localeCompare(String(b.seg.key)));
      const clusters = [];
      let i = 0;
      while (i < moments.length) {
        let j = i + 1;
        let maxBottom = moments[i].minute * (usePixels ? zoomPpm : 0) + MOMENT_OVERLAP_PX;
        while (j < moments.length && (usePixels
          ? (moments[j].minute * zoomPpm) < maxBottom
          : moments[j].seg.start === moments[i].seg.start)) {
          if (usePixels) {
            maxBottom = Math.max(maxBottom, moments[j].minute * zoomPpm + MOMENT_OVERLAP_PX);
          }
          j += 1;
        }
        clusters.push(moments.slice(i, j).map(item => item.seg));
        i = j;
      }
      return clusters;
    }

    function momentGroupFor(seg) {
      if (!seg || seg.locationRow) return null;
      if (browser) return browser.burst(seg);
      if (!isMomentSegment(seg)) return null;
      const clusters = clusterStreamMoments(allSegments, seg.stream);
      const match = clusters.find(group => group.some(m => sameSegmentId(m, seg)));
      return match && match.length >= 2 ? match : null;
    }

    function updateMomentBar() {
      if (!momentBar || !momentPrevBtn || !momentNextBtn || !momentPosEl) return;
      if (segPick.on || !selectedSegment || selectedSegment.locationRow) {
        momentBar.hidden = true;
        return;
      }
      const group = momentGroupFor(selectedSegment);
      if (!group) {
        momentBar.hidden = true;
        return;
      }
      const idx = group.findIndex(m => sameSegmentId(m, selectedSegment));
      if (idx < 0) {
        momentBar.hidden = true;
        return;
      }
      momentBar.hidden = false;
      momentPosEl.textContent = window.JournalI18n.render('journal.window.transcripts.moment.nav.position', [
        ['current', String(idx + 1)],
        ['total', String(group.length)],
      ]);
      const prevDisabled = idx === 0;
      const nextDisabled = idx === group.length - 1;
      // Enable the newly available button first so focus() succeeds on 2-item
      // groups (1 of 2 <-> 2 of 2), then move focus before disabling.
      if (!prevDisabled) momentPrevBtn.disabled = false;
      if (!nextDisabled) momentNextBtn.disabled = false;
      if (prevDisabled && document.activeElement === momentPrevBtn && !nextDisabled) {
        momentNextBtn.focus();
      } else if (nextDisabled && document.activeElement === momentNextBtn && !prevDisabled) {
        momentPrevBtn.focus();
      }
      if (prevDisabled) momentPrevBtn.disabled = true;
      if (nextDisabled) momentNextBtn.disabled = true;
    }

    function stepMoment(delta) {
      if (segPick.on || !selectedSegment || selectedSegment.locationRow) return;
      const group = momentGroupFor(selectedSegment);
      if (!group) return;
      const idx = group.findIndex(m => sameSegmentId(m, selectedSegment));
      if (idx < 0) return;
      const nextIdx = idx + delta;
      if (nextIdx < 0 || nextIdx >= group.length) return;
      const next = group[nextIdx];
      const photos = browser && (activeTab || inFlightSegmentRequest?.tab) === 'image';
      selectSegment(next, true, photos && next.types?.includes('image') ? 'image' : null);
    }

    function stackTimelineState(members) {
      const states = members.map(segmentTimelineState);
      const firstOf = (kind) => states.find(s => s.kind === kind);
      const analyzing = firstOf('analyzing');
      if (analyzing) return analyzing;
      const failed = firstOf('failed');
      if (failed) return failed;
      const pending = firstOf('pending');
      if (pending) return pending;
      if (states.length > 0 && states.every(s => s.kind === 'empty')) return states[0];
      if (states.length > 0 && states.every(s => s.kind === 'empty' || s.kind === 'purged')) {
        return firstOf('purged') || states[0];
      }
      const awaiting = firstOf('awaiting');
      if (awaiting) return awaiting;
      return { kind: 'analyzed', label: '' };
    }

    function createMomentStackPill(members, stream, streams, colCount) {
      const pill = document.createElement('div');
      pill.className = 'tr-zoom-pill tr-zoom-pill-stack';
      pill.setAttribute('role', 'button');
      pill.setAttribute('tabindex', '0');

      if (colCount > 1) {
        const colIdx = streams.indexOf(stream);
        const colWidth = 100 / colCount;
        const gap = 0.5;
        pill.style.left = (colIdx * colWidth + gap / 2) + '%';
        pill.style.right = 'auto';
        pill.style.width = (colWidth - gap) + '%';
      }

      const allShots = members.every(isShotMoment);
      const allPhotos = members.every(seg => !isShotMoment(seg));
      const kindKey = allShots
        ? 'journal.window.transcripts.moment.stack.screenshots'
        : allPhotos
          ? 'journal.window.transcripts.moment.stack.photos'
          : 'journal.window.transcripts.moment.stack.items';

      if (allShots) {
        pill.classList.add('tr-zoom-pill-screen', 'tr-zoom-pill-shot');
      } else {
        pill.classList.add('tr-zoom-pill-image', 'tr-zoom-pill-photo');
      }

      const timelineState = stackTimelineState(members);
      if (timelineState.kind === 'analyzing') pill.classList.add('tr-zoom-pill-analyzing');
      else if (timelineState.kind === 'failed') pill.classList.add('tr-zoom-pill-failed');
      else if (timelineState.kind === 'pending') pill.classList.add('tr-zoom-pill-pending');
      else if (timelineState.kind === 'empty') pill.classList.add('tr-zoom-pill-empty');
      else if (timelineState.kind === 'purged') pill.classList.add('tr-zoom-pill-purged');
      else if (timelineState.kind === 'awaiting') pill.classList.add('tr-zoom-pill-awaiting');

      const inner = document.createElement('span');
      inner.className = 'tr-zoom-pill-stack-inner';
      inner.innerHTML = allShots ? SCREENSHOT_GLYPH : PHOTO_GLYPH;
      const countEl = document.createElement('span');
      countEl.className = 'tr-zoom-pill-count';
      countEl.textContent = String(members.length);
      inner.appendChild(countEl);
      pill.appendChild(inner);

      if (segPick.on) {
        const pickedCount = members.filter(m => segPick.chosen.has(segmentChoiceId(m))).length;
        const allPicked = pickedCount === members.length;
        const somePicked = pickedCount > 0 && !allPicked;
        pill.classList.toggle('tr-active', allPicked);
        pill.classList.toggle('tr-picked', allPicked);
        pill.classList.toggle('tr-picked-partial', somePicked);
        pill.setAttribute('aria-pressed', allPicked ? 'true' : somePicked ? 'mixed' : 'false');
      } else if (selectedSegment && !selectedSegment.locationRow && members.some(m => sameSegmentId(m, selectedSegment))) {
        pill.classList.add('tr-active');
      }

      const firstStart = Math.max(parseTime(members[0].start), range.start);
      const lastStart = Math.max(parseTime(members[members.length - 1].start), range.start);
      const firstTop = zoomY(firstStart);
      const lastTop = zoomY(lastStart);
      const rawHeight = Math.max(MOMENT_STACK_MIN_HEIGHT, Math.round(lastTop - firstTop + MOMENT_PILL_HEIGHT));
      const clipLimit = Math.max(MOMENT_STACK_MIN_HEIGHT, zoomHeight + RAIL_BOTTOM - 4);
      const clampedHeight = Math.min(rawHeight, clipLimit);
      const clampedTop = Math.max(0, Math.min(firstTop, clipLimit - clampedHeight));
      pill.style.top = clampedTop + 'px';
      pill.style.height = clampedHeight + 'px';

      const spanStart = readerClock(members[0].start);
      const spanEnd = readerClock(members[members.length - 1].start);
      const span = spanStart === spanEnd ? spanStart : `${spanStart} \u2013 ${spanEnd}`;
      const summary = window.JournalI18n.render(kindKey, transcriptCount('count', members.length));
      const streamLabel = humanizeStreamName(stream);
      const statusLabel = timelineState.label;
      const statusSuffix = statusLabel ? ' · ' + statusLabel : '';
      const ariaStatusSuffix = statusLabel ? ', ' + statusLabel : '';
      pill.title = `${summary} · ${span} · ${streamLabel}${statusSuffix} (${stream})`;
      pill.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.moment.stack.accessible', [
        ['summary', summary],
        ['details', `${span}, ${streamLabel}${ariaStatusSuffix}`],
      ]));

      pill.dataset.key = members[0].key;
      pill.dataset.stream = stream;
      pill.dataset.stackCount = String(members.length);
      pill.dataset.showKind = showKind(members[0]);
      if (dayShowsSwitch() && showFilter !== 'everything' && !shownUnder(members[0])) {
        pill.classList.add('tr-show-dim');
      }
      pillMembers.set(pill, members);

      const activate = () => {
        if (segPick.on) {
          const allPicked = members.every(m => segPick.chosen.has(segmentChoiceId(m)));
          setSegsPicked(members, !allPicked);
        } else if (!(selectedSegment && !selectedSegment.locationRow && members.some(m => sameSegmentId(m, selectedSegment)))) {
          selectSegment(members[0]);
        }
      };
      pill.addEventListener('click', activate);
      pill.addEventListener('keydown', e => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault();
          activate();
        }
      });
      return pill;
    }

    function buildZoomSegments() {
      const filtered = filterSegmentsInRange();
      const timed = filtered.filter(seg => !isDateOnlyImport(seg));
      const dateOnly = allSegments.filter(isDateOnlyImport);
      const choices = [...dateOnly, ...timed];
      const streams = [...new Set(timed.map(s => s.stream))].sort();
      const colCount = streams.length;
      // The rail's width follows the day's streams, not the range's, so moving
      // the range never reflows the reading pane.
      if (railCard) {
        const dayStreams = new Set(allSegments.filter(seg => !isDateOnlyImport(seg)).map(seg => seg.stream));
        railCard.dataset.zoomStreams = String(Math.min(4, dayStreams.size));
      }
      renderStreamHeads(streams);
      zoomSegments.innerHTML = '';
      segmentPicker.innerHTML = `<option value="">${window.JournalI18n.renderHtml('journal.window.transcripts.option.label.choose.a.segment')}</option>`;
      segmentPicker.disabled = choices.length === 0;
      if (segmentPickerLabel) {
        const labelId = dateOnly.length
          ? 'journal.window.transcripts.accessible.name.items'
          : 'journal.window.transcripts.field.label.segments.in.this.range';
        segmentPickerLabel.textContent = window.JournalI18n.render(labelId);
      }
      choices.forEach(seg => {
        const option = document.createElement('option');
        option.value = segmentChoiceId(seg);
        const itemLabel = importItemLabel(seg);
        if (isGlowSegment(seg)) option.textContent = `${readerSpan(seg.start, seg.end)} · ${glowHeaderTitle(seg)}`;
        else if (itemLabel) option.textContent = datedImportLabel(itemLabel, importItemWhen(seg));
        else option.textContent = `${isMomentSegment(seg) ? readerClock(seg.start) : readerSpan(seg.start, seg.end)} · ${humanizeStreamName(seg.stream)}`;
        option.title = seg.stream;
        segmentPicker.appendChild(option);
      });
      segmentPicker.value = selectedSegment && !selectedSegment.locationRow ? segmentChoiceId(selectedSegment) : '';
      renderSegPick(filtered);

      if (timed.length === 0) {
        zoomSegments.innerHTML = `<div class="tr-zoom-empty">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.nothing.in.this.range')}</div>`;
        updateMomentBar();
        return;
      }

      // Same-stream moment pills: small bursts (2-3) subdivide horizontally so
      // each stays directly clickable; denser clusters (4+) collapse into a
      // single full-column stack block stepped via #trMomentBar.
      const momentSlots = new Map();
      const burstGroups = new Map();
      const collapsedStacks = new Map();
      const skippedMoments = new Set();
      for (const stream of streams) {
        for (const members of clusterStreamMoments(timed, stream)) {
          if (members.length >= MOMENT_STACK_THRESHOLD) {
            collapsedStacks.set(members[0], members);
            for (let k = 1; k < members.length; k += 1) {
              skippedMoments.add(members[k]);
            }
          } else if (members.length > 1) {
            burstGroups.set(members[0], members);
            for (let k = 0; k < members.length; k += 1) {
              momentSlots.set(members[k], { idx: k, count: members.length });
              if (k > 0) skippedMoments.add(members[k]);
            }
          }
        }
      }

      timed.forEach(entry => {
        if (skippedMoments.has(entry)) return;
        if (collapsedStacks.has(entry)) {
          zoomSegments.appendChild(createMomentStackPill(collapsedStacks.get(entry), entry.stream, streams, colCount));
          return;
        }
        const toRender = burstGroups.get(entry) || [entry];
        toRender.forEach(seg => {
          const segStart = parseTime(seg.start);
          const segEnd = parseTime(seg.end);

          // Clamp to visible range
          const visStart = Math.max(segStart, range.start);
          const visEnd = Math.min(segEnd, range.end);

          const pill = document.createElement('div');
          pill.className = 'tr-zoom-pill';
          pill.setAttribute('role', 'button');
          pill.setAttribute('tabindex', '0');

          const slot = momentSlots.get(seg);
          if (colCount > 1 || slot) {
            const colIdx = streams.indexOf(seg.stream);
            const colWidth = 100 / colCount;
            const subIdx = slot ? slot.idx : 0;
            const subCount = slot ? slot.count : 1;
            const subWidth = colWidth / subCount;
            const gap = 0.5;
            pill.style.left = (colIdx * colWidth + subIdx * subWidth + gap / 2) + '%';
            pill.style.right = 'auto';
            pill.style.width = (subWidth - gap) + '%';
          }

          // Determine pill type based on content
          const isGlowSeg = isGlowSegment(seg);
          const hasAudio = seg.types.includes('audio');
          const hasScreen = seg.types.includes('screen');
          const hasMarkdown = seg.types.includes('markdown');
          const hasBrowser = seg.types.includes('browser');
          const hasImage = seg.types.includes('image');
          const isWritten = !isGlowSeg && isWrittenOrUnplaced(seg) && !hasAudio && !hasScreen;
          const isPhotoOnly = !isGlowSeg && hasImage && !hasAudio && !hasScreen && !hasMarkdown && !hasBrowser && !isFolderSegment(seg);
          const isShotOnly = !isGlowSeg && (seg.item?.kind === 'screen_text' || isScreenshotsStream(seg.stream));
          const isFolderSeg = !isGlowSeg && isFolderSegment(seg);
          const isActivityOnly = !isGlowSeg && seg.types.includes('desktop_activity') && !hasAudio && !hasScreen && !hasMarkdown && !hasBrowser && !hasImage;
          const timelineState = segmentTimelineState(seg);
          pill.classList.add('tr-zoom-pill-' + pillKind(seg));
          if (timelineState.kind === 'analyzing') {
            pill.classList.add('tr-zoom-pill-analyzing');
          } else if (timelineState.kind === 'failed') {
            pill.classList.add('tr-zoom-pill-failed');
          } else if (timelineState.kind === 'pending') {
            pill.classList.add('tr-zoom-pill-pending');
          } else if (timelineState.kind === 'empty') {
            pill.classList.add('tr-zoom-pill-empty');
          } else if (timelineState.kind === 'purged') {
            pill.classList.add('tr-zoom-pill-purged');
          } else if (timelineState.kind === 'awaiting') {
            pill.classList.add('tr-zoom-pill-awaiting');
          }
          const isMoment = isShotOnly || isPhotoOnly;
          if (isGlowSeg) {
            pill.innerHTML = GLOW_GLYPH;
          } else if (isShotOnly) {
            pill.classList.add('tr-zoom-pill-shot');
            pill.innerHTML = SCREENSHOT_GLYPH;
          } else if (isPhotoOnly) {
            pill.classList.add('tr-zoom-pill-photo');
            pill.innerHTML = PHOTO_GLYPH;
          } else if (isFolderSeg) {
            pill.classList.add('tr-zoom-pill-folder');
            pill.innerHTML = FOLDER_GLYPH;
          }

          // In select mode the ring marks what is chosen, not what is open.
          if (segPick.on) {
            const picked = segPick.chosen.has(segmentChoiceId(seg));
            pill.classList.toggle('tr-active', picked);
            pill.classList.toggle('tr-picked', picked);
          } else if (selectedSegment && !selectedSegment.locationRow && sameSegmentId(selectedSegment, seg)) {
            pill.classList.add('tr-active');
          }

          pill.style.top = zoomY(visStart) + 'px';
          pill.style.height = Math.max(isMoment || isFolderSeg || isGlowSeg ? 18 : 4, zoomY(visEnd) - zoomY(visStart)) + 'px';
          const duration = Math.round(visEnd - visStart);
          const typeDesc = isGlowSeg ? 'glow' : isFolderSeg ? folderStreamKind : isShotOnly ? screenshotStreamKind : (hasAudio && hasScreen) ? 'audio + screen' : hasAudio ? 'audio' : (hasMarkdown || isWritten) ? 'import' : hasBrowser ? 'pages' : isPhotoOnly ? 'photo' : isActivityOnly ? 'desktop activity' : 'screen';
          const typeLabel = hasAudio && hasScreen && !isShotOnly && !isGlowSeg
            ? window.JournalI18n.render('journal.window.transcripts.kind.audio.and.screen') : segmentTypeLabel(typeDesc);
          const segmentStatusLabel = timelineState.label;
          const statusSuffix = segmentStatusLabel ? ' · ' + segmentStatusLabel : '';
          const ariaStatusSuffix = segmentStatusLabel ? ', ' + segmentStatusLabel : '';
          const itemLabel = isGlowSeg ? '' : importItemLabel(seg);
          const label = isGlowSeg ? glowDeviceLabel(seg.stream) : (itemLabel || humanizeStreamName(seg.stream));
          const omitType = isGlowSeg ? false : (Boolean(itemLabel) || shouldOmitStreamType(seg.stream, typeDesc));
          const typeTitlePart = omitType ? '' : ' · ' + segmentTypeLabel(typeDesc);
          const typeAriaPart = omitType ? '' : ', ' + typeLabel;
          // A screenshot or photo is a moment, not a stretch: its time alone, no length.
          const titleSpan = isMoment ? readerClock(seg.start) : readerSpan(seg.start, seg.end) + ' · ' + window.JournalI18n.render('journal.window.shared.date.format.duration.minute.count', [['quantity', window.JournalI18n.cardinalQuantity(duration)], ['minutes', String(duration)]]);
          const ariaSpan = isMoment ? readerClock(seg.start) : readerSpan(seg.start, seg.end);
          pill.title = itemLabel ? datedImportLabel(itemLabel, titleSpan) + statusSuffix :
            titleSpan + typeTitlePart + ' · ' + label + statusSuffix + ' (' + seg.stream + ')';
          if (itemLabel) pill.setAttribute('aria-label', datedImportLabel(itemLabel, ariaSpan) + ariaStatusSuffix);
          else pill.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.timeline.segment.accessible', [['details', ariaSpan + typeAriaPart + ', ' + label + ariaStatusSuffix]]));
          if (transactionTime(seg)) {
            pill.classList.add('tr-transaction-untimed');
            pill.textContent = transactionTime(seg);
            pill.title = datedImportLabel(label, transactionTime(seg)) + statusSuffix;
            pill.setAttribute('aria-label', pill.title);
          }
          pill.dataset.key = seg.key;
          pill.dataset.stream = seg.stream;
          pill.dataset.showKind = showKind(seg);
          if (dayShowsSwitch() && showFilter !== 'everything' && !shownUnder(seg)) pill.classList.add('tr-show-dim');

          pill.addEventListener('click', () => (segPick.on ? toggleSegPick(seg) : selectSegment(seg)));
          pill.addEventListener('keydown', e => {
            if (e.key === 'Enter' || e.key === ' ') {
              e.preventDefault();
              if (segPick.on) toggleSegPick(seg);
              else selectSegment(seg);
            }
          });
          zoomSegments.appendChild(pill);
        });
      });
      updateMomentBar();
    }

    // A link to one second of a recording: `#<key>/<tab>/<HHMMSS>`, the clock
    // its line shows. The moment stays in the address while that recording is
    // open, and its line is cued once, without playing.
    let linkedMoment = null;
    // The address can also name a message, or a file in one: 'new' until the pane
    // that holds it has brought it into view, then 'shown', so a pane drawn again
    // shows it too. Choosing another entry or closing a list ends it, though the
    // address still names it. The browser's Back to it follows it again.
    let linkedMessage = null;
    // What the owner had open here when another view took the page, until the
    // entry and the day it belongs to are drawn again.
    let left = ctx.place?.entry || null;
    let leftPicks = ctx.place?.picks || null;
    const audioUrl = audio => audio.dataset.audioUrl || audio.dataset.src || '';

    function entryNow() {
      const pane = selectedSegment && tabPanes[activeTab];
      if (!pane) return null;
      return {
        stream: selectedSegment.stream, key: selectedSegment.key, tab: activeTab,
        all: Boolean(pane.querySelector('.tr-entry-more[aria-expanded="true"]')),
        outputs: Array.from(pane.querySelectorAll('.tr-pre-toggle'), (toggle, i) => (toggle.getAttribute('aria-expanded') === 'true' ? i : -1)).filter(i => i >= 0),
        heard: Array.from(pane.querySelectorAll('audio'), audio => ({ url: audioUrl(audio), at: audio.currentTime })).filter(({ url, at }) => url && at > 0),
      };
    }

    // Opens the folds the owner had open and sets each player where it was. It
    // stays paused.
    function putEntryBack(pane, tabId) {
      const was = left;
      if (!was || was.tab !== tabId || !selectedSegment) return;
      left = null;
      if (was.key !== selectedSegment.key || was.stream !== selectedSegment.stream) return;
      if (was.all) pane.querySelector('.tr-entry-more[aria-expanded="false"]')?.click();
      const outputs = pane.querySelectorAll('.tr-pre-toggle');
      was.outputs.forEach(i => outputs[i]?.click());
      pane.querySelectorAll('audio').forEach(audio => {
        const heard = was.heard.find(({ url }) => url === audioUrl(audio));
        if (!heard) return;
        audio._keptSecond = heard.at;
        audio.currentTime = heard.at;
      });
    }

    // Entries chosen to delete are chosen again, once all the day lists is here
    // to find them in. What is no longer listed isn't.
    function putPicksBack() {
      if (!leftPicks || dayLoad !== 'ready' || locationLoad === 'pending') return;
      const kept = new Set(leftPicks);
      leftPicks = null;
      segPick.on = true;
      for (const seg of [...allSegments, ...locationSegments]) {
        if (kept.has(segmentChoiceId(seg))) segPick.chosen.set(segmentChoiceId(seg), seg);
      }
    }

    ctx.keep?.({
      save() {
        const picks = leftPicks || (browser && segPick.on ? [...segPick.chosen.keys()] : null);
        return { state: { entry: left || entryNow(), picks, list: browser?.place() || null }, unfinished: Boolean(picks?.length) };
      },
    });

    // Without room for both (the width in workspace.html), an entry takes the list's
    // place, and a phone's Back then gives the list back.
    const opensAsPage = () => {
      const wrap = document.querySelector('.tr-wrap');
      const { paddingLeft, paddingRight } = getComputedStyle(wrap);
      return { link: wrap.clientWidth - parseFloat(paddingLeft) - parseFloat(paddingRight) < 684 };
    };

    function hashLocation() {
      const [segKey, tab, moment] = window.location.hash.slice(1).split('/', 3);
      return { segKey, tab, moment: /^\d{6}$/.test(moment || '') ? moment : null };
    }

    function linkMoment(seg, clock) {
      linkedMoment = clock ? { key: seg.key, stream: seg.stream, clock, cued: false } : null;
    }

    function momentFor(seg) {
      return linkedMoment && linkedMoment.key === seg.key && linkedMoment.stream === seg.stream
        ? linkedMoment
        : null;
    }

    function segmentLocation(seg, tab) {
      const url = new URL(window.location.href);
      url.searchParams.set('stream', seg.stream);
      const moment = momentFor(seg);
      url.hash = moment ? `${seg.key}/${tab}/${moment.clock}` : `${seg.key}/${tab}`;
      return url.pathname + url.search + url.hash;
    }

    function linkedSegment(key) {
      const stream = new URLSearchParams(window.location.search).get('stream');
      return allSegments.find(segment => segment.key === key && (!stream || segment.stream === stream));
    }

    function selectSegment(seg, updateHash = true, requestedTabId = null, keepMoment = false) {
      const previous = selectedSegment;
      trashLink = null;
      if (left && (left.key !== seg.key || left.stream !== seg.stream)) left = null;
      selectedSegment = seg;
      segmentPicker.value = segmentChoiceId(seg);

      // Keep the detail zoom rail describing the selected segment: when the
      // segment falls outside the current range (e.g. a 00:00 import selected
      // while the rail shows midday), recenter the range to contain it.
      const segStart = parseTime(seg.start);
      const segEnd = parseTime(seg.end);
      const outOfRange = segStart === segEnd
        ? (segStart < range.start || segStart >= range.end)
        : (segStart < range.start || segEnd > range.end);
      if (!browser && !isDateOnlyImport(seg) && outOfRange) {
        const rangeLen = range.end - range.start;
        const segMid = (segStart + segEnd) / 2;
        let newStart = snap(Math.max(timelineStart, segMid - rangeLen / 2));
        newStart = Math.min(newStart, timelineEnd - rangeLen);
        range = { start: newStart, end: newStart + rangeLen };
        renderTimeline();
        updateZoom();
      }

      // Choosing a segment opens another page. Choosing the same one again refines this page.
      const samePair = Boolean(
        previous
        && previous.key === seg.key
        && previous.stream === seg.stream
      );
      if (updateHash) linkedMessage = null;
      if (updateHash) {
        const tab = requestedTabId || (samePair && activeTab ? activeTab : defaultTabForSegment(seg));
        // Choosing another recording leaves the linked moment behind.
        if (!samePair && !keepMoment) linkedMoment = null;
        const url = segmentLocation(seg, tab);
        if (samePair) ctx.history.replace(url);
        else ctx.history.push(url, opensAsPage());
      }

      // Update active state in zoom view
      zoomSegments.querySelectorAll('.tr-zoom-pill').forEach(pill => {
        pill.classList.toggle('tr-active', pillMatchesSegment(pill, seg.key, seg.stream));
      });

      titleEl.textContent = isGlowSegment(seg)
        ? glowHeaderTitle(seg)
        : (importItemLabel(seg) || humanizeStreamName(seg.stream));
      titleEl.title = seg.stream;
      if (copyStreamBtn) copyStreamBtn.style.display = '';
      selectedSegmentZone = null;
      updateSegmentEntryCount(null);
      updateMomentBar();

      // Show delete button when segment is selected
      deleteBtn.classList.add('visible');

      // Load transcript content
      loadSegmentContent(seg, requestedTabId);
      browser?.sync('selection');
    }

    // The pane header carries the selected block's time range; when a pane knows
    // how many entries it rendered, that count sits beside the range so the size
    // of the block is legible before scrolling it.
    function updateSegmentEntryCount(count) {
      if (!selectedSegment) return;
      const rangeLabel = segmentRangeLabel(selectedSegment);
      rangeText.textContent = !isDateOnlyImport(selectedSegment) && Number.isFinite(count) && count > 0
        ? window.JournalI18n.render('journal.window.transcripts.segment.range.entries', [
          ...transcriptCount('entries', count), ['range', rangeLabel],
        ])
        : rangeLabel;
    }

    function setPaneEntryCount(targetEl, count) {
      const tabId = targetEl?.dataset?.tab;
      if (tabId) tabEntryCounts[tabId] = count;
      updateSegmentEntryCount(count);
    }

    // Step through segments with [ ] keys
    function navigateSegment(delta) {
      if (browser) return browser.step(delta);
      if (selectedSegment && selectedSegment.locationRow) return;
      if (allSegments.length === 0) return;
      let currentIdx = selectedSegment
        ? allSegments.findIndex(s => s.key === selectedSegment.key && s.stream === selectedSegment.stream)
        : -1;
      let nextIdx = currentIdx === -1
        ? (delta > 0 ? 0 : allSegments.length - 1)
        : currentIdx + delta;
      if (nextIdx < 0 || nextIdx >= allSegments.length) return;
      // selectSegment recenters the detail zoom range when needed.
      selectSegment(allSegments[nextIdx]);
    }

    // Unified timeline state
    let segmentData = null;
    let currentVideoFiles = {}; // screen jsonl filename -> video URL mapping
    let currentImageFiles = {}; // raw image filename -> image URL mapping
    let activeTab = null;
    let inFlightSegmentRequest = null;
    // Loads the open segment again, when its last read failed.
    let segmentAgain = null;
    let currentSegmentAbort = null;
    let tabPanes = {}; // tabId -> pane element
    let tabEntryCounts = {}; // tabId -> entries rendered in that pane (for the header)
    let screenDecoded = false;
    let analyzePollTimer = null;
    // Polls made, not time passed: a page that rests makes none.
    let analyzePolls = 0;
    let analyzePollModalities = new Set();
    let knownSpeakersPromise = null;
    let knownSpeakers = [];
    let journalPeoplePromise = null;
    let journalPeople = [];
    let activeSpeakerPicker = null;
    const retargetInFlight = new Set();
    const retargetUiState = new Map();
    let paneSpeechReceipt = null;

    function stopAudioElement(audio) {
      if (!audio) return;
      try { audio.pause(); } catch {}
      try { audio.currentTime = 0; } catch {}
    }

    function stopAllAudioIn(root) {
      if (!root || typeof root.querySelectorAll !== 'function') return;
      root.querySelectorAll('audio').forEach(stopAudioElement);
    }

    function hasAudioSpeechSources(data) {
      return Boolean(data && Array.isArray(data.audio_speech?.sources) && data.audio_speech.sources.length > 0);
    }

    function isSpeechSourceWaiting(source) {
      return Boolean(source && (source.wait != null || (source.state && source.state !== 'analyzed' && !source.published_provenance)));
    }

    function isSpeechSourcePlayable(source) {
      return Boolean(
        source
        && source.original_available === true
        && source.audio_file
        && source.in_trash !== true
        && source.wait?.state !== 'missing_original'
      );
    }

    function isLegacyAudioPlayable(data) {
      const dataState = data?.data_state || {};
      return Boolean(
        data?.audio_file
        && !data.granola
        && dataState.audio !== 'purged'
        && dataState.audio !== 'failed_final'
        && modalityReasonCode(data, 'audio') !== 'no_decodable_audio'
      );
    }

    function speechCompositeKey(seg, sourceId) {
      if (!seg || !sourceId) return '';
      return `${day}|${seg.stream}|${seg.key}|${sourceId}`;
    }

    function formatSpeechBytes(bytes) {
      const n = Number(bytes);
      if (!Number.isFinite(n) || n < 0) return '';
      if (n === 0) return '0 MB';
      if (n >= 1e9) return `${window.JournalI18n.decimal(n / 1e9, 1)} GB`;
      if (n >= 1e6) return `${Math.round(n / 1e6)} MB`;
      if (n >= 1e3) return `${Math.round(n / 1e3)} KB`;
      return `${Math.round(n)} B`;
    }

    function audioMimeForUrl(url) {
      const audioExt = (String(url || '').split('?')[0].split('.').pop() || '').toLowerCase();
      return ({ flac: 'audio/flac', m4a: 'audio/mp4', mp4: 'audio/mp4', mp3: 'audio/mpeg', wav: 'audio/wav', gwav: 'audio/wav', ogg: 'audio/ogg', opus: 'audio/ogg' })[audioExt] || '';
    }

    function makeLangSpan(tag, autonym) {
      const span = document.createElement('span');
      if (tag) span.setAttribute('lang', String(tag));
      span.textContent = String(autonym || tag || '');
      return span;
    }

    function renderI18nMarkupInto(target, id, args = [], bindings = {}) {
      const fixedEntries = Object.entries(bindings?.fixed || {});
      const hasElements = Object.keys(bindings?.elements || {}).length > 0;
      if (hasElements && !fixedEntries.length && window.JournalI18n && typeof window.JournalI18n.renderMarkup === 'function') {
        target.replaceChildren(...window.JournalI18n.renderMarkup(id, args, bindings));
        return;
      }
      if (!fixedEntries.length) {
        target.textContent = window.JournalI18n.render(id, args);
        return;
      }
      const fence = '\uFDD0';
      const input = (args || []).map(([k, v]) => [k, typeof v === 'string' ? v.replaceAll(fence, fence + fence) : v]);
      for (let i = 0; i < fixedEntries.length; i += 1) {
        input.push([fixedEntries[i][0], `${fence}${i}\uFDD1`]);
      }
      const rendered = window.JournalI18n.render(id, input);
      const parts = [];
      const tokenRe = /\uFDD0(?:\uFDD0|(\d+)\uFDD1)/g;
      let pos = 0;
      for (const match of rendered.matchAll(tokenRe)) {
        if (match.index > pos) parts.push(document.createTextNode(rendered.slice(pos, match.index)));
        if (match[1] === undefined) {
          parts.push(document.createTextNode(fence));
        } else {
          const proto = fixedEntries[Number(match[1])][1];
          const span = document.createElement('span');
          const langAttr = proto && typeof proto.getAttribute === 'function' ? proto.getAttribute('lang') : null;
          if (langAttr) span.setAttribute('lang', langAttr);
          span.textContent = proto ? String(proto.textContent || '') : '';
          parts.push(span);
        }
        pos = match.index + match[0].length;
      }
      if (pos < rendered.length) parts.push(document.createTextNode(rendered.slice(pos)));
      target.replaceChildren(...parts);
    }

    function renderSpeechLink(href, labelId, extraRole = null) {
      const a = document.createElement('a');
      a.className = 'tr-state-link';
      a.setAttribute('href', href);
      if (extraRole) a.setAttribute('data-role', extraRole);
      a.textContent = window.JournalI18n.render(labelId);
      return a;
    }

    function selectLocationSegment(seg, updateHash = true, { recenter = false } = {}) {
      const previous = selectedSegment;
      trashLink = null;
      selectedSegment = { ...seg, locationRow: true };
      segmentPicker.value = '';

      // Recenter the detail zoom rail around the linked location reading's start
      // time (ignoring any raw duration/end) when arriving via a deep link from Map
      // so the detail timeline is not stuck at another hour.
      const segStart = recenter ? parseTime(seg.start) : NaN;
      if (Number.isFinite(segStart)) {
        if (segStart < timelineStart || segStart >= timelineEnd) {
          timelineStart = Math.min(timelineStart, Math.max(0, Math.floor((segStart - BUFFER) / 60) * 60));
          timelineEnd = Math.max(timelineEnd, Math.min(1440, Math.ceil((segStart + BUFFER) / 60) * 60));
          timeline.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.timeline.day.range', [['start_time', clockLabel(timelineStart)], ['end_time', clockLabel(timelineEnd)]]));
          ppm = height / (timelineEnd - timelineStart);
          buildGrid();
          resizeOverviewIndicators();
          // Body events were clipped to the old bounds when first drawn.
          renderBodyEvents(dayBodyWindow);
          renderLegend();
          if (updateNowPosition) updateNowPosition();
        }
        if (segStart < range.start || segStart >= range.end) {
          const rangeLen = range.end - range.start;
          let newStart = snap(Math.max(timelineStart, segStart - rangeLen / 2));
          newStart = Math.min(newStart, timelineEnd - rangeLen);
          range = { start: newStart, end: newStart + rangeLen };
          renderTimeline();
          updateZoom();
        }
      }

      if (updateHash) {
        const tab = browser ? 'transcript' : activeTab || 'transcript';
        const samePair = previous
          && previous.key === seg.key
          && previous.stream === seg.stream;
        // Choosing another recording leaves the linked moment behind.
        if (!samePair) linkedMoment = null;
        const url = segmentLocation(seg, tab);
        if (samePair) ctx.history.replace(url);
        else ctx.history.push(url, opensAsPage());
      }

      zoomSegments.querySelectorAll('.tr-zoom-pill').forEach(pill => {
        pill.classList.remove('tr-active');
      });

      titleEl.textContent = importItemLabel(seg) || humanizeStreamName(seg.stream);
      titleEl.title = seg.stream;
      if (copyStreamBtn) copyStreamBtn.style.display = '';
      selectedSegmentZone = null;
      rangeText.textContent = readerClock(seg.start);
      deleteBtn.classList.add('visible');
      updateMomentBar();

      loadSegmentContent(selectedSegment);
      browser?.sync('selection');
    }

    function loadSegmentContent(seg, requestedTabId = null) {
      segmentAgain = null;
      closeSpeakerPicker({ restoreFocus: false });
      const fresh = !!currentSegmentAbort;
      currentSegmentAbort?.abort();
      stopAnalyzePoller();
      currentSegmentAbort = new AbortController();
      const signal = currentSegmentAbort.signal;
      const segmentToken = seg.key;

      // Move group navigation out of the pane before discarding its DOM.
      if (browser) browser.resetFilm();
      // Clear old data, videos, tabs, and show loading message immediately
      stopAllAudioIn(panel);
      retargetUiState.clear();
      paneSpeechReceipt = null;
      segmentData = null;
      currentVideoFiles = {};
      currentImageFiles = {};
      tabPanes = {};
      tabEntryCounts = {};
      activeTab = null;
      glowExpandedBursts = new Set();
      glowLastItemsJson = '';
      inFlightSegmentRequest = {
        key: seg.key,
        stream: seg.stream,
        tab: requestedTabId || defaultTabForSegment(seg),
      };
      screenDecoded = false;
      frameCapture.clear();
      tabsContainer.classList.remove('visible');
      tabsContainer.innerHTML = '';
      clearDamagedNotice();
      warningNotice.classList.remove('visible');
      panel.innerHTML = window.SurfaceState.loading({ text: window.JournalI18n.render('journal.window.transcripts.text.loading.segment'), busy: false });
      panel.classList.add('loading');

      return dayRead(`/app/transcripts/api/segment/${day}/${seg.stream}/${seg.key}`, { signal, fresh })
        .then(data => {
          if (signal.aborted) return null;
          if (data.transaction || data.trash) return data;
          const bodyPromise = isBodySummarySegment(seg)
            ? fetchDayBodyWindow(signal)
            : fetchSegmentBodyWindow(seg, signal, data.capture_zone);
          return bodyPromise
            .then(bodyWindow => ({ ...data, body_window: bodyWindow }))
            .catch(() => data);
        })
        .then(data => {
          if (signal.aborted || !selectedSegment || selectedSegment.key !== segmentToken || selectedSegment.stream !== seg.stream) {
            return;
          }
          panel.classList.remove('loading');
          if (data && data.trash && !data.media) {
            showSelectedTrash(seg, data.trash);
            return;
          }
          renderLoadedSegmentData(data, requestedTabId);
          if (data.transaction && data.data_state.transaction === 'pending') startAnalyzePoller(['transaction']);
          if (isGlowDetail(data)) {
            if (data.data_state?.glow) {
              applySegmentDataState(data.data_state, data.processing_reason_code);
            }
            const glowState = data.data_state?.glow;
            const hasPending = glowState === 'pending'
              || glowState === 'analyzing'
              || (data.glow?.items || []).some(item => item && item.state === 'pending');
            if (hasPending) {
              startAnalyzePoller(['glow']);
            }
          } else if (!isLocationOnlySegment(data)) {
            const analyzing = currentAnalyzingModalities(data.data_state || {});
            if (analyzing.length > 0) {
              startAnalyzePoller(analyzing);
            }
          }
        })
        .catch(err => {
          if (err.name === 'AbortError') {
            return;
          }
          if (signal.aborted || !selectedSegment || selectedSegment.key !== segmentToken || selectedSegment.stream !== seg.stream) {
            return;
          }
          panel.classList.remove('loading');
          tabsContainer.classList.remove('visible');
          tabsContainer.innerHTML = '';
          panel.innerHTML = window.SurfaceState.error({
            heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.couldn.t.load.this.segment'),
            desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.something.went.wrong.loading.the.transcript'),
            retry: true
          });
          segmentAgain = () => loadSegmentContent(seg, requestedTabId);
          panel.querySelector('.surface-state-retry')?.addEventListener('click', segmentAgain);
        });
    }

    function prepareScreenFrames(data, targetEl, segmentToken, signal) {
      if (screenDecoded) {
        return Promise.resolve();
      }

      const isStaleSegment = () => !selectedSegment || selectedSegment.key !== segmentToken;
      if (isStaleSegment()) {
        return Promise.resolve();
      }

      currentVideoFiles = data.video_files || {};
      currentImageFiles = data.image_files || {};

      const nonBasicByVideo = new Map();
      (data.chunks || []).forEach(chunk => {
        if (chunk.type !== 'screen') return;
        frameCapture.noteFrameTime(getVideoUrlForChunk(chunk), chunk.source_ref?.frame_id, chunk.source_ref?.offset);
        if (chunk.basic === true) return;
        const filename = chunk.source_ref?.filename;
        const frameId = chunk.source_ref?.frame_id;
        if (!filename || !frameId) return;
        if (!nonBasicByVideo.has(filename)) {
          nonBasicByVideo.set(filename, new Set());
        }
        nonBasicByVideo.get(filename).add(frameId);
      });

      const totalFrames = Array.from(nonBasicByVideo.values()).reduce(
        (sum, frames) => sum + frames.size,
        0
      );
      const perVideoProgress = new Map();
      let lastStatusUpdate = 0;

      const updateLoadingStatus = (done) => {
        if (isStaleSegment()) return;
        const statusEl = targetEl.querySelector('[data-role="loading-status"]');
        if (!statusEl) return;
        if (!totalFrames) {
          statusEl.textContent = window.JournalI18n.render('journal.window.transcripts.visible.text.loading.screen.entries');
          return;
        }
        const decoded = Array.from(perVideoProgress.values()).reduce((sum, count) => sum + count, 0);
        const pct = Math.min(100, Math.round((decoded / totalFrames) * 100));
        statusEl.textContent = done
          ? window.JournalI18n.render('journal.window.transcripts.visible.text.rendering.screen.entries')
          : window.JournalI18n.render('journal.window.transcripts.media.frames.decoding', [...transcriptCount('decoded', decoded), ...transcriptCount('total', totalFrames), ['percent', String(pct)]]);
      };

      const makeProgressHandler = (videoUrl) => (count) => {
        if (isStaleSegment()) return;
        const now = Date.now();
        perVideoProgress.set(videoUrl, count);
        if (now - lastStatusUpdate > 150) {
          lastStatusUpdate = now;
          updateLoadingStatus(false);
        }
      };

      updateLoadingStatus(false);

      const decodeJobs = [];
      Object.entries(currentVideoFiles).forEach(([filename, url]) => {
        const frameIds = Array.from(nonBasicByVideo.get(filename) || []);
        if (frameIds.length > 0) {
          decodeJobs.push(
            frameCapture.prefetchThumbnails(
              url,
              frameIds,
              makeProgressHandler(url),
              signal
            )
          );
        }
      });

      if (decodeJobs.length === 0) {
        screenDecoded = true;
        return Promise.resolve();
      }

      return Promise.all(decodeJobs)
        .then(() => {
          if (isStaleSegment()) return;
          screenDecoded = true;
          updateLoadingStatus(true);
        })
        .catch(() => {
          if (isStaleSegment()) return;
          screenDecoded = true;
          updateLoadingStatus(true);
        });
    }

    // A tab has something to show: entries of its own, or word that they are
    // still on their way, failed, or were removed.
    function tabHolds(data, modality) {
      const state = data.data_state?.[modality];
      return Boolean(state) && (!['analyzed', 'empty'].includes(state)
        || (data.chunks || []).some(chunk => chunk.type === modality));
    }

    // The transcript tab gathers every kind of entry, so it is worth its place
    // only when it says more than the photos tab beside it.
    function transcriptTabHolds(data) {
      if (isBodySummarySegment() || data.folder_activity || data.granola || data.social_items?.length > 0
        || hasAudioSpeechSources(data) || isLegacyAudioPlayable(data)) return true;
      const chunks = data.chunks || [];
      return chunks.length > 0
        ? chunks.some(chunk => chunk.type !== 'image' || !data.data_state?.image)
        : Object.values(data.data_state || {}).some(state => state && state !== 'analyzed');
    }

    function buildTabBar(data) {
      tabsContainer.innerHTML = '';
      tabsContainer.setAttribute('role', 'tablist');
      tabsContainer.classList.remove('visible');
      panel.innerHTML = '';
      tabPanes = {};
      tabEntryCounts = {};
      activeTab = null;
      screenDecoded = false;

      if (data.transaction) return;

      const addTab = (tabId, label) => {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'tr-tab';
        btn.dataset.tab = tabId;
        btn.textContent = label;
        btn.setAttribute('role', 'tab');
        btn.id = 'tr-tab-' + tabId;
        btn.setAttribute('aria-selected', 'false');
        btn.setAttribute('aria-controls', 'tr-tabpanel-' + tabId);
        btn.setAttribute('tabindex', '-1');
        btn.addEventListener('click', () => activateTab(tabId));
        tabsContainer.appendChild(btn);
      };

      const dataState = data.data_state || {};
      if (isGlowDetail(data)) {
        const items = Array.isArray(data.glow?.items) ? data.glow.items : [];
        const hasAudio = Boolean(data.parts?.audio) || items.some(item => item && item.modality === 'voice');
        const hasFrames = Boolean(data.parts?.camera_frames) || items.some(item => item && item.modality === 'frame');
        if (!hasAudio && !hasFrames) {
          tabsContainer.classList.remove('visible');
          return;
        }
        addTab('glow', window.JournalI18n.render('journal.window.transcripts.glow.label'));
        if (hasAudio) {
          addTab('audio', window.JournalI18n.render('journal.window.transcripts.visible.text.audio'));
        }
        if (hasFrames) {
          addTab('frames', window.JournalI18n.render('journal.window.transcripts.glow.tab.frames'));
        }
        tabsContainer.classList.add('visible');
        return;
      }
      const hasSpeechAudio = hasAudioSpeechSources(data);
      const isStandalonePhoto = isPhotoSegment(selectedSegment)
        && !dataState.audio
        && !hasSpeechAudio
        && !dataState.screen
        && !dataState.browser
        && (data.signals?.events || []).length === 0
        && Object.keys(data.md_files || {}).length === 0;
      if (isStandalonePhoto) {
        tabsContainer.classList.remove('visible');
        return;
      }
      const isActivityOnlyFolder = Boolean(data.folder_activity && data.folder_activity.activity_only)
        && !dataState.audio
        && !hasSpeechAudio
        && !dataState.screen
        && !dataState.image
        && !dataState.browser
        && (data.signals?.events || []).length === 0
        && Object.keys(data.md_files || {}).every(stem => stem === 'screen_text');
      if (isActivityOnlyFolder) {
        tabsContainer.classList.remove('visible');
        return;
      }
      const readsAsItem = isDateOnlyImport(selectedSegment) || isWrittenOrUnplaced(selectedSegment);
      const itemTabLabel = readsAsItem ? importItemLabel(selectedSegment) : '';
      addTab('transcript', itemTabLabel || window.JournalI18n.render('journal.window.transcripts.tab.transcript'));
      // A Granola meeting brings words, not sound: there is no audio to show.
      if ((hasSpeechAudio || isLegacyAudioPlayable(data) || tabHolds(data, 'audio')) && !data.granola) {
        addTab('audio', window.JournalI18n.render('journal.window.transcripts.visible.text.audio'));
      }
      if (tabHolds(data, 'screen')) {
        addTab('screen', window.JournalI18n.render('journal.window.transcripts.visible.text.screen'));
      }
      if (tabHolds(data, 'image')) {
        addTab('image', window.JournalI18n.render('journal.window.transcripts.kind.photos'));
      }
      if (tabHolds(data, 'browser')) {
        addTab('browser', window.JournalI18n.render('journal.window.transcripts.kind.pages'));
      }
      if ((data.signals?.events || []).length > 0) {
        addTab('signals', window.JournalI18n.render('journal.window.transcripts.tab.signals'));
      }

      const mdStems = Object.keys(data.md_files || {})
        .filter(stem => String((stem === 'sense' && data.sense_display) || data.md_files[stem] || '').trim())
        .sort((a, b) => a.localeCompare(b));
      // Search already names these. One without a name here keeps its own.
      const mdLabels = {
        activity: 'journal.window.search.agent.activity',
        documents: 'journal.window.search.agent.documents',
        objects: 'journal.window.search.agent.objects',
        screen_text: 'journal.window.transcripts.tab.screen.text',
        sense: data.sense_display ? 'journal.window.transcripts.tab.names' : 'journal.window.search.agent.sense',
        topics: 'journal.window.search.agent.topics',
      };
      mdStems.forEach(stem => {
        addTab(`md-${stem}`, Object.hasOwn(mdLabels, stem) ? window.JournalI18n.render(mdLabels[stem]) : stem);
      });

      // An entry always keeps one tab, even with nothing in it.
      if (!readsAsItem && !transcriptTabHolds(data) && tabsContainer.children.length > 1) {
        tabsContainer.querySelector('.tr-tab').remove();
      }

      if (!readsAsItem || tabsContainer.children.length > 1) {
        tabsContainer.classList.add('visible');
      }
    }

    function activateTab(tabId) {
      if (!segmentData || tabId === activeTab) {
        return;
      }
      // Another tab than the one left open: the owner's choice, or that one is gone.
      if (left && left.tab !== tabId) left = null;

      tabsContainer.querySelectorAll('.tr-tab').forEach(tab => {
        const isActive = tab.dataset.tab === tabId;
        tab.classList.toggle('active', isActive);
        tab.setAttribute('aria-selected', String(isActive));
        tab.setAttribute('tabindex', isActive ? '0' : '-1');
      });

      let pane = tabPanes[tabId];
      Object.values(tabPanes).forEach(existingPane => {
        if (existingPane !== pane) stopAllAudioIn(existingPane);
        existingPane.classList.remove('active');
      });
      if (!pane) {
        pane = document.createElement('div');
        pane.className = 'tr-tab-pane';
        pane.dataset.tab = tabId;
        pane.setAttribute('role', 'tabpanel');
        pane.setAttribute('tabindex', '0');
        pane.id = 'tr-tabpanel-' + tabId;
        if (tabsContainer.querySelector(`#tr-tab-${tabId}`)) {
          pane.setAttribute('aria-labelledby', 'tr-tab-' + tabId);
        }
        panel.appendChild(pane);
        tabPanes[tabId] = pane;

        if (segmentData.transaction) {
          pane.removeAttribute('role');
          renderTransactions(segmentData, pane);
        } else if (isGlowDetail(segmentData)) {
          if (tabId === 'glow') {
            if (!tabsContainer.classList.contains('visible')) {
              pane.removeAttribute('role');
              pane.removeAttribute('aria-labelledby');
            }
            renderGlowTimeline(segmentData, pane);
          } else if (tabId === 'audio') {
            renderGlowAudioTab(segmentData, pane);
          } else if (tabId === 'frames') {
            renderGlowFramesTab(segmentData, pane);
          }
        } else if (tabId === 'transcript') {
          const readsAsItem = isDateOnlyImport(selectedSegment) || isWrittenOrUnplaced(selectedSegment);
          if (readsAsItem && !tabsContainer.classList.contains('visible')) {
            pane.removeAttribute('role');
            pane.removeAttribute('aria-labelledby');
          }
          // Messages and an unplaced conversation keep their turns even
          // when they read by date; a note or document is filed text.
          if (segmentData.folder_activity) {
            if (!tabsContainer.classList.contains('visible')) {
              pane.removeAttribute('role');
              pane.removeAttribute('aria-labelledby');
            }
            renderFolderSegment(segmentData, pane);
          } else if (Array.isArray(segmentData.social_items) && segmentData.social_items.length > 0) {
            if (!tabsContainer.classList.contains('visible')) {
              pane.removeAttribute('role');
              pane.removeAttribute('aria-labelledby');
            }
            renderSocialSegment(segmentData, pane);
          } else if (isDateOnlyImport(selectedSegment) && !isWrittenOrUnplaced(selectedSegment)) {
            renderFiledText(segmentData, pane);
          } else {
            renderSegmentTimeline(segmentData, true, true, pane, true, true);
          }
        } else if (tabId === 'audio') {
          renderSegmentTimeline(segmentData, true, false, pane, false, false);
        } else if (tabId === 'screen') {
          const segmentToken = selectedSegment?.key;
          pane.innerHTML = window.SurfaceState.loading({ text: window.JournalI18n.render('journal.window.transcripts.text.loading.screen.entries'), busy: false });
          prepareScreenFrames(
            segmentData,
            pane,
            segmentToken,
            currentSegmentAbort?.signal
          )
            .then(() => {
              if (!selectedSegment || selectedSegment.key !== segmentToken) {
                return;
              }
              if (tabPanes[tabId] !== pane) {
                return;
              }
              renderSegmentTimeline(segmentData, false, true, pane, false, false);
              if (pane._returnTo && activeTab === tabId) contentEl.scrollTop = pane._returnTo;
              if (browser && activeTab === tabId && linkedMoment && !linkedMoment.cued) {
                browser.revealMoment(pane, linkedMoment, revealBoundedEntry);
              }
              if (activeTab === tabId) putEntryBack(pane, tabId);
            })
            .catch(() => {
              if (!selectedSegment || selectedSegment.key !== segmentToken) {
                return;
              }
              if (tabPanes[tabId] !== pane) {
                return;
              }
              pane.innerHTML = window.SurfaceState.error({
                heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.couldn.t.load.screen.entries'),
                desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.something.went.wrong.decoding.the.screen')
              });
            });
        } else if (tabId === 'image') {
          renderSegmentTimeline(segmentData, false, false, pane, false, true);
        } else if (tabId === 'browser') {
          renderSegmentTimeline(segmentData, false, false, pane, true, false);
        } else if (tabId === 'signals') {
          renderSignalsTab(segmentData, pane);
        } else if (tabId.startsWith('md-')) {
          const stem = tabId.slice(3);
          const content = (stem === 'sense' && segmentData.sense_display) || (segmentData.md_files || {})[stem] || '';
          pane.innerHTML = `<div class="tr-md-content">${window.AppServices.renderMarkdown(content, { literalValues: stem === 'screen_text' })}</div>`;
          if (stem === 'screen_text') trimHeadingMilliseconds(pane);
        }
      }

      pane.classList.add('active');
      collapseLongPreBlocks(pane);
      // A link's moment was cued while this pane was still hidden.
      if (browser) {
        contentEl.scrollTop = 0;
        browser.placeFilm();
        if (tabId === 'md-screen_text') browser.indexMinutes(pane, revealBoundedEntry);
      }
      if (browser && linkedMoment && !linkedMoment.cued && tabId !== 'screen') {
        browser.revealMoment(pane, linkedMoment, revealBoundedEntry);
      }
      if (linkedMoment?.reveal?.pane === pane) {
        if (browser) browser.scrollToEntry(linkedMoment.reveal.entry);
        else linkedMoment.reveal.entry.scrollIntoView({ block: 'center' });
        linkedMoment.reveal = null;
      }
      if (linkedMessage === 'new' && pane._linked) {
        linkedMessage = 'shown';
        // The shell puts a kept place back where it was.
        if (!left) pane._linked.scrollIntoView({ block: 'start' });
      }
      if (tabId !== 'screen') putEntryBack(pane, tabId);
      // A cached pane is not re-rendered, so restore the count it reported.
      updateSegmentEntryCount(tabEntryCounts[tabId] ?? null);
      activeTab = tabId;
      if (selectedSegment) {
        ctx.history.replace(segmentLocation(selectedSegment, tabId));
      }
    }

    function formatAudioDuration(seconds) {
      const totalSeconds = Math.round(Number(seconds) || 0);
      if (totalSeconds <= 0) return '';

      const secs = totalSeconds % 60;
      const minutes = Math.floor(totalSeconds / 60) % 60;
      const hours = Math.floor(totalSeconds / 3600);
      if (hours > 0) {
        return `${hours}:${String(minutes).padStart(2, '0')}:${String(secs).padStart(2, '0')}`;
      }
      return `${minutes}:${String(secs).padStart(2, '0')}`;
    }

    function renderAnalyzeButton(modality, label) {
      const title = BTN_TITLE(modality);
      return `<button type="button" class="tr-analyze-action" data-modality="${escapeHtml(modality)}" aria-label="${escapeHtml(title)}" title="${escapeHtml(title)}">${escapeHtml(label)}</button>`;
    }

    function renderTrashSegmentButton() {
      const label = window.JournalI18n.render('journal.window.transcripts.state.action.move.to.trash');
      return `<button type="button" class="tr-trash-segment-action">${escapeHtml(label)}</button>`;
    }

    function renderFailedDataState(modality) {
      const heading = modality === 'audio'
        ? window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.audio')
        : modality === 'screen'
          ? window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.screen')
          : dataStateCopy(modality, 'failed');
      return `<div class="surface-state surface-state--error" role="alert" data-state="failed">`
        + `<div class="surface-state-icon" aria-hidden="true">${emptyIconForModality(modality)}</div>`
        + `<h2 class="surface-state-heading">${escapeHtml(heading)}</h2>`
        + `<p class="surface-state-desc">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.analysis.errored.for.this.segment')}</p>`
        + `<div class="surface-state-action">${renderAnalyzeButton(modality, BTN_LABEL_FAILED)}</div>`
        + `</div>`;
    }

    function renderFailedFinalDataState(modality, data) {
      const reason = modalityReasonCode(data, modality);
      const isCorrupt = reason === 'corrupt_input';
      const heading = isCorrupt
        ? window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.final')
        : window.JournalI18n.render('journal.window.transcripts.analysis.state.failed.other');
      let descKey;
      if (isCorrupt) {
        descKey = modality === 'audio'
          ? 'journal.window.transcripts.state.failed.final.audio.desc'
          : modality === 'screen'
            ? 'journal.window.transcripts.state.failed.final.screen.desc'
            : 'journal.window.transcripts.state.failed.final.other.desc';
      } else if (reason === 'no_audio_stream') {
        descKey = 'journal.window.transcripts.state.failed.final.no.audio.stream.desc';
      } else {
        descKey = 'journal.window.transcripts.state.failed.final.exhausted.desc';
      }
      const backupLabel = window.JournalI18n.render('journal.window.transcripts.state.action.open.backup');
      return `<div class="surface-state surface-state--error" role="alert" data-state="failed_final">`
        + `<div class="surface-state-icon" aria-hidden="true">${emptyIconForModality(modality)}</div>`
        + `<h2 class="surface-state-heading">${escapeHtml(heading)}</h2>`
        + `<p class="surface-state-desc">${window.JournalI18n.renderHtml(descKey)}</p>`
        + `<div class="surface-state-action tr-state-actions">`
        + renderTrashSegmentButton()
        + `<a class="tr-state-link" href="/app/health/#backup">${escapeHtml(backupLabel)}</a>`
        + `</div>`
        + `</div>`;
    }

    function renderEmptyDataState(modality, data) {
      const icon = emptyIconForModality(modality);
      const reason = modalityReasonCode(data, modality);
      if (modality === 'audio' && reason === 'no_decodable_audio') {
        return window.SurfaceState.empty({
          icon,
          heading: window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.no.audio'),
          desc: window.JournalI18n.render('journal.window.transcripts.state.empty.no.audio.desc'),
          action: renderTrashSegmentButton()
        });
      }
      if (modality === 'screen' && reason === 'no_decodable_frames') {
        return window.SurfaceState.empty({
          icon,
          heading: window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.no.frames'),
          desc: window.JournalI18n.render('journal.window.transcripts.state.empty.no.frames.desc'),
          action: renderTrashSegmentButton()
        });
      }
      if (modality === 'audio') {
        return window.SurfaceState.empty({
          icon,
          heading: window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.no.speech'),
          desc: window.JournalI18n.render('journal.window.transcripts.state.empty.no.speech.desc')
        });
      }
      if (modality === 'screen') {
        return window.SurfaceState.empty({
          icon,
          heading: window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.screen'),
          desc: window.JournalI18n.render('journal.window.transcripts.state.empty.screen.desc')
        });
      }
      if (modality === 'image') {
        return window.SurfaceState.empty({
          icon,
          heading: window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.image'),
          desc: window.JournalI18n.render('journal.window.transcripts.state.empty.image.desc')
        });
      }
      return window.SurfaceState.empty({
        icon,
        heading: window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.other'),
        desc: window.JournalI18n.render('journal.window.transcripts.state.empty.other.desc')
      });
    }

    // A missing original a trash item holds: the reason says so, and the way to
    // the trash goes with it, where it can be recovered until it's erased.
    const MEDIA_TRASH_COPY = Object.freeze({
      link: window.JournalI18n.render('journal.window.transcripts.media.trash.copy.link.open.trash'),
      desc: window.JournalI18n.render('journal.window.transcripts.media.trash.copy.desc.you.can.recover.it.there.until')
    });

    function mediaInTrash(data, modality) {
      return data?.media_removal?.[modality + '_in_trash'] === true;
    }

    function mediaMissingUnrecorded(data, modality) {
      return data?.media_removal?.[modality + '_missing_unrecorded'] === true;
    }

    function mediaTrashLink() {
      return `<a href="/app/settings#trash" data-role="media-open-trash">${escapeHtml(MEDIA_TRASH_COPY.link)}</a>`;
    }

    function renderDataStateAffordance(modality, state, data) {
      const icon = emptyIconForModality(modality);
      if (state === 'pending') {
        const metadata = [];
        if (modality === 'audio') {
          const duration = formatAudioDuration(data.duration);
          if (duration) metadata.push(window.JournalI18n.render('journal.window.transcripts.media.pending.duration', [['value', duration]]));
        }
        const size = formatSize(data.media_sizes?.[modality]);
        if (size) metadata.push(window.JournalI18n.render('journal.window.transcripts.media.pending.raw.media', [['value', size]]));
        return window.SurfaceState.empty({
          icon,
          heading: dataStateCopy(modality, 'pending'),
          desc: metadata.join(' · '),
          action: renderAnalyzeButton(modality, BTN_LABEL_PENDING)
        });
      }
      // Nothing to press: only speech in its language can move it.
      if (state === 'waiting_for_language') {
        return window.SurfaceState.empty({ icon, heading: modalityStateLabel(modality, state) });
      }
      if (state === 'analyzing') {
        const label = modality === 'image' ? dataStateCopy(modality, 'analyzing') : ANALYZING_LABEL;
        return `<div class="surface-state surface-state--loading tr-analyzing-state" role="status">`
          + `<div class="surface-state-spinner" aria-hidden="true"></div>`
          + `<span class="surface-state-text">${escapeHtml(label)}</span>`
          + `<span class="surface-state-still" data-role="still-working" aria-hidden="true">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.still.working')}</span>`
          + `</div>`;
      }
      if (state === 'empty') {
        return renderEmptyDataState(modality, data);
      }
      if (state === 'failed_final') {
        return renderFailedFinalDataState(modality, data);
      }
      if (state === 'failed') {
        return renderFailedDataState(modality);
      }
      if (state === 'purged') {
        const inTrash = mediaInTrash(data, modality);
        return window.SurfaceState.empty({
          icon,
          heading: data.media_removal[modality],
          desc: inTrash ? MEDIA_TRASH_COPY.desc : '',
          action: inTrash ? mediaTrashLink() : ''
        });
      }
      return '';
    }

    // Work still owed beside entries that are already there. It never offers
    // what a finished or lost state offers, which reaches the whole recording,
    // and leaves out sizes and lengths, which cover the finished files too.
    function renderOwedCard(modality, data) {
      const state = data.data_state?.[modality];
      if (state === 'failed') {
        return window.SurfaceState.empty({
          icon: emptyIconForModality(modality),
          heading: dataStateCopy(modality, 'failed'),
          action: renderAnalyzeButton(modality, BTN_LABEL_FAILED)
        });
      }
      if (state !== 'pending' && state !== 'analyzing') return '';
      return renderDataStateAffordance(modality, state, { ...data, duration: 0, media_sizes: {} });
    }

    // A file lost for good beside entries from the same recording. Its own card
    // offers what reaches the whole recording, so this only says it.
    function renderLostPart(modality, data) {
      if (data.data_state?.[modality] !== 'failed_final') return '';
      const key = modality === 'audio'
        ? 'journal.window.transcripts.state.failed.final.audio.part'
        : 'journal.window.transcripts.state.failed.final.screen.part';
      return `<div class="tr-purge-notice" role="presentation" data-role="lost-part">${window.JournalI18n.renderHtml(key)}</div>`;
    }

    function tabExists(tabId) {
      return [...tabsContainer.querySelectorAll('.tr-tab')].some(tab => tab.dataset.tab === tabId);
    }

    // The tab an entry opens on: the one asked for, else its usual one, else
    // the first it has.
    function tabToOpen(requestedTabId, data) {
      const usual = defaultTabForSegment(selectedSegment, data);
      return [requestedTabId, usual].find(tabId => tabId && tabExists(tabId))
        || tabsContainer.querySelector('.tr-tab')?.dataset.tab || usual;
    }

    function isLocationOnlySegment(data) {
      if (selectedSegment && selectedSegment.locationRow) return true;
      if (!data || data.holds_location !== true) return false;
      if (hasAudioSpeechSources(data)) return false;
      const ds = data.data_state || {};
      return !ds.audio && !ds.screen && !ds.image && !ds.markdown && !ds.browser;
    }

    function locationMapHref(seg) {
      const target = new URLSearchParams({ stream: seg.stream, segment: seg.key });
      return `/app/map/${encodeURIComponent(day)}#${target}`;
    }

    function renderLocationOnlyDetail() {
      const mapHref = locationMapHref(selectedSegment);
      panel.innerHTML = `
        <div class="tr-location-only-detail" data-location-only="true">
          <div class="surface-state surface-state--empty">
            <div class="surface-state-icon" aria-hidden="true">${window.ConveyIcons.svg('map-pin')}</div>
            <h2 class="surface-state-heading">${escapeHtml(locationName(selectedSegment))}</h2>
            <p class="tr-location-map-back"><a class="tr-location-map-link" href="${escapeHtml(mapHref)}">${window.JournalI18n.renderHtml('journal.window.transcripts.link.label.open.in.map')}</a></p>
          </div>
        </div>
      `;
    }

    function renderFiledText(data, target) {
      const parts = (data.chunks || [])
        .filter(chunk => chunk.type === 'markdown')
        .map(chunk => window.AppServices.renderMarkdown(chunk.markdown))
        .filter(Boolean);
      if (!parts.length) {
        target.textContent = window.JournalI18n.render('journal.window.shared.import.item.text.unavailable');
        return;
      }
      target.innerHTML = `<div class="tr-md-content">${parts.join('')}</div>`;
    }

    const FOLDER_VERB_KEYS = {
      added: 'journal.window.transcripts.folder.verb.added',
      edited: 'journal.window.transcripts.folder.verb.edited',
      revised: 'journal.window.transcripts.folder.verb.revised',
      renamed: 'journal.window.transcripts.folder.verb.renamed',
      removed: 'journal.window.transcripts.folder.verb.removed',
    };

    const FOLDER_KIND_LABELS = {
      notes: 'journal.window.sources.folders.kind.notes',
      documents: 'journal.window.sources.folders.kind.documents',
      transcripts: 'journal.window.sources.folders.kind.transcripts',
      screenshots: 'journal.window.sources.folders.kind.screenshots',
      photos: 'journal.window.sources.folders.kind.photos',
    };

    function formatFolderSummary(fa) {
      const total = Number(fa.file_count || 0);
      const content = Number(fa.content_count || 0);
      const details = Number(fa.details_only_count || 0);
      if (total <= 0) return '';
      if (total === 1) {
        return content > 0
          ? window.JournalI18n.render('journal.window.transcripts.folder.summary.one.content')
          : window.JournalI18n.render('journal.window.transcripts.folder.summary.one.details');
      }
      if (details === 0) {
        return window.JournalI18n.render('journal.window.transcripts.folder.summary.all.content', [['count', String(total)]]);
      }
      if (content === 0) {
        return window.JournalI18n.render('journal.window.transcripts.folder.summary.all.details', [['count', String(total)]]);
      }
      return window.JournalI18n.render('journal.window.transcripts.folder.summary.mixed', [
        ['count', String(total)],
        ['content', String(content)],
        ['details', String(details)],
      ]);
    }

    function renderFolderSegment(data, target) {
      const fa = data.folder_activity;
      target.textContent = '';
      if (!fa) return;

      const wrap = document.createElement('div');
      wrap.className = 'tr-folder-view';
      wrap.dataset.folderActivityOnly = fa.activity_only ? 'true' : 'false';

      // Segment summary & optional facet chip
      const summaryText = formatFolderSummary(fa);
      if (fa.facet || summaryText) {
        const metaRow = document.createElement('div');
        metaRow.className = 'tr-folder-meta';
        if (fa.facet && fa.facet.title) {
          const chip = document.createElement('span');
          chip.className = 'fchip';
          if (window.ConveyFacetMark && typeof window.ConveyFacetMark.node === 'function') {
            const mark = window.ConveyFacetMark.node(fa.facet, 'sm');
            if (mark) chip.appendChild(mark);
          }
          const chipLabel = document.createElement('span');
          chipLabel.textContent = String(fa.facet.title);
          chip.appendChild(chipLabel);
          metaRow.appendChild(chip);
        }
        if (summaryText) {
          const sumEl = document.createElement('span');
          sumEl.className = 'tr-folder-summary';
          sumEl.textContent = summaryText;
          metaRow.appendChild(sumEl);
        }
        wrap.appendChild(metaRow);
      }

      // Deterministic chronological folder activity card
      const card = document.createElement('section');
      card.className = 'tr-folder-card tr-folder-activity-card';
      const head = document.createElement('div');
      head.className = 'tr-folder-card-head';
      const heading = document.createElement('h4');
      heading.className = 'tr-folder-card-title';
      heading.textContent = window.JournalI18n.render('journal.window.transcripts.folder.activity.heading');
      head.appendChild(heading);
      card.appendChild(head);

      const list = document.createElement('ul');
      list.className = 'tr-folder-events';
      const events = Array.isArray(fa.events) ? fa.events : [];
      events.forEach(ev => {
        const li = document.createElement('li');
        li.className = 'tr-folder-event';

        const timeEl = document.createElement('span');
        timeEl.className = 'tr-folder-ev-time';
        timeEl.textContent = readerClock(glowItemClock(data, ev.offset_ms));
        li.appendChild(timeEl);

        const verbKey = Object.prototype.hasOwnProperty.call(FOLDER_VERB_KEYS, ev.verb)
          ? ev.verb
          : 'added';
        const verbEl = document.createElement('span');
        verbEl.className = 'tr-folder-verb is-' + verbKey;
        verbEl.textContent = window.JournalI18n.render(FOLDER_VERB_KEYS[verbKey]);
        li.appendChild(verbEl);

        const body = document.createElement('div');
        body.className = 'tr-folder-ev-body';
        const pathEl = document.createElement('span');
        pathEl.className = 'tr-folder-ev-path';
        pathEl.textContent = ev.verb === 'renamed' && ev.previous_path
          ? `${ev.previous_path} \u2192 ${ev.path}`
          : String(ev.path || '');
        body.appendChild(pathEl);

        if (typeof ev.size === 'number' && Number.isFinite(ev.size)) {
          const sizeEl = document.createElement('span');
          sizeEl.className = 'tr-folder-ev-meta';
          sizeEl.textContent = formatSize(ev.size);
          body.appendChild(sizeEl);
        }
        if (ev.origin_domain) {
          const originEl = document.createElement('span');
          originEl.className = 'tr-folder-ev-meta';
          originEl.textContent = window.JournalI18n.render('journal.window.transcripts.folder.origin', [['domain', String(ev.origin_domain)]]);
          body.appendChild(originEl);
        }
        if (ev.details_only === true) {
          const detailsEl = document.createElement('span');
          detailsEl.className = 'tr-folder-ev-details';
          detailsEl.textContent = window.JournalI18n.render('journal.window.transcripts.folder.details.only');
          body.appendChild(detailsEl);
        }

        li.appendChild(body);
        list.appendChild(li);
      });
      card.appendChild(list);
      wrap.appendChild(card);

      // Chronological inline content cards directly below folder activity
      const inlineCards = Array.isArray(fa.inline_cards) ? fa.inline_cards : [];
      inlineCards.forEach(item => {
        const c = document.createElement('section');
        c.className = 'tr-folder-card tr-folder-inline-card';
        c.dataset.folderKind = String(item.kind || '');

        const chead = document.createElement('div');
        chead.className = 'tr-folder-card-head';
        const ctitle = document.createElement('h4');
        ctitle.className = 'tr-folder-card-title';
        ctitle.textContent = String(item.path || '');
        chead.appendChild(ctitle);

        const pills = document.createElement('div');
        pills.className = 'tr-folder-pills';
        if (Object.prototype.hasOwnProperty.call(FOLDER_KIND_LABELS, item.kind)) {
          const kindPill = document.createElement('span');
          kindPill.className = 'tr-folder-pill';
          const baseLabel = window.JournalI18n.render(FOLDER_KIND_LABELS[item.kind]);
          kindPill.textContent = item.kind === 'documents' && item.file_type
            ? `${baseLabel} \u00b7 ${String(item.file_type).toUpperCase()}`
            : baseLabel;
          pills.appendChild(kindPill);
        }
        if (item.is_revision === true) {
          const revPill = document.createElement('span');
          revPill.className = 'tr-folder-pill is-revision';
          revPill.textContent = window.JournalI18n.render('journal.window.transcripts.folder.revision');
          pills.appendChild(revPill);
        }
        chead.appendChild(pills);
        c.appendChild(chead);

        if ((item.kind === 'notes' || item.kind === 'documents') && item.markdown) {
          const mdDiv = document.createElement('div');
          mdDiv.className = 'tr-folder-inline-body tr-md-content';
          if (window.AppServices && typeof window.AppServices.renderMarkdown === 'function') {
            mdDiv.innerHTML = window.AppServices.renderMarkdown(item.markdown);
          } else {
            mdDiv.textContent = String(item.markdown);
          }
          c.appendChild(mdDiv);
        } else if (item.kind === 'transcripts' && Array.isArray(item.lines)) {
          const trDiv = document.createElement('div');
          trDiv.className = 'tr-folder-transcript';
          item.lines.forEach(line => {
            const p = document.createElement('p');
            p.className = 'tr-folder-turn';
            if (line.speaker) {
              const sp = document.createElement('strong');
              sp.textContent = String(line.speaker);
              p.appendChild(sp);
            }
            p.appendChild(document.createTextNode(String(line.text || '')));
            trDiv.appendChild(p);
          });
          c.appendChild(trDiv);
        } else if ((item.kind === 'screenshots' || item.kind === 'photos') && item.file) {
          const url = currentImageFiles[item.file];
          if (url) {
            const img = document.createElement('img');
            img.className = 'tr-folder-inline-img';
            img.src = url;
            img.alt = String(item.path || '');
            img.loading = 'lazy';
            c.appendChild(img);
          }
        }
        wrap.appendChild(c);
      });

      target.appendChild(wrap);
    }

    function safeSocialHttpsUrl(raw) {
      if (typeof raw !== 'string') return null;
      const s = raw.trim();
      if (!/^https:\/\/[^\s"'<>\\]+$/i.test(s)) return null;
      if (typeof URL === 'function') {
        try {
          const parsed = new URL(s);
          return parsed.protocol === 'https:' ? parsed.href : null;
        } catch (_) {
          return null;
        }
      }
      return s;
    }

    function safeSocialMediaUrl(raw) {
      if (typeof raw !== 'string') return null;
      const s = raw.trim();
      return /^\/app\/settings\/api\/bluesky\/media\/[a-f0-9]+$/i.test(s) ? s : null;
    }

    function socialActorLabel(obj) {
      if (!obj) return '';
      if (typeof obj === 'string') {
        const s = obj.trim();
        if (!s) return '';
        // An account code names nobody to the owner.
        if (s.startsWith('did:')) return '';
        if (s.startsWith('@')) return s;
        return s.includes('.') && !s.includes(' ') ? '@' + s : s;
      }
      if (typeof obj === 'object') {
        const name = typeof obj.name === 'string' ? obj.name.trim() : '';
        if (name && !name.startsWith('did:')) return name;
        const handle = typeof obj.handle === 'string' ? obj.handle.trim() : '';
        if (handle) return handle.startsWith('@') ? handle : '@' + handle;
      }
      return '';
    }

    function socialKindLabelKey(kind) {
      switch (String(kind || '')) {
        case 'reply': return 'journal.window.transcripts.social.kind.reply';
        case 'quote': return 'journal.window.transcripts.social.kind.quote';
        case 'repost': return 'journal.window.transcripts.social.kind.repost';
        case 'like': return 'journal.window.transcripts.social.kind.like';
        case 'article': return 'journal.window.transcripts.social.kind.article';
        default: return 'journal.window.transcripts.social.kind.post';
      }
    }

    function socialLocalHref(ref) {
      if (!ref || !ref.day || !ref.stream || !ref.key) return null;
      return `/app/${ctx.route.view}/${encodeURIComponent(String(ref.day))}?stream=${encodeURIComponent(String(ref.stream))}#${encodeURIComponent(String(ref.key))}/transcript`;
    }

    function makeSocialLink(label, href, external) {
      const a = document.createElement('a');
      a.className = 'tr-social-link';
      a.href = href;
      a.textContent = label;
      if (external) {
        a.target = '_blank';
        a.rel = 'noopener noreferrer';
      }
      return a;
    }

    function renderSocialRefBlock(ref, roleKind) {
      const i18n = window.JournalI18n;
      const box = document.createElement('div');
      box.className = 'tr-social-ref';
      box.dataset.refState = String(ref.state || 'unavailable');
      const authorLabel = socialActorLabel(ref.author);
      const localHref = socialLocalHref(ref.local_ref);
      const extHref = safeSocialHttpsUrl(ref.source_url);

      if (ref.state === 'local_exact') {
        if (authorLabel) {
          const who = document.createElement('span');
          who.className = 'tr-social-actor';
          who.textContent = authorLabel;
          box.appendChild(who);
        }
        if (typeof ref.text_preview === 'string' && ref.text_preview.trim()) {
          const p = document.createElement('p');
          p.className = 'tr-social-text';
          p.textContent = ref.text_preview;
          box.appendChild(p);
        }
        const acts = document.createElement('div');
        acts.className = 'tr-social-actions';
        if (localHref) acts.appendChild(makeSocialLink(i18n.render('journal.window.transcripts.social.open.local'), localHref, false));
        if (extHref) acts.appendChild(makeSocialLink(i18n.render('journal.window.transcripts.social.open.original'), extHref, true));
        if (acts.children.length) box.appendChild(acts);
      } else if (ref.state === 'local_newer') {
        const note = document.createElement('p');
        note.className = 'tr-social-notice';
        note.textContent = i18n.render('journal.window.transcripts.social.target.newer');
        box.appendChild(note);
        const acts = document.createElement('div');
        acts.className = 'tr-social-actions';
        if (localHref) acts.appendChild(makeSocialLink(i18n.render('journal.window.transcripts.social.open.current'), localHref, false));
        if (extHref) acts.appendChild(makeSocialLink(i18n.render('journal.window.transcripts.social.open.original'), extHref, true));
        if (acts.children.length) box.appendChild(acts);
      } else if (ref.state === 'redacted') {
        const note = document.createElement('p');
        note.className = 'tr-social-notice';
        note.textContent = i18n.render('journal.window.transcripts.social.target.redacted');
        box.appendChild(note);
      } else {
        const note = document.createElement('p');
        note.className = 'tr-social-notice';
        note.textContent = i18n.render(
          roleKind === 'parent'
            ? 'journal.window.transcripts.social.parent.missing'
            : 'journal.window.transcripts.social.target.unavailable'
        );
        box.appendChild(note);
        if (extHref) {
          const acts = document.createElement('div');
          acts.className = 'tr-social-actions';
          acts.appendChild(makeSocialLink(
            i18n.render(roleKind === 'parent' ? 'journal.window.transcripts.social.open.parent' : 'journal.window.transcripts.social.open.original'),
            extHref,
            true
          ));
          box.appendChild(acts);
        }
      }
      return box;
    }

    function socialTimestamp(instant, coord) {
      // Keep the saved journal day and clock together, even if the owner has
      // since changed zones. Ancillary timestamps have no saved day coordinate.
      if (coord && /^\d{8}$/.test(coord.day) && /^\d{6}_\d+$/.test(coord.key)) {
        return window.JournalFormat.day(coord.day) + ' · ' + readerClock(coord.key.slice(0, 2) + ':' + coord.key.slice(2, 4));
      }
      const time = new Date(instant);
      if (Number.isNaN(time.getTime())) return '';
      return time.toLocaleString(window.JournalI18n.formatLocale, {
        year: 'numeric', month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit',
        hourCycle: 'h23', timeZone: 'UTC', timeZoneName: 'short',
      });
    }

    function renderSocialSegment(data, target) {
      const i18n = window.JournalI18n;
      target.textContent = '';
      const wrap = document.createElement('div');
      wrap.className = 'tr-social-view';
      const items = Array.isArray(data.social_items) ? data.social_items : [];

      items.forEach(item => {
        if (!item || typeof item !== 'object') return;
        const kind = String(item.item_kind || 'post');
        const card = document.createElement('article');
        card.className = 'tr-social-card';
        card.dataset.socialKind = kind;

        // Header: kind badge + actor/author + timestamp + edited note
        const head = document.createElement('div');
        head.className = 'tr-social-head';
        const headL = document.createElement('div');
        headL.className = 'tr-social-head-l';
        const badge = document.createElement('span');
        badge.className = 'tr-social-badge';
        badge.textContent = i18n.render(socialKindLabelKey(kind));
        headL.appendChild(badge);

        const acctLabel = socialActorLabel(item.account) || socialActorLabel(item.account_handle);
        const authorLabel = socialActorLabel(item.author) || socialActorLabel(item.author_label);
        if (kind === 'repost') {
          if (acctLabel) {
            const s = document.createElement('span');
            s.className = 'tr-social-actor';
            s.textContent = i18n.render('journal.window.transcripts.social.reposted.by', [['account', acctLabel]]);
            headL.appendChild(s);
          }
          if (authorLabel) {
            const orig = document.createElement('span');
            orig.className = 'tr-social-meta';
            orig.textContent = i18n.render('journal.window.transcripts.social.originally.by', [['author', authorLabel]]);
            headL.appendChild(orig);
          }
        } else if (kind === 'like') {
          if (acctLabel) {
            const s = document.createElement('span');
            s.className = 'tr-social-actor';
            s.textContent = i18n.render('journal.window.transcripts.social.liked.by', [['account', acctLabel]]);
            headL.appendChild(s);
          }
          if (authorLabel) {
            const orig = document.createElement('span');
            orig.className = 'tr-social-meta';
            orig.textContent = i18n.render('journal.window.transcripts.social.originally.by', [['author', authorLabel]]);
            headL.appendChild(orig);
          }
        } else if (kind === 'article') {
          const pubName = typeof item.publication_name === 'string' ? item.publication_name.trim() : '';
          const pubText = pubName && acctLabel ? `${pubName} (${acctLabel})` : (pubName || acctLabel);
          if (pubText) {
            const s = document.createElement('span');
            s.className = 'tr-social-actor';
            s.textContent = i18n.render('journal.window.transcripts.social.published.by', [['account', pubText]]);
            headL.appendChild(s);
          }
          if (authorLabel && authorLabel !== acctLabel) {
            const w = document.createElement('span');
            w.className = 'tr-social-meta';
            w.textContent = i18n.render('journal.window.transcripts.social.written.by', [['byline', authorLabel]]);
            headL.appendChild(w);
          }
        } else if (acctLabel) {
          const s = document.createElement('span');
          s.className = 'tr-social-actor';
          s.textContent = acctLabel;
          headL.appendChild(s);
        }
        head.appendChild(headL);

        const headR = document.createElement('div');
        headR.className = 'tr-social-meta';
        const timeParts = [];
        if (item.published_at) timeParts.push(socialTimestamp(item.published_at, item.local_ref));
        if (item.edited_at) {
          timeParts.push(i18n.render('journal.window.transcripts.social.edited', [['when', socialTimestamp(item.edited_at)]]));
        }
        if (timeParts.length) {
          headR.textContent = timeParts.join(' · ');
          head.appendChild(headR);
        }
        card.appendChild(head);

        // Upstream removed / undone note
        if (item.upstream_state === 'removed_upstream') {
          const n = document.createElement('p');
          n.className = 'tr-social-notice';
          n.textContent = i18n.render('journal.window.transcripts.social.removed.upstream');
          card.appendChild(n);
        } else if (item.upstream_state === 'undone_upstream') {
          const n = document.createElement('p');
          n.className = 'tr-social-notice';
          n.textContent = i18n.render(
            kind === 'like'
              ? 'journal.window.transcripts.social.unliked.upstream'
              : 'journal.window.transcripts.social.unreposted.upstream'
          );
          card.appendChild(n);
        }

        // Parent context on replies
        if (item.parent && typeof item.parent === 'object') {
          card.appendChild(renderSocialRefBlock(item.parent, 'parent'));
        }

        // Content warnings fold (unpacks { val } objects or strings)
        const cwList = Array.isArray(item.content_warnings)
          ? item.content_warnings
            .map(cw => (typeof cw === 'string' ? cw.trim() : (cw && typeof cw.val === 'string' ? cw.val.trim() : '')))
            .filter(Boolean)
          : [];
        const bodyWrap = document.createElement('div');
        bodyWrap.className = 'tr-social-body';

        if (cwList.length > 0) {
          const cwBar = document.createElement('div');
          cwBar.className = 'tr-social-cw';
          cwBar.dataset.cw = 'true';
          const cwLabel = document.createElement('span');
          cwLabel.className = 'tr-social-cw-label';
          cwLabel.textContent = i18n.render('journal.window.transcripts.social.cw.note', [['labels', window.JournalI18n.list(cwList)]]);
          const cwBtn = document.createElement('button');
          cwBtn.type = 'button';
          cwBtn.className = 'tr-social-cw-toggle';
          cwBtn.textContent = i18n.render('journal.window.transcripts.social.cw.show');
          cwBtn.setAttribute('aria-expanded', 'false');
          bodyWrap.hidden = true;
          cwBtn.addEventListener('click', () => {
            const nextHidden = !bodyWrap.hidden;
            bodyWrap.hidden = nextHidden;
            cwBtn.setAttribute('aria-expanded', String(!nextHidden));
            cwBtn.textContent = i18n.render(nextHidden ? 'journal.window.transcripts.social.cw.show' : 'journal.window.transcripts.social.cw.hide');
          });
          cwBar.append(cwLabel, cwBtn);
          card.appendChild(cwBar);
        }

        // Main body: article vs post/reply/quote
        if (kind === 'article') {
          if (typeof item.title === 'string' && item.title.trim()) {
            const h3 = document.createElement('h3');
            h3.className = 'tr-social-article-title';
            h3.textContent = item.title.trim();
            bodyWrap.appendChild(h3);
          }
          if (typeof item.description === 'string' && item.description.trim()) {
            const desc = document.createElement('p');
            desc.className = 'tr-social-article-desc';
            desc.textContent = item.description.trim();
            bodyWrap.appendChild(desc);
          }
          if (item.body_state === 'full' && typeof item.body_text === 'string' && item.body_text.trim()) {
            item.body_text.split(/\n{2,}/).forEach(para => {
              const trimmed = para.trim();
              if (!trimmed) return;
              const p = document.createElement('p');
              p.className = 'tr-social-text';
              p.textContent = trimmed;
              bodyWrap.appendChild(p);
            });
          } else if (item.body_state === 'unsupported_rich_format') {
            const n = document.createElement('p');
            n.className = 'tr-social-notice';
            n.textContent = i18n.render('journal.window.transcripts.social.article.rich.unsupported');
            bodyWrap.appendChild(n);
          } else {
            const n = document.createElement('p');
            n.className = 'tr-social-notice';
            n.textContent = i18n.render('journal.window.transcripts.social.article.meta.only');
            bodyWrap.appendChild(n);
          }
          if (item.discussion && typeof item.discussion === 'object') {
            bodyWrap.appendChild(renderSocialRefBlock(item.discussion, 'target'));
          }
        } else if (kind !== 'repost' && kind !== 'like') {
          const textStr = typeof item.text === 'string' ? item.text.trim() : '';
          if (textStr) {
            const p = document.createElement('p');
            p.className = 'tr-social-text';
            p.textContent = item.text;
            bodyWrap.appendChild(p);
          } else if (!item.target && (!Array.isArray(item.attachments) || item.attachments.length === 0)) {
            const p = document.createElement('p');
            p.className = 'tr-social-meta';
            p.textContent = i18n.render('journal.window.transcripts.social.no.text');
            bodyWrap.appendChild(p);
          }
        }

        // Referenced post target (quote / repost / like)
        if (item.target && typeof item.target === 'object') {
          bodyWrap.appendChild(renderSocialRefBlock(item.target, 'target'));
        }

        // Attachments (images, video, captions, link_card, unsupported)
        const atts = Array.isArray(item.attachments) ? item.attachments : [];
        if (atts.length > 0) {
          const attWrap = document.createElement('div');
          attWrap.className = 'tr-social-attachments';
          atts.forEach(att => {
            if (!att || typeof att !== 'object') return;
            const aKind = String(att.kind || 'unsupported');
            const aState = String(att.state || 'unsupported');
            const altStr = typeof att.alt === 'string' ? att.alt.trim() : '';

            if (aKind === 'image') {
              const fig = document.createElement('figure');
              fig.className = 'tr-social-fig';
              const previewUrl = safeSocialMediaUrl(att.serve_url);
              if (aState === 'ready' && previewUrl) {
                const img = document.createElement('img');
                img.className = 'tr-social-img';
                img.src = previewUrl;
                img.alt = altStr;
                img.loading = 'lazy';
                fig.appendChild(img);
              } else if (aState === 'pending') {
                const n = document.createElement('p');
                n.className = 'tr-social-notice';
                n.textContent = i18n.render('journal.window.transcripts.social.att.pending');
                fig.appendChild(n);
              } else if (aState === 'missing' || aState === 'failed') {
                const n = document.createElement('p');
                n.className = 'tr-social-notice';
                n.textContent = i18n.render('journal.window.transcripts.social.att.missing');
                fig.appendChild(n);
              }
              const cap = document.createElement('figcaption');
              cap.className = 'tr-social-alt';
              cap.textContent = altStr
                ? i18n.render('journal.window.transcripts.social.alt.prefix', [['alt', altStr]])
                : i18n.render('journal.window.transcripts.social.alt.none');
              fig.appendChild(cap);
              attWrap.appendChild(fig);
            } else if (aKind === 'video') {
              const fig = document.createElement('figure');
              fig.className = 'tr-social-fig';
              const previewUrl = safeSocialMediaUrl(att.serve_url);
              if (previewUrl) {
                const img = document.createElement('img');
                img.className = 'tr-social-img';
                img.src = previewUrl;
                img.alt = altStr;
                img.loading = 'lazy';
                fig.appendChild(img);
              }
              if (aState === 'pending') {
                const n = document.createElement('p');
                n.className = 'tr-social-notice';
                n.textContent = i18n.render('journal.window.transcripts.social.att.pending');
                fig.appendChild(n);
              } else if (aState === 'missing' || aState === 'failed') {
                const n = document.createElement('p');
                n.className = 'tr-social-notice';
                n.textContent = i18n.render('journal.window.transcripts.social.att.missing');
                fig.appendChild(n);
              }
              if (altStr) {
                const cap = document.createElement('figcaption');
                cap.className = 'tr-social-alt';
                cap.textContent = i18n.render('journal.window.transcripts.social.alt.prefix', [['alt', altStr]]);
                fig.appendChild(cap);
              }
              attWrap.appendChild(fig);
            } else if (aKind === 'caption') {
              if (typeof att.lang === 'string' && att.lang.trim() && typeof att.caption === 'string' && att.caption.trim()) {
                const det = document.createElement('details');
                det.className = 'tr-social-caption';
                const sum = document.createElement('summary');
                sum.textContent = `${i18n.render('journal.window.transcripts.tab.transcript')} (${att.lang.trim()})`;
                const pre = document.createElement('pre');
                pre.textContent = att.caption;
                det.append(sum, pre);
                attWrap.appendChild(det);
              } else if (aState === 'pending') {
                const n = document.createElement('p');
                n.className = 'tr-social-notice';
                n.textContent = i18n.render('journal.window.transcripts.social.att.pending');
                attWrap.appendChild(n);
              } else {
                const n = document.createElement('p');
                n.className = 'tr-social-notice';
                n.textContent = i18n.render('journal.window.transcripts.social.att.missing');
                attWrap.appendChild(n);
              }
            } else if (aKind === 'link_card') {
              const lc = document.createElement('div');
              lc.className = 'tr-social-linkcard';
              const previewUrl = safeSocialMediaUrl(att.serve_url);
              if (previewUrl) {
                const img = document.createElement('img');
                img.className = 'tr-social-img';
                img.src = previewUrl;
                img.alt = typeof att.title === 'string' ? att.title : '';
                img.loading = 'lazy';
                lc.appendChild(img);
              }
              if (typeof att.title === 'string' && att.title.trim()) {
                const title = document.createElement('strong');
                title.textContent = att.title.trim();
                lc.appendChild(title);
              }
              if (typeof att.description === 'string' && att.description.trim()) {
                const d = document.createElement('p');
                d.className = 'tr-social-meta';
                d.textContent = att.description.trim();
                lc.appendChild(d);
              }
              const cardHref = safeSocialHttpsUrl(att.url);
              if (cardHref) {
                lc.appendChild(makeSocialLink(cardHref, cardHref, true));
              }
              attWrap.appendChild(lc);
            } else {
              const n = document.createElement('p');
              n.className = 'tr-social-notice';
              n.textContent = i18n.render('journal.window.transcripts.social.att.unsupported');
              attWrap.appendChild(n);
            }
          });
          bodyWrap.appendChild(attWrap);
        }

        // Validated outbound facet/document links & tags
        const extraLinks = [];
        const seenLinks = new Set();
        const collectLink = (raw) => {
          const valid = safeSocialHttpsUrl(raw);
          if (valid && !seenLinks.has(valid)) {
            seenLinks.add(valid);
            extraLinks.push(valid);
          }
        };
        if (Array.isArray(item.links)) item.links.forEach(l => collectLink(l && l.uri));
        if (Array.isArray(item.document_links)) item.document_links.forEach(l => collectLink(typeof l === 'string' ? l : (l && (l.uri || l.url))));
        if (extraLinks.length > 0) {
          const linkRow = document.createElement('div');
          linkRow.className = 'tr-social-actions';
          extraLinks.forEach(href => linkRow.appendChild(makeSocialLink(href, href, true)));
          bodyWrap.appendChild(linkRow);
        }

        const tags = Array.isArray(item.tags) ? item.tags.filter(tag => typeof tag === 'string' && tag.trim()) : [];
        if (tags.length > 0) {
          const tagRow = document.createElement('div');
          tagRow.className = 'tr-social-tags';
          tags.forEach(tag => {
            const chip = document.createElement('span');
            chip.className = 'tr-social-tag';
            chip.textContent = '#' + tag.trim().replace(/^#/, '');
            tagRow.appendChild(chip);
          });
          bodyWrap.appendChild(tagRow);
        }

        card.appendChild(bodyWrap);

        // Local thread turns disclosure (handles threads spanning midnight)
        const turns = Array.isArray(item.thread_turns) ? item.thread_turns : [];
        if (turns.length > 1) {
          const det = document.createElement('details');
          det.className = 'tr-social-thread';
          const sum = document.createElement('summary');
          sum.textContent = i18n.render('journal.window.transcripts.social.thread.heading', [['count', String(turns.length)]]);
          det.appendChild(sum);
          const ul = document.createElement('ul');
          ul.className = 'tr-social-thread-list';
          turns.forEach(turn => {
            const li = document.createElement('li');
            li.className = turn.is_current ? 'tr-social-thread-turn is-current' : 'tr-social-thread-turn';
            const meta = document.createElement('span');
            meta.className = 'tr-social-meta';
            const parts = [socialActorLabel(turn.author || turn.account)];
            if (turn.published_at) parts.push(socialTimestamp(turn.published_at, turn.local_ref));
            meta.textContent = parts.filter(Boolean).join(' · ');
            li.appendChild(meta);
            if (typeof turn.text === 'string' && turn.text.trim()) {
              const p = document.createElement('p');
              p.className = 'tr-social-text';
              p.textContent = turn.text;
              li.appendChild(p);
            }
            if (!turn.is_current) {
              const href = socialLocalHref(turn.local_ref);
              if (href) li.appendChild(makeSocialLink(i18n.render('journal.window.transcripts.social.open.local'), href, false));
            }
            ul.appendChild(li);
          });
          det.appendChild(ul);
          card.appendChild(det);
        }

        // Durable external link footer (avoid duplicating `open original` when target already rendered it on like/repost)
        const targetHasExt = (kind === 'repost' || kind === 'like')
          && item.target && typeof item.target === 'object'
          && Boolean(safeSocialHttpsUrl(item.target.source_url));
        const extHref = targetHasExt ? null : safeSocialHttpsUrl(item.canonical_url || item.source_url);
        if (extHref) {
          const footer = document.createElement('div');
          footer.className = 'tr-social-actions';
          const extKey = kind === 'article'
            ? 'journal.window.transcripts.social.open.article'
            : (kind === 'repost' || kind === 'like')
              ? 'journal.window.transcripts.social.open.original'
              : 'journal.window.transcripts.social.open.bluesky';
          footer.appendChild(makeSocialLink(i18n.render(extKey), extHref, true));
          card.appendChild(footer);
        }

        wrap.appendChild(card);
      });

      target.appendChild(wrap);

      // Keep any non-markdown audio/speech chunks (e.g. attached video speech transcripts)
      // while suppressing the duplicate raw `social_transcript.md` markdown chunk.
      const nonMarkdownChunks = (data.chunks || []).filter(chunk => chunk && chunk.type !== 'markdown');
      if (nonMarkdownChunks.length > 0) {
        const extraHost = document.createElement('div');
        extraHost.className = 'tr-social-audio-transcript';
        target.appendChild(extraHost);
        renderSegmentTimeline({ ...data, chunks: nonMarkdownChunks }, true, false, extraHost, false, false);
      }
    }

    // What was open on the computer, in one line. Every recorded field stays
    // under technical details.
    function desktopActivityParts(activity) {
      const text = value => String(value || '').trim();
      if (activity.kind === 'foreground') return [text(activity.app), text(activity.title)];
      if (activity.kind === 'terminal') {
        const folder = text(activity.cwd).replace(/[\\/]+$/, '').split(/[\\/]/).pop() || text(activity.cwd);
        return [text(activity.exe) || window.JournalI18n.render('journal.window.transcripts.desktop.terminal'), folder, text(activity.pane_title)];
      }
      if (activity.kind === 'activity') {
        const states = {
          active: 'journal.window.transcripts.desktop.active',
          idle: 'journal.window.transcripts.desktop.idle',
          locked: 'journal.window.transcripts.desktop.locked',
        };
        return Object.hasOwn(states, activity.state) ? [window.JournalI18n.render(states[activity.state])] : [];
      }
      return [window.JournalI18n.render('journal.window.transcripts.desktop.unavailable')];
    }

    function renderDesktopActivityEntry(item, idx) {
      const [name, ...rest] = desktopActivityParts(item.desktop_activity).filter((part, at, all) => part && all.indexOf(part) === at);
      const line = [name ? `<strong>${escapeHtml(name)}</strong>` : '', ...rest.map(escapeHtml)].filter(Boolean).join(' · ');
      return `<div class="tr-entry tr-entry-transcript tr-entry-desktop" data-idx="${idx}" data-type="desktop_activity" data-timestamp="${item.timestamp ?? ''}" role="listitem" tabindex="0">`
        + entryTimeHtml(item.time)
        + '<div class="tr-entry-content">'
        + `<div class="tr-entry-text">${line}</div>`
        + `<details class="tr-desktop-details"><summary>${window.JournalI18n.renderHtml('journal.window.transcripts.damaged.details.trigger')}</summary>${window.AppServices.renderMarkdown(item.markdown) || ''}</details>`
        + '</div></div>';
    }

    function buildGlowFrameChunks(data) {
      const items = Array.isArray(data?.glow?.items) ? data.glow.items : [];
      const frames = [];
      items.forEach((item, itemIdx) => {
        if (item && item.modality === 'frame' && item.image_url) {
          frames.push({
            type: 'glow-frame',
            time: glowItemClock(data, item.at_ms),
            glow_frame: {
              itemIdx,
              lens: item.lens || 'rear',
              image_url: item.image_url,
              description: typeof item.description === 'string' ? item.description : '',
              state: item.state || 'analyzed',
            },
          });
        }
      });
      return frames;
    }

    function glowFrameModalIndex(itemIdx) {
      return allScreenFrames.findIndex(chunk => chunk?.type === 'glow-frame' && chunk.glow_frame?.itemIdx === itemIdx);
    }

    function glowVoiceStateNote(state) {
      if (state === 'pending') return window.JournalI18n.render('journal.window.transcripts.glow.voice.pending');
      if (state === 'empty') return window.JournalI18n.render('journal.window.transcripts.glow.voice.empty');
      if (state === 'waiting_for_language') return modalityStateLabel('audio', state);
      return window.JournalI18n.render('journal.window.transcripts.glow.voice.failed');
    }

    function glowFrameStateNote(state) {
      if (state === 'pending') return window.JournalI18n.render('journal.window.transcripts.glow.frame.pending');
      if (state === 'empty') return window.JournalI18n.render('journal.window.transcripts.glow.frame.empty');
      return window.JournalI18n.render('journal.window.transcripts.glow.frame.failed');
    }

    function glowDistinctVoiceClips(data) {
      const items = Array.isArray(data?.glow?.items) ? data.glow.items : [];
      const seen = new Map();
      items.forEach(item => {
        if (!item || item.modality !== 'voice' || !item.audio_url) return;
        const url = String(item.audio_url);
        const atMs = Math.max(0, Math.round(Number(item.at_ms) || 0));
        const seekMs = Math.max(0, Math.round(Number(item.seek_ms) || 0));
        const clipStartMs = Math.max(0, atMs - seekMs);
        if (!seen.has(url)) {
          seen.set(url, { url, firstAtMs: clipStartMs, continues: item.continues });
        } else {
          const existing = seen.get(url);
          if (clipStartMs < existing.firstAtMs) existing.firstAtMs = clipStartMs;
        }
      });
      return [...seen.values()];
    }

    function createGlowAudioPlayer(url, labelText) {
      const player = document.createElement('div');
      player.className = 'tr-audio-player';
      const label = document.createElement('div');
      label.className = 'tr-audio-player-label';
      label.textContent = labelText;
      const audioEl = document.createElement('audio');
      audioEl.controls = true;
      audioEl.preload = 'metadata';
      audioEl.dataset.src = url;
      audioEl.src = url;
      const sourceEl = document.createElement('source');
      sourceEl.src = url;
      const mime = audioMimeForUrl(url);
      if (mime) sourceEl.type = mime;
      audioEl.appendChild(sourceEl);
      player.append(label, audioEl);
      return { player, audioEl };
    }

    function createGlowAudioController(audioEl, paneEl) {
      let seekSeq = 0;
      let pendingMetaCleanup = null;
      let currentSrc = audioEl.dataset.src || audioEl.src || '';

      const setActiveEntry = (activeEntry) => {
        paneEl.querySelectorAll('.tr-entry-glow-voice.tr-entry-active').forEach(el => {
          if (el !== activeEntry) el.classList.remove('tr-entry-active');
        });
        if (activeEntry) activeEntry.classList.add('tr-entry-active');
      };

      const syncActiveForTime = () => {
        const activeUrl = audioEl.dataset.src || currentSrc;
        if (!activeUrl) return;
        const curMs = (Number(audioEl.currentTime) || 0) * 1000;
        const candidates = [...paneEl.querySelectorAll('.tr-entry-glow-voice[data-audio-url]')]
          .filter(el => el.dataset.audioUrl === activeUrl);
        let best = null;
        for (const el of candidates) {
          const ms = Number(el.dataset.seekMs) || 0;
          if (ms <= curMs + 150) best = el;
        }
        if (best) setActiveEntry(best);
      };

      audioEl.addEventListener('timeupdate', syncActiveForTime);

      return {
        audioEl,
        syncActiveForTime,
        seekTo(url, seekMs, activeEntry) {
          if (!url || !audioEl) return;
          const seq = ++seekSeq;
          if (pendingMetaCleanup) {
            pendingMetaCleanup();
            pendingMetaCleanup = null;
          }
          panel.querySelectorAll('audio').forEach(other => {
            if (other !== audioEl && !other.paused && typeof other.pause === 'function') {
              other.pause();
            }
          });
          setActiveEntry(activeEntry);

          const targetSec = Math.max(0, (Number(seekMs) || 0) / 1000);
          const needsReload = currentSrc !== url;
          if (needsReload) {
            currentSrc = url;
            audioEl.dataset.src = url;
            const sourceEl = audioEl.querySelector('source');
            if (sourceEl) {
              sourceEl.src = url;
              const mime = audioMimeForUrl(url);
              if (mime) sourceEl.type = mime;
              else sourceEl.removeAttribute('type');
            }
            audioEl.src = url;
            if (typeof audioEl.load === 'function') audioEl.load();
          }

          const applySeek = () => {
            if (seq !== seekSeq || !audioEl.isConnected || !paneEl.classList.contains('active')) return;
            try { audioEl.currentTime = targetSec; } catch (_) {}
            const playResult = typeof audioEl.play === 'function' ? audioEl.play() : null;
            if (playResult && typeof playResult.catch === 'function') {
              playResult.catch(() => {});
            }
          };

          if (audioEl.readyState >= 1 && !needsReload) {
            applySeek();
          } else {
            const onMeta = () => {
              audioEl.removeEventListener('loadedmetadata', onMeta);
              pendingMetaCleanup = null;
              applySeek();
            };
            audioEl.addEventListener('loadedmetadata', onMeta, { once: true });
            pendingMetaCleanup = () => audioEl.removeEventListener('loadedmetadata', onMeta);
          }
        },
      };
    }

    function reportGlowPaneCount(targetEl, count) {
      const tabId = targetEl?.dataset?.tab;
      if (tabId) tabEntryCounts[tabId] = count;
      if (!activeTab || activeTab === tabId) {
        updateSegmentEntryCount(count);
      }
    }

    function buildGlowVoiceEntry(data, item, onSeek) {
      const entry = document.createElement('div');
      entry.className = 'tr-entry tr-entry-audio tr-entry-glow-voice';
      entry.setAttribute('role', 'listitem');

      const timeEl = document.createElement('span');
      timeEl.className = 'tr-entry-time';
      timeEl.dataset.clock = glowItemClock(data, item.at_ms);
      timeEl.textContent = readerClock(timeEl.dataset.clock);

      const content = document.createElement('div');
      content.className = 'tr-entry-content';

      const speakerChip = document.createElement('span');
      speakerChip.className = 'tr-glow-you';
      speakerChip.textContent = window.JournalI18n.render('journal.window.transcripts.glow.speaker.you');
      content.appendChild(speakerChip);

      const hasText = typeof item.text === 'string' && item.text.trim();
      if (hasText) {
        const textSpan = document.createElement('span');
        textSpan.className = 'tr-glow-voice-text';
        if (Array.isArray(item.possible_names) && item.possible_names.length) {
          textSpan.innerHTML = renderAudioText({ markdown: item.text, possible_names: item.possible_names });
        } else {
          textSpan.textContent = item.text;
        }
        content.appendChild(textSpan);
      }
      if (!hasText || item.state !== 'analyzed') {
        const note = document.createElement('span');
        note.className = 'tr-glow-state-note';
        note.textContent = glowVoiceStateNote(item.state);
        content.appendChild(note);
      }

      if (item.audio_url && typeof onSeek === 'function') {
        entry.classList.add('tr-glow-playable');
        entry.dataset.audioUrl = String(item.audio_url);
        entry.dataset.seekMs = String(Math.max(0, Math.round(Number(item.seek_ms) || 0)));
        entry.setAttribute('tabindex', '0');
        const triggerSeek = () => onSeek(String(item.audio_url), Math.max(0, Math.round(Number(item.seek_ms) || 0)), entry);
        entry.addEventListener('click', triggerSeek);
        entry.addEventListener('keydown', e => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            triggerSeek();
          }
        });
      }

      entry.append(timeEl, content);
      return entry;
    }

    function buildGlowTypedEntry(data, item) {
      const isTapped = item && item.modality === 'tapped';
      const entry = document.createElement('div');
      entry.className = isTapped
        ? 'tr-entry tr-entry-glow-typed tr-entry-glow-tapped'
        : 'tr-entry tr-entry-glow-typed';
      entry.setAttribute('role', 'listitem');
      entry.setAttribute('data-glow-modality', isTapped ? 'tapped' : 'typed');

      const timeEl = document.createElement('span');
      timeEl.className = 'tr-entry-time';
      timeEl.dataset.clock = glowItemClock(data, item.at_ms);
      timeEl.textContent = readerClock(timeEl.dataset.clock);

      const body = document.createElement('div');
      body.className = 'tr-glow-typed-body';

      const label = document.createElement('div');
      label.className = 'tr-glow-typed-label';
      label.textContent = window.JournalI18n.render(
        isTapped ? 'journal.window.transcripts.glow.tapped.label' : 'journal.window.transcripts.glow.typed.label'
      );

      const textEl = document.createElement('div');
      textEl.className = 'tr-glow-typed-text';
      textEl.textContent = String(item.text || '');

      body.append(label, textEl);
      entry.append(timeEl, body);
      return entry;
    }

    function buildGlowInlineFrameEntry(data, item, itemIdx) {
      const entry = document.createElement('div');
      entry.className = 'tr-entry tr-entry-image tr-entry-glow-frame';
      entry.setAttribute('role', 'listitem');

      const timeEl = document.createElement('span');
      timeEl.className = 'tr-entry-time';
      timeEl.dataset.clock = glowItemClock(data, item.at_ms);
      timeEl.textContent = readerClock(timeEl.dataset.clock);

      const content = document.createElement('div');
      content.className = 'tr-entry-content';

      const lensLabel = glowLensLabel(item.lens);
      const hasDesc = item.state === 'analyzed' && typeof item.description === 'string' && item.description.trim().length > 0;
      const altText = hasDesc ? item.description.trim() : lensLabel;

      if (item.image_url) {
        const modalIdx = glowFrameModalIndex(itemIdx);
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'tr-entry-shot-open';
        btn.dataset.glowFrameIdx = String(modalIdx);
        const img = document.createElement('img');
        img.className = 'tr-entry-shot';
        img.src = item.image_url;
        img.alt = altText;
        img.loading = 'lazy';
        btn.appendChild(img);
        btn.addEventListener('click', () => {
          if (modalIdx >= 0) openImageModal(modalIdx);
        });
        content.appendChild(btn);
      }

      const descWrap = document.createElement('div');
      descWrap.className = 'tr-entry-desc';

      const labelEl = document.createElement('div');
      labelEl.className = 'tr-shot-label';
      labelEl.textContent = lensLabel;
      descWrap.appendChild(labelEl);

      if (hasDesc) {
        const p = document.createElement('p');
        p.className = 'tr-glow-frame-card-desc';
        p.textContent = item.description.trim();
        descWrap.appendChild(p);
      } else {
        const note = document.createElement('p');
        note.className = 'tr-glow-state-note';
        note.textContent = glowFrameStateNote(item.state);
        descWrap.appendChild(note);
      }

      if (!item.image_url) {
        const expired = document.createElement('p');
        expired.className = 'tr-glow-state-note';
        expired.textContent = window.JournalI18n.render('journal.window.transcripts.glow.frames.expired', [
          ['frames_quantity', window.JournalI18n.cardinalQuantity(1)],
        ]);
        descWrap.appendChild(expired);
      }

      content.appendChild(descWrap);
      entry.append(timeEl, content);
      return entry;
    }

    function buildGlowBurstBlock(data, burstKey, frames) {
      const group = document.createElement('div');
      group.className = 'tr-group tr-glow-burst';
      group.setAttribute('role', 'listitem');
      group.dataset.burstKey = burstKey;
      const isExpanded = glowExpandedBursts.has(burstKey);
      if (isExpanded) group.classList.add('expanded');

      const hasFront = frames.some(f => f.item.lens === 'front');
      const hasRear = frames.some(f => f.item.lens !== 'front');
      const isMixed = hasFront && hasRear;
      const count = frames.length;
      const countArgs = [
        ['frames_quantity', window.JournalI18n.cardinalQuantity(count)],
        ['frames', String(count)],
      ];
      const countLabel = isMixed
        ? window.JournalI18n.render('journal.window.transcripts.glow.frame.group.both', countArgs)
        : window.JournalI18n.render('journal.window.transcripts.glow.frame.group', [
          ...countArgs,
          ['lens', glowLensLabel(hasFront ? 'front' : 'rear')],
        ]);

      const firstClock = glowItemClock(data, frames[0].item.at_ms);
      const lastClock = glowItemClock(data, frames[frames.length - 1].item.at_ms);
      const timeRange = firstClock === lastClock ? readerClock(firstClock) : readerSpan(firstClock, lastClock);

      const repFrame = frames.find(f => Boolean(f.item.image_url));
      const firstDescribed = frames.find(f => f.item.state === 'analyzed' && typeof f.item.description === 'string' && f.item.description.trim());
      let summaryText = '';
      if (firstDescribed) {
        summaryText = firstDescribed.item.description.trim();
      } else if (frames.some(f => f.item.state === 'pending')) {
        summaryText = glowFrameStateNote('pending');
      } else if (frames.some(f => f.item.state === 'failed')) {
        summaryText = glowFrameStateNote('failed');
      } else {
        summaryText = glowFrameStateNote('empty');
      }

      const header = document.createElement('button');
      header.type = 'button';
      header.className = 'tr-group-header tr-glow-burst-header';
      header.setAttribute('aria-expanded', String(isExpanded));

      const chevronWrap = document.createElement('span');
      chevronWrap.setAttribute('aria-hidden', 'true');
      chevronWrap.innerHTML = '<svg class="tr-group-chevron" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" aria-hidden="true"><path d="M9 18l6-6-6-6"/></svg>';
      header.appendChild(chevronWrap);

      if (repFrame) {
        const thumb = document.createElement('img');
        thumb.className = 'tr-glow-burst-thumb';
        thumb.src = repFrame.item.image_url;
        thumb.alt = '';
        thumb.loading = 'lazy';
        header.appendChild(thumb);
      }

      const meta = document.createElement('span');
      meta.className = 'tr-glow-burst-meta';

      const headLine = document.createElement('span');
      headLine.className = 'tr-glow-burst-head-line';
      const timeSpan = document.createElement('span');
      timeSpan.className = 'tr-group-time';
      timeSpan.textContent = timeRange;
      const countSpan = document.createElement('span');
      countSpan.className = 'tr-group-count';
      countSpan.textContent = countLabel;
      headLine.append(timeSpan, countSpan);

      const summarySpan = document.createElement('span');
      summarySpan.className = 'tr-glow-burst-summary';
      summarySpan.textContent = summaryText;

      meta.append(headLine, summarySpan);
      header.appendChild(meta);

      header.addEventListener('click', () => {
        const nextExpanded = !group.classList.contains('expanded');
        group.classList.toggle('expanded', nextExpanded);
        header.setAttribute('aria-expanded', String(nextExpanded));
        if (nextExpanded) glowExpandedBursts.add(burstKey);
        else glowExpandedBursts.delete(burstKey);
      });

      const grid = document.createElement('div');
      grid.className = 'tr-group-grid';

      frames.forEach(({ item, itemIdx }) => {
        const clock = glowItemClock(data, item.at_ms);
        const lensLabel = glowLensLabel(item.lens);
        const hasDesc = item.state === 'analyzed' && typeof item.description === 'string' && item.description.trim().length > 0;
        const textBody = hasDesc ? item.description.trim() : glowFrameStateNote(item.state);

        if (item.image_url) {
          const modalIdx = glowFrameModalIndex(itemIdx);
          const tile = document.createElement('button');
          tile.type = 'button';
          tile.className = 'tr-group-item tr-glow-burst-item';
          tile.dataset.glowFrameIdx = String(modalIdx);
          const img = document.createElement('img');
          img.src = item.image_url;
          img.alt = hasDesc ? item.description.trim() : lensLabel;
          img.loading = 'lazy';
          const badge = document.createElement('span');
          badge.className = 'tr-group-item-badge';
          badge.textContent = `${readerClock(clock)} · ${lensLabel}`;
          tile.append(img, badge);
          tile.addEventListener('click', () => {
            if (modalIdx >= 0) openImageModal(modalIdx);
          });
          grid.appendChild(tile);
        } else {
          const tile = document.createElement('div');
          tile.className = 'tr-group-item tr-glow-burst-item tr-glow-burst-text-tile';
          const tileMeta = document.createElement('div');
          tileMeta.className = 'tr-glow-burst-text-tile-meta';
          tileMeta.textContent = `${readerClock(clock)} · ${lensLabel}`;
          const tileDesc = document.createElement('div');
          tileDesc.className = 'tr-glow-burst-text-tile-desc';
          tileDesc.textContent = textBody;
          tile.append(tileMeta, tileDesc);
          grid.appendChild(tile);
        }
      });

      group.append(header, grid);
      return group;
    }

    function renderGlowTimeline(data, targetEl) {
      const items = Array.isArray(data?.glow?.items) ? data.glow.items : [];
      if (items.length === 0) {
        targetEl.innerHTML = window.SurfaceState.empty({
          icon: window.ConveyIcons.svg('file-text'),
          heading: window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.other'),
        });
        glowPaneControllers.delete(targetEl);
        reportGlowPaneCount(targetEl, 0);
        return;
      }

      let audioHost = targetEl.querySelector('[data-role="glow-audio-host"]');
      let itemsHost = targetEl.querySelector('[data-role="glow-items-host"]');
      if (!audioHost || !itemsHost) {
        targetEl.innerHTML = '';
        audioHost = document.createElement('div');
        audioHost.dataset.role = 'glow-audio-host';
        itemsHost = document.createElement('div');
        itemsHost.dataset.role = 'glow-items-host';
        targetEl.append(audioHost, itemsHost);
      }

      const hasVoiceItems = items.some(item => item && item.modality === 'voice');
      const liveClips = glowDistinctVoiceClips(data);
      const clipKey = liveClips.map(c => c.url).join('\n');
      let controller = glowPaneControllers.get(targetEl) || null;

      if (audioHost.dataset.clipKey !== clipKey || audioHost.dataset.hasVoice !== String(hasVoiceItems)) {
        audioHost.innerHTML = '';
        audioHost.dataset.clipKey = clipKey;
        audioHost.dataset.hasVoice = String(hasVoiceItems);
        controller = null;
        if (liveClips.length > 0) {
          const playersWrap = document.createElement('div');
          playersWrap.className = 'tr-audio-players';
          playersWrap.setAttribute('role', 'presentation');
          const { player, audioEl } = createGlowAudioPlayer(
            liveClips[0].url,
            window.JournalI18n.render('journal.window.transcripts.media.audio.label')
          );
          playersWrap.appendChild(player);
          audioHost.appendChild(playersWrap);
          controller = createGlowAudioController(audioEl, targetEl);
          audioEl.addEventListener('ended', () => {
            const index = liveClips.findIndex(c => c.url === audioEl.dataset.src);
            const next = liveClips[index + 1];
            if (!next || liveClips[index]?.continues !== next.url || !audioEl.isConnected) return;
            controller.seekTo(next.url, 0, null);
          });
          glowPaneControllers.set(targetEl, controller);
        } else {
          glowPaneControllers.delete(targetEl);
          if (hasVoiceItems) {
            const note = document.createElement('p');
            note.className = 'tr-glow-state-note';
            note.textContent = window.JournalI18n.render('journal.window.transcripts.glow.audio.expired');
            audioHost.appendChild(note);
          }
        }
      }

      const list = document.createElement('div');
      list.className = 'tr-unified';
      list.setAttribute('role', 'list');

      const onSeek = controller ? (url, seekMs, entry) => controller.seekTo(url, seekMs, entry) : null;
      let i = 0;
      while (i < items.length) {
        const item = items[i];
        if (!item) {
          i += 1;
          continue;
        }
        if (item.modality === 'frame') {
          let j = i;
          while (j < items.length && items[j] && items[j].modality === 'frame') j += 1;
          const runLen = j - i;
          if (runLen >= 4) {
            const burstFrames = [];
            for (let k = i; k < j; k += 1) {
              burstFrames.push({ item: items[k], itemIdx: k });
            }
            const firstFrame = burstFrames[0].item;
            const lastFrame = burstFrames[burstFrames.length - 1].item;
            const burstKey = `${firstFrame.image_url || firstFrame.at_ms}:${lastFrame.at_ms}:${burstFrames.length}`;
            list.appendChild(buildGlowBurstBlock(data, burstKey, burstFrames));
          } else {
            for (let k = i; k < j; k += 1) {
              list.appendChild(buildGlowInlineFrameEntry(data, items[k], k));
            }
          }
          i = j;
        } else if (item.modality === 'voice') {
          list.appendChild(buildGlowVoiceEntry(data, item, onSeek));
          i += 1;
        } else if (item.modality === 'typed' || item.modality === 'tapped') {
          list.appendChild(buildGlowTypedEntry(data, item));
          i += 1;
        } else {
          i += 1;
        }
      }

      itemsHost.replaceChildren(list);
      if (controller && controller.audioEl && !controller.audioEl.paused) {
        controller.syncActiveForTime();
      }
      reportGlowPaneCount(targetEl, items.length);
    }

    function renderGlowAudioTab(data, targetEl) {
      const items = Array.isArray(data?.glow?.items) ? data.glow.items : [];
      const voiceItems = items.filter(item => item && item.modality === 'voice');
      if (voiceItems.length === 0) {
        targetEl.innerHTML = window.SurfaceState.empty({
          icon: window.ConveyIcons.svg('volume-2'),
          heading: window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.no.speech'),
        });
        glowPaneControllers.delete(targetEl);
        reportGlowPaneCount(targetEl, 0);
        return;
      }

      let playersHost = targetEl.querySelector('[data-role="glow-audio-tab-players"]');
      let itemsHost = targetEl.querySelector('[data-role="glow-audio-tab-items"]');
      if (!playersHost || !itemsHost) {
        targetEl.innerHTML = '';
        playersHost = document.createElement('div');
        playersHost.dataset.role = 'glow-audio-tab-players';
        itemsHost = document.createElement('div');
        itemsHost.dataset.role = 'glow-audio-tab-items';
        targetEl.append(playersHost, itemsHost);
      }

      const liveClips = glowDistinctVoiceClips(data);
      const clipKey = liveClips.map(c => c.url).join('\n');
      let controllers = glowPaneControllers.get(targetEl) || null;

      if (playersHost.dataset.clipKey !== clipKey || !controllers) {
        playersHost.innerHTML = '';
        playersHost.dataset.clipKey = clipKey;
        controllers = new Map();
        if (liveClips.length > 0) {
          const playersWrap = document.createElement('div');
          playersWrap.className = 'tr-audio-players';
          playersWrap.setAttribute('role', 'presentation');
          liveClips.forEach((clip, index) => {
            const label = liveClips.length > 1
              ? window.JournalI18n.render('journal.window.transcripts.glow.audio.clip.at', [
                ['time', readerClock(glowItemClock(data, clip.firstAtMs))],
              ])
              : window.JournalI18n.render('journal.window.transcripts.media.audio.label');
            const { player, audioEl } = createGlowAudioPlayer(clip.url, label);
            playersWrap.appendChild(player);
            controllers.set(clip.url, createGlowAudioController(audioEl, targetEl));
            audioEl.addEventListener('ended', () => {
              const next = liveClips[index + 1];
              if (!next || clip.continues !== next.url || !audioEl.isConnected) return;
              controllers.get(next.url)?.seekTo(next.url, 0, null);
            });
          });
          playersHost.appendChild(playersWrap);
        } else {
          const note = document.createElement('p');
          note.className = 'tr-glow-state-note';
          note.textContent = window.JournalI18n.render('journal.window.transcripts.glow.audio.expired');
          playersHost.appendChild(note);
        }
        glowPaneControllers.set(targetEl, controllers);
      }

      const list = document.createElement('div');
      list.className = 'tr-unified';
      list.setAttribute('role', 'list');

      voiceItems.forEach(item => {
        const ctrl = item.audio_url ? controllers.get(String(item.audio_url)) : null;
        const onSeek = ctrl ? (url, seekMs, entry) => ctrl.seekTo(url, seekMs, entry) : null;
        list.appendChild(buildGlowVoiceEntry(data, item, onSeek));
      });

      itemsHost.replaceChildren(list);
      reportGlowPaneCount(targetEl, voiceItems.length);
    }

    function renderGlowFramesTab(data, targetEl) {
      const items = Array.isArray(data?.glow?.items) ? data.glow.items : [];
      const frameEntries = [];
      items.forEach((item, itemIdx) => {
        if (item && item.modality === 'frame') {
          frameEntries.push({ item, itemIdx });
        }
      });

      targetEl.innerHTML = '';
      if (frameEntries.length === 0) {
        targetEl.innerHTML = window.SurfaceState.empty({
          icon: window.ConveyIcons.svg('eye'),
          heading: window.JournalI18n.render('journal.window.transcripts.analysis.state.empty.image'),
        });
        reportGlowPaneCount(targetEl, 0);
        return;
      }

      const allExpired = frameEntries.every(({ item }) => !item.image_url);
      if (allExpired) {
        const note = document.createElement('p');
        note.className = 'tr-glow-state-note';
        note.textContent = window.JournalI18n.render('journal.window.transcripts.glow.frames.expired', [
          ['frames_quantity', window.JournalI18n.cardinalQuantity(frameEntries.length)],
        ]);
        targetEl.appendChild(note);
      }

      const grid = document.createElement('div');
      grid.className = 'tr-glow-frames-grid';
      grid.setAttribute('role', 'list');

      frameEntries.forEach(({ item, itemIdx }) => {
        const card = document.createElement('div');
        card.className = 'tr-glow-frame-card';
        card.setAttribute('role', 'listitem');

        const clock = glowItemClock(data, item.at_ms);
        const lensLabel = glowLensLabel(item.lens);
        const hasDesc = item.state === 'analyzed' && typeof item.description === 'string' && item.description.trim().length > 0;
        const descText = hasDesc ? item.description.trim() : glowFrameStateNote(item.state);

        const body = document.createElement('div');
        body.className = 'tr-glow-frame-card-body';

        const meta = document.createElement('div');
        meta.className = 'tr-glow-frame-card-meta';
        const timeEl = document.createElement('span');
        timeEl.dataset.clock = clock;
        timeEl.textContent = readerClock(clock);
        const lensEl = document.createElement('span');
        lensEl.textContent = lensLabel;
        meta.append(timeEl, lensEl);

        const descEl = document.createElement('p');
        descEl.className = hasDesc ? 'tr-glow-frame-card-desc' : 'tr-glow-state-note';
        descEl.textContent = descText;
        body.append(meta, descEl);

        if (item.image_url) {
          const modalIdx = glowFrameModalIndex(itemIdx);
          const btn = document.createElement('button');
          btn.type = 'button';
          btn.className = 'tr-glow-frame-card-btn';
          btn.dataset.glowFrameIdx = String(modalIdx);
          const img = document.createElement('img');
          img.className = 'tr-glow-frame-card-img';
          img.src = item.image_url;
          img.alt = hasDesc ? item.description.trim() : lensLabel;
          img.loading = 'lazy';
          btn.append(img, body);
          btn.addEventListener('click', () => {
            if (modalIdx >= 0) openImageModal(modalIdx);
          });
          card.appendChild(btn);
        } else {
          card.appendChild(body);
        }

        grid.appendChild(card);
      });

      targetEl.appendChild(grid);
      reportGlowPaneCount(targetEl, frameEntries.length);
    }

    function renderLoadedSegmentData(data, requestedTabId = null) {
      segmentData = data;
      // Still images need no decoding, so any tab can show them at once.
      currentImageFiles = data.image_files || {};
      selectedSegmentZone = data.capture_zone || null;
      TR_COPY = data.transcripts_copy || {};
      updateRangeText();

      if (isLocationOnlySegment(data)) {
        tabsContainer.innerHTML = '';
        tabsContainer.classList.remove('visible');
        stopAnalyzePoller();
        renderLocationOnlyDetail();
        renderDamagedNotice(data);
        renderWarningNotice(data);
        return;
      }

      if (isGlowDetail(data)) {
        const glowStream = data.stream || selectedSegment?.stream || '';
        titleEl.textContent = glowHeaderTitle({ stream: glowStream });
        titleEl.title = glowStream;
        allScreenFrames = buildGlowFrameChunks(data);
        glowLastItemsJson = JSON.stringify(data.glow?.items || []);
      }

      if (selectedSegment && data.item) {
        selectedSegment = { ...selectedSegment, item: data.item };
        titleEl.textContent = importItemLabel(selectedSegment) || humanizeStreamName(selectedSegment.stream);
      }
      if (data.granola?.title) {
        titleEl.textContent = data.granola.title;
      }
      if (Array.isArray(data.social_items) && data.social_items.length > 0) {
        const firstSocial = data.social_items[0];
        if (firstSocial.item_kind === 'article' && typeof firstSocial.title === 'string' && firstSocial.title.trim()) {
          titleEl.textContent = firstSocial.title.trim();
        } else {
          titleEl.textContent = window.JournalI18n.render(socialKindLabelKey(firstSocial.item_kind));
        }
      }
      buildTabBar(data);
      activateTab(tabToOpen(requestedTabId, data));
      renderDamagedNotice(data);
      renderWarningNotice(data);
    }

    function currentAnalyzingModalities(dataState) {
      return Object.keys(dataState || {}).filter(modality => dataState[modality] === 'analyzing');
    }

    function stopAnalyzePoller() {
      analyzePollTimer?.();
      analyzePollTimer = null;
      analyzePolls = 0;
      analyzePollModalities.clear();
    }

    function updateSelectedSegmentDataState(dataState, reasonCodes = null) {
      if (!selectedSegment) return;
      selectedSegment.data_state = { ...(selectedSegment.data_state || {}), ...dataState };
      if (reasonCodes && typeof reasonCodes === 'object') {
        selectedSegment.processing_reason_code = { ...(selectedSegment.processing_reason_code || {}), ...reasonCodes };
      }
      const matchingSegment = allSegments.find(
        seg => seg.key === selectedSegment.key && seg.stream === selectedSegment.stream
      );
      if (matchingSegment) {
        matchingSegment.data_state = { ...(matchingSegment.data_state || {}), ...dataState };
        if (reasonCodes && typeof reasonCodes === 'object') {
          matchingSegment.processing_reason_code = { ...(matchingSegment.processing_reason_code || {}), ...reasonCodes };
        }
      }
    }

    function applySegmentDataState(dataState, reasonCodes = null) {
      if (!dataState) return;
      updateSelectedSegmentDataState(dataState, reasonCodes);
      buildZoomSegments();
      refreshSegmentIndicators();
    }

    function rerenderSegmentAfterAnalysis(data, preferredTab = activeTab) {
      // The reader stays where they were, and sound that was playing goes on.
      const player = [...(tabPanes[preferredTab]?.querySelectorAll('audio[data-audio-url]') || [])]
        .find(audio => audio.paused === false);
      const playing = player
        ? { url: player.dataset.audioUrl, at: player.currentTime, rate: player.playbackRate }
        : null;
      const scrolled = contentEl.scrollTop;
      stopAllAudioIn(panel);
      currentVideoFiles = {};
      currentImageFiles = {};
      tabPanes = {};
      tabEntryCounts = {};
      activeTab = null;
      screenDecoded = false;
      frameCapture.clear();
      renderLoadedSegmentData(data, preferredTab);
      contentEl.scrollTop = scrolled;
      // A screen's entries come once its frames are read.
      if (activeTab === 'screen') tabPanes.screen._returnTo = scrolled;
      const players = playing ? [...(tabPanes[activeTab]?.querySelectorAll('audio[data-audio-url]') || [])] : [];
      const next = players.find(audio => audio.dataset.audioUrl === playing.url)
        || players.find(audio => audio.dataset.role === 'segment-audio');
      if (next) {
        // The one player now belongs to the file that just finished.
        if (next.dataset.audioUrl !== playing.url) {
          next.src = playing.url;
          next.dataset.audioUrl = playing.url;
        }
        next.currentTime = playing.at;
        // Finding the length of a file without one seeks, then returns here.
        tabPanes[activeTab]._speechCueSeconds = playing.at;
        next.playbackRate = playing.rate;
        next.play()?.catch?.(() => {});
      }
    }

    function showAnalyzeError(button, message) {
      const action = button.closest('.surface-state-action') || button.parentElement;
      if (!action) return;
      action.parentElement?.querySelectorAll('.tr-analyze-error').forEach(el => el.remove());
      const errorEl = document.createElement('p');
      errorEl.className = 'tr-analyze-error';
      errorEl.setAttribute('role', 'alert');
      errorEl.textContent = message || window.JournalI18n.render('journal.window.transcripts.visible.text.analysis.request.failed');
      action.insertAdjacentElement('afterend', errorEl);
    }

    function renderAnalyzeStateInPlace(button, modality, state) {
      const surface = button.closest('.surface-state');
      if (!surface || !segmentData) return;
      const replacement = renderDataStateAffordance(modality, state, segmentData);
      if (replacement) {
        surface.outerHTML = replacement;
      }
    }

    async function performAnalyzeNow(button, modality) {
      if (!selectedSegment || !modality) return;
      const seg = selectedSegment;
      button.disabled = true;
      button.setAttribute('aria-busy', 'true');
      button.closest('.surface-state')?.querySelectorAll('.tr-analyze-error').forEach(el => el.remove());

      const segDay = day;
      const url = segmentUrl(seg);
      let seen = null;
      const tell = ({ state, value, error }) => {
        if (!drawnAt(seg, segDay, state, button)) return;
        if (state === 'saved') {
          const states = (value || seen)?.data_state || { ...segmentData?.data_state, [modality]: 'analyzing' };
          segmentData = { ...(segmentData || {}), data_state: states };
          applySegmentDataState(states);
          const drawn = button.isConnected ? button
            : [...panel.querySelectorAll('.tr-analyze-action')].find((other) => other.dataset.modality === modality);
          if (drawn) renderAnalyzeStateInPlace(drawn, modality, 'analyzing');
          startAnalyzePoller([modality]);
          return;
        }
        button.disabled = false;
        button.removeAttribute('aria-busy');
        button.closest('.surface-state')?.querySelectorAll('.tr-analyze-error').forEach(el => el.remove());
        showAnalyzeError(button, window.SolWrites.unsettledText(state)
          || (typeof error?.serverMessage === 'string' && error.serverMessage.trim())
          || analysisRefused());
      };
      tell(await window.SolWrites.settle(ctx, {
        subject: `analyze ${url} ${modality}`,
        intent: 'start',
        kind: 'analyze',
        refused: [400, 404, 'invalid_segment_or_stream'],
        send: () => postJson(`${url}/reprocess`, { modality }),
        check: async () => {
          seen = await readSegment(url);
          return seen;
        },
        shown: (read) => ['analyzing', 'analyzed'].includes(read?.data_state?.[modality]),
        late: tell,
      }));
    }

    async function pollAnalyzeState() {
      if (!selectedSegment || analyzePollModalities.size === 0) {
        stopAnalyzePoller();
        return;
      }
      analyzePolls += 1;
      if (analyzePolls * ANALYZE_POLL_INTERVAL_MS > ANALYZE_POLL_MAX_MS) {
        stopAnalyzePoller();
        return;
      }

      const seg = selectedSegment;
      const timer = analyzePollTimer;
      const signal = currentSegmentAbort?.signal;
      const retired = () => signal?.aborted || timer !== analyzePollTimer || !analyzePollModalities.size;
      try {
        const response = await dayFetch(`/app/transcripts/api/segment/${day}/${seg.stream}/${seg.key}`, { signal });
        if (retired()) return;
        if (!response.ok) {
          if (analyzePollModalities.has('glow') && response.status === 404) {
            stopAnalyzePoller();
          }
          return;
        }
        const data = await response.json();
        if (retired() || !selectedSegment || selectedSegment.key !== seg.key || selectedSegment.stream !== seg.stream) {
          return;
        }
        if (data?.trash && !data.glow && !data.media) {
          stopAnalyzePoller();
          showSelectedTrash(seg, data.trash);
          return;
        }
        if (analyzePollModalities.has('glow')) {
          if (isGlowDetail(data)) {
            const items = Array.isArray(data.glow?.items) ? data.glow.items : [];
            const glowState = data.data_state?.glow;
            const stillPending = glowState === 'pending'
              || glowState === 'analyzing'
              || items.some(item => item && item.state === 'pending');
            const nextJson = JSON.stringify(items);
            segmentData = data;
            allScreenFrames = buildGlowFrameChunks(data);
            if (nextJson !== glowLastItemsJson) {
              glowLastItemsJson = nextJson;
              if (tabPanes.glow) renderGlowTimeline(data, tabPanes.glow);
              if (tabPanes.audio) renderGlowAudioTab(data, tabPanes.audio);
              if (tabPanes.frames) renderGlowFramesTab(data, tabPanes.frames);
            }
            if (data.data_state?.glow) {
              applySegmentDataState(data.data_state, data.processing_reason_code);
            }
            if (!stillPending) {
              stopAnalyzePoller();
            }
            return;
          }
        }
        const dataState = data.data_state || {};
        segmentData = data;
        applySegmentDataState(dataState, data.processing_reason_code);

        const watched = [...analyzePollModalities];
        // Whatever it became, the run that was watched is over. An import is
        // watched while it waits, too.
        const complete = watched.every(modality => (
          dataState[modality] !== 'analyzing'
          && !(modality === 'transaction' && dataState[modality] === 'pending')
        ));
        if (complete) {
          const preferredTab = activeTab;
          stopAnalyzePoller();
          // Redrawing in place covers the words and recordings, not screens.
          if (hasAudioSpeechSources(data) && watched.every(modality => modality === 'audio')) {
            reconcileLoadedSegmentInPlace(data);
          } else {
            rerenderSegmentAfterAnalysis(data, preferredTab);
          }
        } else if (hasAudioSpeechSources(data)) {
          reconcileLoadedSegmentInPlace(data);
        }
      } catch (err) {
        if (!signal?.aborted) console.debug('transcripts: analysis poll failed', err);
      }
    }

    function startAnalyzePoller(modalities) {
      modalities.forEach(modality => analyzePollModalities.add(modality));
      if (analyzePollTimer) return;
      analyzePolls = 0;
      analyzePollTimer = ctx.visibleInterval(pollAnalyzeState, ANALYZE_POLL_INTERVAL_MS);
    }

    function signalTimestampLabel(value) {
      if (!value) return '';
      if (window.JournalClock && typeof window.JournalClock.formatInstant === 'function') {
        const formatted = window.JournalClock.formatInstant(value);
        if (formatted) return formatted;
      }
      const parsed = new Date(value);
      if (Number.isNaN(parsed.getTime())) return String(value);
      return parsed.toLocaleString([], {
        month: 'short',
        day: 'numeric',
        hour: 'numeric',
        minute: '2-digit',
        second: '2-digit'
      });
    }

    function signalValue(value) {
      if (value === null || value === undefined || value === '') return '-';
      if (typeof value === 'number') {
        return Number.isInteger(value) ? String(value) : value.toFixed(6).replace(/0+$/, '').replace(/\.$/, '');
      }
      if (typeof value === 'boolean') return value ? window.JournalI18n.render('journal.window.transcripts.signals.yes') : window.JournalI18n.render('journal.window.transcripts.signals.no');
      return String(value);
    }

    function renderSignalRow(label, value) {
      return `<div class="tr-signal-row"><div class="tr-signal-label">${escapeHtml(label)}</div><div class="tr-signal-value">${escapeHtml(signalValue(value))}</div></div>`;
    }

    function renderSignalSection(title, bodyHtml) {
      if (!bodyHtml) return '';
      return `<section class="tr-signal-section"><h3>${escapeHtml(title)}</h3><div class="tr-signal-body">${bodyHtml}</div></section>`;
    }

    function signalEventsOf(data, eventType) {
      return (data.signals?.events || []).filter(event => event.event_type === eventType);
    }

    function latestSignal(data, eventType) {
      const events = signalEventsOf(data, eventType);
      return events.length ? events[events.length - 1] : null;
    }

    function renderSignalsTab(data, targetEl) {
      const signals = data.signals || {};
      const events = Array.isArray(signals.events) ? signals.events : [];
      const counts = signals.counts || {};
      if (events.length === 0) {
        targetEl.innerHTML = window.SurfaceState.empty({
          icon: window.ConveyIcons.svg('activity'),
          heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.no.signal.context'),
          desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.this.segment.has.no.imported.mentra')
        });
        return;
      }

      const countChips = Object.entries(counts)
        .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
        .map(([type, count]) => `<span class="tr-signal-chip"><strong>${count}</strong>${escapeHtml(type)}</span>`)
        .join('');

      let html = `<div class="tr-signals">`;
      html += `<div class="tr-signal-summary">${countChips}</div>`;

      const locationEvents = signalEventsOf(data, 'location_update');
      const latestLocation = latestSignal(data, 'location_update');
      if (latestLocation) {
        const payload = latestLocation.payload || {};
        html += renderSignalSection(
          window.JournalI18n.render('journal.window.transcripts.signals.section.location'),
          renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.updates'), locationEvents.length)
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.latest'), signalTimestampLabel(latestLocation.timestamp))
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.latitude'), payload.lat)
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.longitude'), payload.lng)
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.accuracy'), payload.accuracy ? `${payload.accuracy} m` : '')
        );
      }

      const latestBattery = latestSignal(data, 'glasses_battery');
      if (latestBattery) {
        const payload = latestBattery.payload || {};
        html += renderSignalSection(
          window.JournalI18n.render('journal.window.transcripts.signals.section.glasses.battery'),
          renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.latest'), signalTimestampLabel(latestBattery.timestamp))
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.level'), payload.level !== undefined ? `${payload.level}%` : '')
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.charging'), payload.charging)
        );
      }

      const photoTypes = [
        'button_press',
        'photo_request_started',
        'photo_request_accepted',
        'photo_request_succeeded',
        'photo_request_failed',
        'photo_request_skipped',
        'photo_input_ignored'
      ];
      const photoRows = photoTypes
        .filter(type => counts[type])
        .map(type => renderSignalRow(type, counts[type]))
        .join('');
      if (photoRows) {
        html += renderSignalSection(window.JournalI18n.render('journal.window.transcripts.window.explanation.photos.and.button.presses'), photoRows);
      }

      const capabilities = latestSignal(data, 'capabilities_update') || latestSignal(data, 'session_start');
      if (capabilities?.payload?.capabilities) {
        const caps = capabilities.payload.capabilities;
        html += renderSignalSection(
          window.JournalI18n.render('journal.window.transcripts.signals.section.device.capabilities'),
          renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.camera'), caps.hasCamera)
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.microphone'), caps.hasMicrophone)
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.speaker'), caps.hasSpeaker)
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.button'), caps.hasButton)
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.wifi'), caps.hasWifi)
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.camera.resolution'), caps.camera?.resolution ? `${caps.camera.resolution.width}x${caps.camera.resolution.height}` : '')
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.video.recording'), caps.camera?.video?.canRecord)
        );
      }

      const calendar = signals.calendar || {};
      const calendarEvents = Array.isArray(calendar.events) ? calendar.events : [];
      if (calendarEvents.length > 0) {
        const items = calendarEvents.slice(0, 12).map(event => {
          const when = window.JournalFormat.clockSpan(signalTimestampLabel(event.dtStart), signalTimestampLabel(event.dtEnd));
          const timing = event.seen_count > 1
            ? window.JournalI18n.render('journal.window.transcripts.signals.calendar.repeated', [
              ...transcriptCount('visits', event.seen_count), ['range', when],
            ])
            : when;
          return `<li><strong>${escapeHtml(event.title || window.JournalI18n.render('journal.window.transcripts.status.text.untitled.event'))}</strong><br><span class="tr-signal-label">${escapeHtml(timing)}</span></li>`;
        }).join('');
        const hiddenEvents = calendarEvents.length - 12;
        const more = hiddenEvents > 0
          ? `<div class="tr-signal-label">${window.JournalI18n.renderHtml('journal.window.transcripts.signals.calendar.hidden.count', [['quantity', window.JournalI18n.cardinalQuantity(hiddenEvents)], ['count', String(hiddenEvents)]])}</div>`
          : '';
        html += renderSignalSection(
          window.JournalI18n.render('journal.window.transcripts.signals.section.calendar.snapshot'),
          renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.raw.rows'), calendar.total || 0)
          + renderSignalRow(window.JournalI18n.render('journal.window.transcripts.signals.row.unique.events'), calendar.unique || calendarEvents.length)
          + `<ul class="tr-signal-list">${items}</ul>${more}`
        );
      }

      const latestRaw = events.slice(-12).reverse();
      html += `<details class="tr-signal-raw"><summary>${window.JournalI18n.renderHtml('journal.window.transcripts.disclosure.label.recent.raw.signal.rows')}</summary><pre>${escapeHtml(JSON.stringify(latestRaw, null, 2))}</pre></details>`;
      html += `</div>`;
      targetEl.innerHTML = html;
      const summary = targetEl.querySelector('.tr-signal-summary');
      if (summary && window.JournalClock && typeof window.JournalClock.placeNote === 'function') {
        window.JournalClock.placeNote(summary, { inside: false });
      }
    }

    function trCopy(key) {
      const values = {
        TR_SPEAKER_CHANGE_LABEL: TR_COPY.TR_SPEAKER_CHANGE_LABEL || '',
        TR_SPEAKER_ASSIGN_LABEL: TR_COPY.TR_SPEAKER_ASSIGN_LABEL || '',
        TR_SPEAKER_PICKER_TITLE: TR_COPY.TR_SPEAKER_PICKER_TITLE || '',
        TR_SPEAKER_PICKER_SEARCH_PLACEHOLDER: TR_COPY.TR_SPEAKER_PICKER_SEARCH_PLACEHOLDER || '',
        TR_SPEAKER_PICKER_OWNER: TR_COPY.TR_SPEAKER_PICKER_OWNER || '',
        TR_SPEAKER_OWNER_NAME: TR_COPY.TR_SPEAKER_OWNER_NAME || '',
        TR_SPEAKER_PICKER_EMPTY: TR_COPY.TR_SPEAKER_PICKER_EMPTY || '',
        TR_SPEAKER_SOMEONE_ELSE: TR_COPY.TR_SPEAKER_SOMEONE_ELSE || '',
        TR_SPEAKER_PICKER_NO_RESULTS: TR_COPY.TR_SPEAKER_PICKER_NO_RESULTS || '',
        TR_SPEAKER_UNKNOWN_CHIP: TR_COPY.TR_SPEAKER_UNKNOWN_CHIP || '',
        TR_SPEAKER_VOICE_ASSISTIVE: TR_COPY.TR_SPEAKER_VOICE_ASSISTIVE || '',
        TR_SPEAKER_VOICE_NAMED_ASSISTIVE: TR_COPY.TR_SPEAKER_VOICE_NAMED_ASSISTIVE || '',
        TR_SPEAKER_VOICE_SCOPE: TR_COPY.TR_SPEAKER_VOICE_SCOPE || '',
        TR_SPEAKER_VOICE_SCOPE_NOTE: TR_COPY.TR_SPEAKER_VOICE_SCOPE_NOTE || '',
        TR_SPEAKER_CONFIDENCE_HIGH: TR_COPY.TR_SPEAKER_CONFIDENCE_HIGH || '',
        TR_SPEAKER_CONFIDENCE_UNKNOWN: TR_COPY.TR_SPEAKER_CONFIDENCE_UNKNOWN || '',
        TR_SPEAKER_MARGIN_OWNER: TR_COPY.TR_SPEAKER_MARGIN_OWNER || '',
        TR_SPEAKER_MARGIN_ACOUSTIC: TR_COPY.TR_SPEAKER_MARGIN_ACOUSTIC || '',
        TR_SPEAKER_ACTION_UNAVAILABLE: TR_COPY.TR_SPEAKER_ACTION_UNAVAILABLE || '',
        TR_SPEAKER_NO_EMBEDDING: TR_COPY.TR_SPEAKER_NO_EMBEDDING || '',
        TR_SPEAKER_CORRECT_RETRY: TR_COPY.TR_SPEAKER_CORRECT_RETRY || '',
        TR_SPEAKER_CORRECT_BUSY: TR_COPY.TR_SPEAKER_CORRECT_BUSY || '',
        TR_SPEAKER_OWNER_TOO_CLOSE: TR_COPY.TR_SPEAKER_OWNER_TOO_CLOSE || '',
        TR_SPEAKER_OWNER_IDENTITY_REQUIRED: TR_COPY.TR_SPEAKER_OWNER_IDENTITY_REQUIRED || '',
        TR_SPEAKER_ALREADY_CORRECT: TR_COPY.TR_SPEAKER_ALREADY_CORRECT || '',
        TR_SPEAKER_PROPAGATION_DISMISS: TR_COPY.TR_SPEAKER_PROPAGATION_DISMISS || '',
        TR_SPEAKER_PICKER_UNKNOWN: TR_COPY.TR_SPEAKER_PICKER_UNKNOWN || '',
        TR_SPEAKER_PICKER_GUESS: TR_COPY.TR_SPEAKER_PICKER_GUESS || '',
        TR_SPEAKER_LINE_ONLY: TR_COPY.TR_SPEAKER_LINE_ONLY || '',
        TR_SPEAKER_OWNER_SET: TR_COPY.TR_SPEAKER_OWNER_SET || '',
        TR_SPEAKER_OWNER_UNKNOWN_CHIP: TR_COPY.TR_SPEAKER_OWNER_UNKNOWN_CHIP || '',
        TR_SPEAKER_LINE_REFUSED: TR_COPY.TR_SPEAKER_LINE_REFUSED || '',
        TR_SPEAKER_LINE_SOURCE: TR_COPY.TR_SPEAKER_LINE_SOURCE || '',
        TR_SPEAKER_LINE_CHANGED: TR_COPY.TR_SPEAKER_LINE_CHANGED || '',
        TR_SPEAKER_LINE_OWNER: TR_COPY.TR_SPEAKER_LINE_OWNER || '',
        TR_SPEAKER_LINE_PERSON: TR_COPY.TR_SPEAKER_LINE_PERSON || '',
        TR_SPEAKER_LINE_UNREADABLE: TR_COPY.TR_SPEAKER_LINE_UNREADABLE || ''
      };
      return values[key] || '';
    }

    function speakerNameForLabel(label) {
      if (!label) return '';
      if (label.is_owner) return trCopy('TR_SPEAKER_OWNER_NAME');
      return String(label.name || label.entity_id || '');
    }

    function speakerMarginText(label) {
      const parts = [];
      if (label?.owner_margin_declined) {
        parts.push(trCopy('TR_SPEAKER_MARGIN_OWNER'));
      }
      if (label?.acoustic_margin_declined) {
        parts.push(trCopy('TR_SPEAKER_MARGIN_ACOUSTIC'));
      }
      return window.JournalI18n.list(parts.filter(Boolean));
    }

    function speakerVoiceChipModel(voice) {
      if (voice.name) {
        return {
          text: window.JournalI18n.render('journal.window.transcripts.speaker.chip.probable.name', [['speaker_name', String(voice.name)]]),
          dotClass: 'tr-speaker-dot-medium',
          neutral: false,
          assistive: trCopy('TR_SPEAKER_VOICE_NAMED_ASSISTIVE')
        };
      }
      return {
        text: window.JournalI18n.render('journal.window.transcripts.speaker.chip.voice.number', [['voice_number', String(voice.voice_id ?? '')]]),
        dotClass: '',
        neutral: true,
        assistive: trCopy('TR_SPEAKER_VOICE_ASSISTIVE')
      };
    }

    function speakerChipModel(item) {
      const label = item.speaker_label || item.speaker_candidate || null;
      // A line carrying the owner's own answer shows that answer, marked as theirs.
      if (item.owner_line_label) {
        const named = item.owner_line_label.speaker && label;
        return {
          text: named ? speakerNameForLabel(label) : trCopy('TR_SPEAKER_OWNER_UNKNOWN_CHIP'),
          dotClass: '',
          neutral: !named,
          assistive: trCopy('TR_SPEAKER_OWNER_SET'),
          ownerSet: true
        };
      }
      if (!label && item.speaker_voice) {
        return speakerVoiceChipModel(item.speaker_voice);
      }
      if (!label && item.speaker_attribution) {
        return {
          text: item.speaker_attribution,
          dotClass: '',
          neutral: true,
          assistive: GRANOLA_COPY.speakerAssistive
        };
      }
      if (!label || label.confidence_state === 'unknown') {
        return {
          text: trCopy('TR_SPEAKER_UNKNOWN_CHIP'),
          dotClass: '',
          neutral: true,
          assistive: trCopy('TR_SPEAKER_CONFIDENCE_UNKNOWN')
        };
      }

      const name = speakerNameForLabel(label);
      const hasMargin = !!(label.owner_margin_declined || label.acoustic_margin_declined);
      if (item.speaker_candidate || hasMargin) {
        return {
          text: label.is_owner
            ? window.JournalI18n.render('journal.window.transcripts.speaker.chip.maybe.owner')
            : window.JournalI18n.render('journal.window.transcripts.speaker.chip.maybe.name', [['speaker_name', name]]),
          dotClass: 'tr-speaker-dot-medium',
          neutral: false,
          assistive: speakerMarginText(label)
        };
      }

      if (label.confidence_state === 'high') {
        return {
          text: name,
          dotClass: 'tr-speaker-dot-high',
          neutral: false,
          assistive: trCopy('TR_SPEAKER_CONFIDENCE_HIGH')
        };
      }

      return {
        text: label.is_owner
          ? window.JournalI18n.render('journal.window.transcripts.speaker.chip.probable.owner')
          : window.JournalI18n.render('journal.window.transcripts.speaker.chip.probable.name', [['speaker_name', name]]),
        dotClass: 'tr-speaker-dot-medium',
        neutral: false,
        assistive: ''
      };
    }

    function speakerCurrentEntityId(item) {
      return item.speaker_label?.entity_id || '';
    }

    function speakerActionUnavailableReason(item, data) {
      const labels = data.speaker_labels || {};
      if (!labels.present || !labels.loaded) {
        return trCopy('TR_SPEAKER_ACTION_UNAVAILABLE');
      }
      if (!item.has_embedding) {
        return trCopy('TR_SPEAKER_NO_EMBEDDING');
      }
      if (item.speaker_actionable !== true) {
        return trCopy('TR_SPEAKER_ACTION_UNAVAILABLE');
      }
      return '';
    }

    function renderSpeakerChipInner(model) {
      const dot = model.dotClass
        ? `<span class="tr-speaker-dot ${model.dotClass}" aria-hidden="true"></span>`
        : '';
      const assistive = model.assistive
        ? `<span class="sr-only">, ${escapeHtml(model.assistive)}</span>`
        : '';
      const ownerSet = model.ownerSet && window.ConveyIcons
        ? `<span class="tr-speaker-owner-set" aria-hidden="true">${window.ConveyIcons.svg('pencil')}</span>`
        : '';
      return `${dot}<span class="tr-speaker-name">${escapeHtml(model.text)}</span>${ownerSet}${assistive}`;
    }

    function ownerAnswersUnreadable(data) {
      return (data?.warning_details || []).some(warning => warning && warning.type === 'owner_line_labels');
    }

    // Whether the owner can say who spoke this one line: it has a statement id
    // in the source the segment says who spoke from, and the segment's earlier
    // answers can be read.
    function lineAnswerable(item, data) {
      const labels = data?.speaker_labels || {};
      return typeof item.sentence_id === 'number'
        && !!item.speaker_source
        && !ownerAnswersUnreadable(data)
        && !labels.ambiguous
        && (!labels.source || labels.source === item.speaker_source);
    }

    function voiceChipId(item) {
      const voice = item.speaker_voice;
      if (item.speaker_label || item.speaker_candidate || !voice) return '';
      const id = Number(voice.voice_id);
      return Number.isFinite(id) && id > 0 ? String(id) : '';
    }

    function renderSpeakerSlot(item, idx, data) {
      const model = speakerChipModel(item);
      const unavailableReason = speakerActionUnavailableReason(item, data);
      const currentSpeaker = speakerCurrentEntityId(item);
      const voiceId = voiceChipId(item);
      const answerable = lineAnswerable(item, data);
      const ownerSet = !!item.owner_line_label;
      if (unavailableReason && !voiceId && !answerable) {
        return `
          <span class="tr-speaker-disabled" title="${escapeHtml(unavailableReason)}">
            <span class="tr-speaker-chip${model.neutral ? ' tr-speaker-chip-neutral' : ''}">
              ${renderSpeakerChipInner(model)}
            </span>
            <span class="sr-only">${escapeHtml(unavailableReason)}</span>
          </span>
        `;
      }

      const actionLabel = currentSpeaker
        ? trCopy('TR_SPEAKER_CHANGE_LABEL')
        : trCopy('TR_SPEAKER_ASSIGN_LABEL');
      const sentenceId = Number(item.sentence_id);
      return `
        <button
          type="button"
          class="tr-speaker-button${model.neutral ? ' tr-speaker-chip-neutral' : ''}"
          data-action="speaker-picker"
          data-idx="${idx}"
          data-day="${escapeHtml(day)}"
          data-stream="${escapeHtml(selectedSegment?.stream || '')}"
          data-stream-layout="${escapeHtml(selectedSegment?.stream_layout || '')}"
          data-segment-key="${escapeHtml(selectedSegment?.key || '')}"
          data-sentence-id="${Number.isFinite(sentenceId) ? sentenceId : ''}"
          data-line-words="${escapeHtml(speakerLineWords(item.markdown))}"
          data-speaker-source="${escapeHtml(item.speaker_source || '')}"
          data-review-candidate="${escapeHtml(item.speaker_candidate?.entity_id || '')}"
          data-review-revision="${escapeHtml(item.review_revision || '')}"
          data-voice-id="${escapeHtml(voiceId)}"
          data-voice-sentence-count="${escapeHtml(String(item.speaker_voice?.sentence_count || ''))}"
          data-voice-recording-count="${escapeHtml(String(item.speaker_voice?.recording_count || ''))}"
          data-voice-only="${voiceId && unavailableReason && !answerable ? '1' : ''}"
          data-line-answerable="${answerable ? '1' : ''}"
          data-owner-set="${ownerSet ? '1' : ''}"
          data-teach="${!unavailableReason && !ownerSet ? '1' : ''}"
          aria-haspopup="dialog"
          aria-expanded="false"
          aria-label="${escapeHtml(item.speaker_candidate ? model.text + ', ' + actionLabel : actionLabel)}"
        >
          ${renderSpeakerChipInner(model)}
        </button>
      `;
    }

    function loadKnownSpeakers() {
      if (!knownSpeakersPromise) {
        knownSpeakersPromise = apiJson('/app/speakers/api/speakers/known')
          .then(payload => {
            knownSpeakers = Array.isArray(payload?.speakers) ? payload.speakers : [];
            return knownSpeakers;
          })
          .catch(err => {
            knownSpeakersPromise = null;
            throw err;
          });
      }
      return knownSpeakersPromise;
    }

    // Every person in the journal the owner can say spoke a line: admitted,
    // not hidden, and not the owner, who has their own choice.
    function loadJournalPeople() {
      if (!journalPeoplePromise) {
        journalPeoplePromise = apiJson('/app/entities/api/journal')
          .then(payload => {
            journalPeople = (Array.isArray(payload?.entities) ? payload.entities : [])
              .filter(entity => entity && entity.type === 'Person' && !entity.blocked && !entity.is_principal && entity.entity_id)
              .map(entity => ({ entity_id: String(entity.entity_id), name: String(entity.name || entity.entity_id) }))
              .sort((a, b) => a.name.localeCompare(b.name));
            return journalPeople;
          })
          .catch(err => {
            journalPeoplePromise = null;
            throw err;
          });
      }
      return journalPeoplePromise;
    }

    // A line's first words, without a leading "(mic)"-style source note.
    function speakerLineWords(text) {
      const words = String(text || '').replace(/^\s*\([^()]{1,24}\)\s*/, '').trim().split(/\s+/).filter(Boolean);
      return words.slice(0, 8).join(' ') + (words.length > 8 ? '…' : '');
    }

    function speakerPickerVoiceNaming(trigger) {
      const voiceScoped = !!trigger.dataset.voiceId;
      return voiceScoped && trigger.dataset.voiceOnly === '1';
    }

    function speakerPickerOptions(people, query, options = {}) {
      const normalized = window.JournalI18n.filterText(String(query || '').trim());
      const filtered = people.filter(person => {
        if (!normalized) return true;
        return window.JournalI18n.filterText(person.name || person.entity_id || '').includes(normalized);
      });
      const lineChoices = !options.voiceNaming;
      // The line's own answers come first, then the people, and last the way
      // out to the speakers page, which leaves this page.
      return [
        ...(lineChoices ? [{ kind: 'owner', name: trCopy('TR_SPEAKER_PICKER_OWNER'), entity_id: '' }] : []),
        ...(lineChoices ? [{ kind: 'unknown', name: trCopy('TR_SPEAKER_PICKER_UNKNOWN'), entity_id: '' }] : []),
        ...(lineChoices && options.ownerSet ? [{ kind: 'guess', name: trCopy('TR_SPEAKER_PICKER_GUESS'), entity_id: '' }] : []),
        ...filtered.map(person => ({
          kind: 'known',
          name: String(person.name || person.entity_id || ''),
          entity_id: String(person.entity_id || '')
        })),
        ...(options.teach ? [{ kind: 'someone_else', name: trCopy('TR_SPEAKER_SOMEONE_ELSE'), entity_id: '', handoff: true }] : [])
      ];
    }

    function speakerPickerOptionHtml(option, trigger) {
      const data = `data-speaker-option="${escapeHtml(option.kind)}" data-speaker-id="${escapeHtml(option.entity_id)}" data-speaker-name="${escapeHtml(option.name)}"`;
      if (option.handoff) {
        return `<hr class="tr-speaker-picker-divider"><a class="tr-speaker-picker-option tr-speaker-picker-handoff" href="${escapeHtml(speakerStatementHandoffUrl(trigger))}" ${data} data-speaker-handoff="statement">${escapeHtml(option.name)}</a>`;
      }
      return `<button type="button" class="tr-speaker-picker-option" ${data}>${escapeHtml(option.name)}</button>`;
    }

    // The line a picker answers for: its time and first words, which head the
    // picker on a phone, where the line itself may be out of sight.
    function speakerPickerLine(trigger) {
      const time = trigger.closest('.tr-entry')?.querySelector('.tr-entry-time')?.textContent || '';
      const words = trigger.dataset.lineWords || '';
      return time && words ? { time, words } : null;
    }

    function speakerPickerTitleHtml(trigger) {
      const line = speakerPickerLine(trigger);
      const any = `<span class="tr-speaker-picker-title-any">${escapeHtml(trCopy('TR_SPEAKER_PICKER_TITLE'))}</span>`;
      if (!line) return `<div class="tr-speaker-picker-title">${any}</div>`;
      return `<div class="tr-speaker-picker-title tr-speaker-picker-title--line">${any}<span class="tr-speaker-picker-title-line"><span class="tr-speaker-picker-title-time">${escapeHtml(line.time)}</span> <span class="tr-speaker-picker-title-words">${escapeHtml(line.words)}</span></span></div>`;
    }

    function lineOnlyHtml() {
      const link = document.createElement('a');
      link.setAttribute('href', '/app/speakers/');
      link.dataset.copyKey = 'TR_SPEAKER_LINE_ONLY_LINK';
      const body = document.createElement('p');
      body.dataset.copyKey = 'TR_SPEAKER_LINE_ONLY_BODY';
      body.append(...window.JournalI18n.renderMarkup('journal.window.transcripts.speaker.line.only.help', [], { elements: { link } }));
      const bodyHtml = body.outerHTML;
      return `<div class="tr-speaker-picker-line-only" data-copy-key="TR_SPEAKER_LINE_ONLY">${window.Drawer.render({ id: 'speaker-line-only', label: trCopy('TR_SPEAKER_LINE_ONLY'), bodyHtml })}</div>`;
    }

    function positionSpeakerPicker(trigger, popover) {
      const rect = trigger.getBoundingClientRect();
      const margin = 12;
      const left = Math.min(
        Math.max(margin, rect.left),
        Math.max(margin, window.innerWidth - popover.offsetWidth - margin)
      );
      const preferredTop = rect.bottom + 6;
      const fallbackTop = rect.top - popover.offsetHeight - 6;
      const top = preferredTop + popover.offsetHeight + margin <= window.innerHeight
        ? preferredTop
        // Not under a desktop app's window buttons.
        : Math.max(margin + (parseFloat(getComputedStyle(document.documentElement).scrollPaddingTop) || 0), fallbackTop);
      popover.style.left = `${left}px`;
      popover.style.top = `${top}px`;
    }

    function speakerPickerFocusable(popover) {
      return [...popover.querySelectorAll(
        'button:not([disabled]), input:not([disabled]), a[href], summary, [tabindex]:not([tabindex="-1"])'
      )];
    }

    function trapSpeakerPickerTab(e) {
      const popover = activeSpeakerPicker?.popover;
      if (!popover) return;
      const focusable = speakerPickerFocusable(popover);
      if (focusable.length === 0) return;
      const currentIndex = focusable.indexOf(document.activeElement);
      const nextIndex = e.shiftKey
        ? (currentIndex <= 0 ? focusable.length - 1 : currentIndex - 1)
        : (currentIndex >= focusable.length - 1 ? 0 : currentIndex + 1);
      e.preventDefault();
      focusable[nextIndex].focus();
    }

    function handleSpeakerPickerKeydown(e) {
      if (!activeSpeakerPicker) return;
      if (e.key === 'Escape') {
        e.preventDefault();
        closeSpeakerPicker();
        return;
      }
      if (e.key === 'Tab') {
        trapSpeakerPickerTab(e);
      }
    }

    function handleSpeakerPickerOutsidePointer(e) {
      if (!activeSpeakerPicker) return;
      const { popover, trigger } = activeSpeakerPicker;
      if (popover.contains(e.target) || trigger.contains(e.target)) return;
      closeSpeakerPicker({ restoreFocus: false });
    }

    function handleSpeakerPickerReposition() {
      if (!activeSpeakerPicker) return;
      positionSpeakerPicker(activeSpeakerPicker.trigger, activeSpeakerPicker.popover);
    }

    function closeSpeakerPicker(options = {}) {
      if (!activeSpeakerPicker) return;
      const { popover, trigger } = activeSpeakerPicker;
      activeSpeakerPicker = null;
      popover.remove();
      trigger.setAttribute('aria-expanded', 'false');
      document.removeEventListener('keydown', handleSpeakerPickerKeydown);
      document.removeEventListener('pointerdown', handleSpeakerPickerOutsidePointer, true);
      window.removeEventListener('resize', handleSpeakerPickerReposition, true);
      window.removeEventListener('scroll', handleSpeakerPickerReposition, true);
      if (options.restoreFocus !== false && document.contains(trigger)) {
        trigger.focus();
      }
    }

    function speakerStatementHandoffUrl(trigger) {
      const pairs = [
        ['voice_day', trigger.dataset.day || day || ''],
        ['voice_stream_layout', trigger.dataset.streamLayout || selectedSegment?.stream_layout || ''],
        ['voice_stream', trigger.dataset.stream || selectedSegment?.stream || ''],
        ['voice_segment_key', trigger.dataset.segmentKey || selectedSegment?.key || ''],
        ['voice_source', trigger.dataset.speakerSource || ''],
        ['voice_sentence_id', trigger.dataset.sentenceId || '']
      ];
      const query = pairs
        .map(([key, value]) => `${key}=${encodeURIComponent(value)}`)
        .join('&');
      return `/app/speakers/?${query}`;
    }

    function navigateSpeakerStatementHandoff(trigger) {
      closeSpeakerPicker({ restoreFocus: false });
      openPage(speakerStatementHandoffUrl(trigger));
    }

    function renderSpeakerPickerContent(popover, trigger, query = '') {
      const voiceScoped = !!trigger.dataset.voiceId;
      const voiceOnly = trigger.dataset.voiceOnly === '1';
      const voiceNaming = speakerPickerVoiceNaming(trigger);
      const ownerSet = trigger.dataset.ownerSet === '1';
      // Naming a voice everywhere offers the voices the journal knows; an answer
      // for this line alone can name anyone in the journal.
      const people = voiceNaming ? knownSpeakers : journalPeople;
      const showSearch = people.length > 7;
      const options = speakerPickerOptions(people, query, {
        voiceNaming,
        ownerSet,
        teach: !ownerSet && (voiceScoped || trigger.dataset.teach === '1')
      });
      const knownMatches = options.filter(option => option.kind === 'known');
      const emptyText = people.length === 0
        ? trCopy('TR_SPEAKER_PICKER_EMPTY')
        : (knownMatches.length === 0 ? trCopy('TR_SPEAKER_PICKER_NO_RESULTS') : '');
      popover.innerHTML = `
        <div class="tr-speaker-picker-head">
          ${speakerPickerTitleHtml(trigger)}
          <button type="button" class="tr-speaker-picker-close" aria-label="${escapeHtml(trCopy('TR_SPEAKER_PROPAGATION_DISMISS'))}">×</button>
        </div>
        ${voiceNaming ? '' : lineOnlyHtml()}
        ${showSearch ? `<input class="tr-speaker-picker-search" type="search" value="${escapeHtml(query)}" placeholder="${escapeHtml(trCopy('TR_SPEAKER_PICKER_SEARCH_PLACEHOLDER'))}">` : ''}
        <div class="tr-speaker-picker-list" role="group" aria-label="${escapeHtml(trCopy('TR_SPEAKER_PICKER_TITLE'))}">
          ${options.map(option => speakerPickerOptionHtml(option, trigger)).join('')}
        </div>
        <div class="tr-speaker-picker-tail">
          ${emptyText ? `<div>${escapeHtml(emptyText)}</div>` : ''}
        </div>
      `;

      popover.querySelector('.tr-speaker-picker-close')?.addEventListener('click', e => {
        e.preventDefault();
        e.stopPropagation();
        closeSpeakerPicker();
      });
      popover.querySelector('.tr-speaker-picker-search')?.addEventListener('input', e => {
        renderSpeakerPickerContent(popover, trigger, e.target.value);
        positionSpeakerPicker(trigger, popover);
        popover.querySelector('.tr-speaker-picker-search')?.focus();
      });
      popover.querySelectorAll('.tr-speaker-picker-option').forEach(option => {
        option.addEventListener('click', e => {
          e.preventDefault();
          e.stopPropagation();
          if (option.dataset.speakerHandoff === 'statement') {
            navigateSpeakerStatementHandoff(trigger);
            return;
          }
          const kind = option.dataset.speakerOption;
          performSpeakerSelection(trigger, {
            kind: kind === 'known' ? 'person' : kind,
            entityId: option.dataset.speakerId || '',
            name: option.dataset.speakerName || ''
          });
        });
      });
    }

    function openSpeakerPicker(trigger) {
      if (activeSpeakerPicker?.trigger === trigger) {
        closeSpeakerPicker();
        return;
      }
      closeSpeakerPicker({ restoreFocus: false });
      const popover = document.createElement('div');
      popover.className = 'tr-speaker-popover';
      popover.setAttribute('role', 'dialog');
      popover.setAttribute('aria-label', trCopy('TR_SPEAKER_PICKER_TITLE'));
      popover.tabIndex = -1;
      document.body.appendChild(popover);
      activeSpeakerPicker = { popover, trigger };
      trigger.setAttribute('aria-expanded', 'true');
      renderSpeakerPickerContent(popover, trigger);
      positionSpeakerPicker(trigger, popover);
      ctx.on(document, 'keydown', handleSpeakerPickerKeydown);
      ctx.on(document, 'pointerdown', handleSpeakerPickerOutsidePointer, true);
      ctx.on(window, 'resize', handleSpeakerPickerReposition, true);
      ctx.on(window, 'scroll', handleSpeakerPickerReposition, true);
      Promise.all([
        trigger.dataset.voiceId ? loadKnownSpeakers() : Promise.resolve(knownSpeakers),
        trigger.dataset.lineAnswerable === '1' ? loadJournalPeople() : Promise.resolve(journalPeople)
      ])
        .then(() => {
          if (!activeSpeakerPicker || activeSpeakerPicker.popover !== popover) return;
          renderSpeakerPickerContent(popover, trigger);
          positionSpeakerPicker(trigger, popover);
          const first = popover.querySelector('.tr-speaker-picker-search, .tr-speaker-picker-option, .tr-speaker-picker-close');
          first?.focus();
        })
        .catch(err => {
          if (!activeSpeakerPicker || activeSpeakerPicker.popover !== popover) return;
          renderSpeakerStatus(
            trigger.closest('[data-speaker-slot]'),
            window.SurfaceState.serverMessageFrom(err) || trCopy('TR_SPEAKER_ACTION_UNAVAILABLE'),
            { error: true }
          );
        });
      requestAnimationFrame(() => {
        if (!activeSpeakerPicker || activeSpeakerPicker.popover !== popover) return;
        const first = popover.querySelector('.tr-speaker-picker-option, .tr-speaker-picker-close');
        first?.focus();
      });
    }

    function clearSpeakerRowMessages(trigger) {
      const row = trigger.closest('.tr-entry-audio');
      row?.querySelectorAll('.tr-speaker-status, .tr-speaker-offer').forEach(el => el.remove());
    }

    function renderSpeakerStatus(slot, message, options = {}) {
      if (!slot) return;
      slot.parentElement?.querySelectorAll('.tr-speaker-status').forEach(el => el.remove());
      if (!message) return;
      const status = document.createElement('div');
      status.className = `tr-speaker-status${options.error ? ' tr-speaker-status-error' : ''}`;
      status.setAttribute('role', options.error ? 'alert' : 'status');
      if (options.copyKey) status.setAttribute('data-copy-key', options.copyKey);
      const text = document.createElement('span');
      text.textContent = message;
      status.appendChild(text);
      if (options.retry && typeof options.onRetry === 'function') {
        const retry = document.createElement('button');
        retry.type = 'button';
        retry.className = 'tr-speaker-status-retry';
        retry.textContent = options.actionLabel || trCopy('TR_SPEAKER_CORRECT_RETRY');
        retry.addEventListener('click', options.onRetry);
        status.appendChild(retry);
      }
      slot.insertAdjacentElement('afterend', status);
    }

    function speakerFailureMessage(err) {
      if (err.reasonCode === 'speaker_voiceprint_busy' || err.reasonCode === 'speaker_labels_busy') {
        return { message: trCopy('TR_SPEAKER_CORRECT_BUSY') || err.serverMessage, retry: true };
      }
      if (err.reasonCode === 'speaker_owner_voice_too_close') {
        return { message: trCopy('TR_SPEAKER_OWNER_TOO_CLOSE') || err.serverMessage, retry: false };
      }
      if (err.reasonCode === 'speaker_owner_identity_required') {
        return { message: trCopy('TR_SPEAKER_OWNER_IDENTITY_REQUIRED') || err.serverMessage, retry: false };
      }
      return { message: window.SurfaceState.serverMessageFrom(err) || trCopy('TR_SPEAKER_ACTION_UNAVAILABLE'), retry: false };
    }

    function speakerSlotFor(sentenceId, source) {
      const button = Array.from(document.querySelectorAll('[data-action="speaker-picker"]')).find(el => (
        el.dataset.sentenceId === String(sentenceId) && (el.dataset.speakerSource || '') === source
      ));
      return button?.closest('[data-speaker-slot]') || null;
    }

    // One request id per voice and person the owner picked, reused on retry, so a
    // retried tap resumes the same operation instead of starting another.
    const voiceRequestIds = new Map();

    async function performVoiceNaming(ctxInfo, target, confirmButton = null) {
      const slot = ctxInfo.slot || speakerSlotFor(ctxInfo.sentenceId, ctxInfo.source);
      const voiceId = Number(ctxInfo.voiceId);
      const sentenceId = ctxInfo.sentenceId;
      const source = ctxInfo.source || '';
      const intent = `${voiceId}:${target.entityId}`;
      if (!voiceRequestIds.has(intent)) {
        // randomUUID exists only in a secure context; a plain-http page still needs an id.
        const unique = typeof crypto?.randomUUID === 'function'
          ? crypto.randomUUID()
          : `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`;
        voiceRequestIds.set(intent, `transcripts-voice-${unique}`);
      }
      if (confirmButton) {
        confirmButton.disabled = true;
        confirmButton.setAttribute('aria-busy', 'true');
      }
      const naming = {
        voice_id: voiceId,
        entity_id: target.entityId,
        request_id: voiceRequestIds.get(intent),
        day: ctxInfo.day || day,
        stream: ctxInfo.stream || selectedSegment?.stream || '',
        segment_key: ctxInfo.segmentKey || selectedSegment?.key || '',
        source,
        sentence_id: Number(sentenceId)
      };
      const madeIn = selectedSegment;
      const tell = async ({ state, value, error }) => {
        if (!drawnAt(madeIn, naming.day, state, slot, trCopy('TR_SPEAKER_ACTION_UNAVAILABLE'))) return;
        if (confirmButton) {
          confirmButton.disabled = false;
          confirmButton.removeAttribute('aria-busy');
        }
        if (state !== 'saved') {
          // A journal that said why it stopped is worth more than not knowing.
          const failure = error?.reasonCode && state !== 'not_sent'
            ? speakerFailureMessage(error)
            : { message: window.SolWrites.unsettledText(state) || trCopy('TR_SPEAKER_ACTION_UNAVAILABLE'), retry: true };
          renderSpeakerStatus(slot, failure.message, {
            error: true,
            retry: failure.retry,
            onRetry: () => performVoiceNaming(ctxInfo, target)
          });
          return;
        }
        const count = Number(value?.sentences_attributed ?? 0);
        const personName = target.name || target.entityId;
        const message = value && value.status !== 'identified'
          ? trCopy('TR_SPEAKER_ALREADY_CORRECT')
          : value && window.JournalI18n.render('journal.window.transcripts.speaker.voice.named.receipt', [
              ['quantity', window.JournalI18n.cardinalQuantity(count)],
              ['count', String(count)],
              ['person_name', personName]
            ]);
        await loadSegmentContent(selectedSegment, activeTab);
        if (message) renderSpeakerStatus(speakerSlotFor(sentenceId, source), message);
      };
      await tell(await window.SolWrites.settle(ctx, {
        subject: `voice ${voiceId}`,
        intent: JSON.stringify(naming),
        // The request id makes a second send the first one again: the journal
        // goes on with it, or answers what it answered.
        repeatable: true,
        refused: [
          'missing_request_body', 'invalid_json_request', 'missing_required_field', 'invalid_request_value',
          'speaker_voice_principal', 'speaker_voice_not_found', 'speaker_voice_changed', 'speaker_voice_owner_unavailable'
        ],
        send: () => postJson('/app/speakers/api/voice/identify', naming),
        late: tell,
      }));
    }

    function renderVoicePropagationOffer(slot, ctxInfo, target, { voiceOnly = false } = {}) {
      if (!slot) return;
      slot.parentElement?.querySelectorAll('.tr-speaker-offer').forEach(el => el.remove());
      const personName = target.name || target.entityId;
      const totalCount = Number(ctxInfo.sentenceCount || 0);
      const recordingCount = Number(ctxInfo.recordingCount || 0);
      const moreCount = totalCount > 1 ? totalCount - 1 : 0;

      let title;
      let body;
      let confirmLabel;
      let dismissLabel;
      if (voiceOnly) {
        title = totalCount > 0
          ? window.JournalI18n.render('journal.window.transcripts.speaker.voice.only.title.counted', [
              ['quantity', window.JournalI18n.cardinalQuantity(totalCount)],
              ['count', String(totalCount)],
              ['person_name', personName]
            ])
          : window.JournalI18n.render('journal.window.transcripts.speaker.voice.only.title.uncounted', [['person_name', personName]]);
        body = totalCount === 1
          ? window.JournalI18n.render('journal.window.transcripts.speaker.voice.only.body.one.line', [
              ['person_name', personName]
            ])
          : totalCount > 1
            ? window.JournalI18n.render('journal.window.transcripts.speaker.voice.only.body.counted', [
                ['lines_count', String(totalCount)],
                ['recordings_quantity', window.JournalI18n.cardinalQuantity(Math.max(1, recordingCount))],
                ['recordings_count', String(Math.max(1, recordingCount))],
                ['person_name', personName]
              ])
            : window.JournalI18n.render('journal.window.transcripts.speaker.voice.only.body.uncounted', [['person_name', personName]]);
        confirmLabel = totalCount > 0
          ? window.JournalI18n.render('journal.window.transcripts.speaker.voice.only.action.counted', [
              ['quantity', window.JournalI18n.cardinalQuantity(totalCount)],
              ['count', String(totalCount)]
            ])
          : window.JournalI18n.render('journal.window.transcripts.speaker.voice.only.action.uncounted');
        dismissLabel = window.JournalI18n.render('journal.window.transcripts.speaker.voice.only.cancel');
      } else {
        title = window.JournalI18n.render('journal.window.transcripts.speaker.offer.title', [['person_name', personName]]);
        if (moreCount === 1) {
          body = window.JournalI18n.render('journal.window.transcripts.speaker.offer.body.one.line');
          confirmLabel = window.JournalI18n.render('journal.window.transcripts.speaker.offer.action.one', [['person_name', personName]]);
        } else if (moreCount > 1) {
          body = window.JournalI18n.render('journal.window.transcripts.speaker.offer.body.many.lines', [
            ['lines_count', String(moreCount)],
            ['recordings_quantity', window.JournalI18n.cardinalQuantity(Math.max(1, recordingCount))],
            ['recordings_count', String(Math.max(1, recordingCount))]
          ]);
          confirmLabel = window.JournalI18n.render('journal.window.transcripts.speaker.offer.action.counted', [
            ['count', String(moreCount)],
            ['person_name', personName]
          ]);
        } else {
          body = window.JournalI18n.render('journal.window.transcripts.speaker.offer.body.uncounted');
          confirmLabel = window.JournalI18n.render('journal.window.transcripts.speaker.offer.action.uncounted', [['person_name', personName]]);
        }
        dismissLabel = window.JournalI18n.render('journal.window.transcripts.speaker.offer.dismiss');
      }

      const offer = document.createElement('div');
      offer.className = 'tr-speaker-offer';
      offer.setAttribute('role', 'region');
      offer.setAttribute('data-voice-offer', String(ctxInfo.voiceId));
      offer.innerHTML = `
        <p class="tr-speaker-offer-title">${escapeHtml(title)}</p>
        <p class="tr-speaker-offer-body">${escapeHtml(body)}</p>
        <details class="tr-speaker-offer-fold">
          <summary>${window.JournalI18n.renderHtml('journal.window.transcripts.speaker.offer.fold.summary')}</summary>
          <p>${window.JournalI18n.renderHtml('journal.window.transcripts.speaker.offer.fold.body')}</p>
        </details>
        <div class="tr-speaker-offer-actions">
          <button type="button" class="tr-speaker-offer-confirm" data-action="voice-offer-confirm">${escapeHtml(confirmLabel)}</button>
          <button type="button" class="tr-speaker-offer-dismiss" data-action="voice-offer-dismiss">${escapeHtml(dismissLabel)}</button>
        </div>
      `;
      const confirmBtn = offer.querySelector('[data-action="voice-offer-confirm"]');
      const dismissBtn = offer.querySelector('[data-action="voice-offer-dismiss"]');
      confirmBtn?.addEventListener('click', () => {
        performVoiceNaming({ ...ctxInfo, slot }, target, confirmBtn);
      });
      dismissBtn?.addEventListener('click', () => {
        offer.remove();
      });
      slot.insertAdjacentElement('afterend', offer);
      dismissBtn?.focus?.();
    }

    const LINE_LABEL_REFUSALS = {
      owner_line_source_unsupported: 'TR_SPEAKER_LINE_SOURCE',
      owner_line_not_found: 'TR_SPEAKER_LINE_CHANGED',
      owner_line_person_unavailable: 'TR_SPEAKER_LINE_PERSON',
      owner_line_owner_not_admitted: 'TR_SPEAKER_LINE_OWNER',
      owner_line_answers_unreadable: 'TR_SPEAKER_LINE_UNREADABLE'
    };

    async function performSpeakerSelection(trigger, target) {
      const voiceOnly = speakerPickerVoiceNaming(trigger);
      const voiceCtx = trigger.dataset.voiceId ? {
        voiceId: Number(trigger.dataset.voiceId),
        sentenceCount: Number(trigger.dataset.voiceSentenceCount || 0),
        recordingCount: Number(trigger.dataset.voiceRecordingCount || 0),
        day: trigger.dataset.day || day,
        stream: trigger.dataset.stream || selectedSegment?.stream || '',
        segmentKey: trigger.dataset.segmentKey || selectedSegment?.key || '',
        source: trigger.dataset.speakerSource || '',
        sentenceId: trigger.dataset.sentenceId,
      } : null;
      const slot = trigger.closest('[data-speaker-slot]');
      closeSpeakerPicker();
      clearSpeakerRowMessages(trigger);
      if (voiceOnly && voiceCtx && target.kind === 'person' && target.entityId) {
        renderVoicePropagationOffer(slot, voiceCtx, target, { voiceOnly: true });
        return;
      }
      return performLineLabel(trigger, target, voiceCtx);
    }

    // The owner's answer for who said this one line, or, for "back to your
    // journal's guess", taking that answer away. No voice is taught; a line
    // the owner had taught to someone else stops teaching them.
    async function performLineLabel(trigger, target, voiceCtx = null) {
      const slot = trigger.closest('[data-speaker-slot]');
      const remove = target.kind === 'guess';
      const segmentDay = trigger.dataset.day || day;
      const stream = trigger.dataset.stream || selectedSegment?.stream || '';
      const segmentKey = trigger.dataset.segmentKey || selectedSegment?.key || '';
      const route = `/app/transcripts/api/line-label/${encodeURIComponent(segmentDay)}/${encodeURIComponent(stream)}/${encodeURIComponent(segmentKey)}${remove ? '/remove' : ''}`;
      const body = {
        source: trigger.dataset.speakerSource || '',
        sentence_id: Number(trigger.dataset.sentenceId)
      };
      if (trigger.dataset.streamLayout) body.stream_layout = trigger.dataset.streamLayout;
      if (!remove) {
        if (trigger.dataset.reviewCandidate) {
          body.expected_candidate = trigger.dataset.reviewCandidate;
          body.expected_revision = trigger.dataset.reviewRevision;
        }
        body.speaker = target.kind === 'person' ? { kind: 'person', id: target.entityId } : { kind: target.kind };
      }
      trigger.disabled = true;
      trigger.setAttribute('aria-busy', 'true');
      const url = segmentUrl({ stream, key: segmentKey }, segmentDay);
      const madeIn = selectedSegment;
      const tell = async ({ state, error }) => {
        if (!drawnAt(madeIn, segmentDay, state, trigger, trCopy('TR_SPEAKER_LINE_REFUSED'))) return;
        trigger.disabled = false;
        trigger.removeAttribute('aria-busy');
        if (state !== 'saved') {
          const unsettled = window.SolWrites.unsettledText(state);
          const copyKey = LINE_LABEL_REFUSALS[error?.reasonCode] || 'TR_SPEAKER_LINE_REFUSED';
          renderSpeakerStatus(slot, unsettled || trCopy(copyKey) || window.SurfaceState.serverMessageFrom(error), { error: true, copyKey: unsettled ? '' : copyKey });
          return;
        }
        await loadSegmentContent(selectedSegment, activeTab);
        if (!remove && voiceCtx && target.kind === 'person' && target.entityId && (voiceCtx.sentenceCount === 0 || voiceCtx.sentenceCount > 1)) {
          const reloadedSlot = speakerSlotFor(voiceCtx.sentenceId, voiceCtx.source);
          renderVoicePropagationOffer(reloadedSlot || slot, voiceCtx, target, { voiceOnly: false });
        }
      };
      await tell(await window.SolWrites.settle(ctx, {
        subject: `line ${url} ${body.source} ${body.sentence_id}`,
        intent: JSON.stringify([remove, body]),
        kind: 'name-line',
        // Every one of these but the last is given before the answer is saved.
        refused: (failure) => String(failure.reasonCode).startsWith('owner_line_')
          && failure.reasonCode !== 'owner_line_unsaved',
        send: () => postJson(route, body, { 'x-solstone-actor': 'owner' }),
        check: () => readSegment(url),
        shown: (read) => {
          const line = (read?.chunks || []).find((chunk) => (
            Number(chunk.sentence_id) === body.sentence_id && (chunk.speaker_source || '') === body.source
          ));
          if (!line) return false;
          const answer = line.owner_line_label;
          if (remove || !answer) return remove && !answer;
          if (body.speaker.kind === 'owner') return line.speaker_label?.is_owner === true;
          return answer.speaker === (body.speaker.id || null);
        },
        late: tell,
      }));
    }

    function attachSpeakerPickerHandlers(root) {
      root.querySelectorAll('[data-action="speaker-picker"]').forEach(button => {
        button.addEventListener('click', e => {
          e.preventDefault();
          e.stopPropagation();
          openSpeakerPicker(button);
        });
      });
    }

    // What Granola wrote about the meeting: context for the owner, kept apart
    // from the transcript so nothing in it reads as said aloud.
    function renderGranolaContext(note) {
      const parts = [];
      if (note.summary) {
        parts.push(`<details class="tr-granola-part"><summary>${escapeHtml(GRANOLA_COPY.summary)}</summary>`
          + `<div class="tr-granola-text">${window.AppServices.renderMarkdown(note.summary) || ''}</div></details>`);
      }
      if (note.private_notes) {
        parts.push(`<details class="tr-granola-part" open><summary>${escapeHtml(GRANOLA_COPY.privateNotes)}</summary>`
          + `<div class="tr-granola-text">${window.AppServices.renderMarkdown(note.private_notes) || ''}</div></details>`);
      }
      const facts = [];
      if (note.calendar_title) {
        facts.push(`<dt>${escapeHtml(GRANOLA_COPY.calendar)}</dt><dd>${escapeHtml(note.calendar_title)}</dd>`);
      }
      if (Array.isArray(note.attendees) && note.attendees.length > 0) {
        facts.push(`<dt>${escapeHtml(GRANOLA_COPY.attendees)}</dt><dd>${escapeHtml(window.JournalI18n.list(note.attendees))}</dd>`);
      }
      if (facts.length > 0) parts.push(`<dl class="tr-granola-facts">${facts.join('')}</dl>`);
      const link = note.web_url
        ? `<a class="tr-granola-open" href="${escapeHtml(note.web_url)}" target="_blank" rel="noopener noreferrer">${escapeHtml(GRANOLA_COPY.open)}</a>`
        : '';
      return `<section class="tr-granola" aria-label="${escapeHtml(GRANOLA_COPY.heading)}">`
        + `<div class="tr-granola-head"><span class="tr-granola-label">${escapeHtml(GRANOLA_COPY.heading)}</span>${link}</div>`
        + parts.join('')
        + '</section>';
    }

    // ----- Written messages -----
    // A message shows who sent it, to whom and when, and nothing a spoken
    // transcript carries. Fields the source didn't establish stay off.
    let utf8 = null;

    // Block offsets are half-open UTF-8 byte ranges in the message text.
    function utf8Slice(bytes, start, end) {
      return utf8.decoder.decode(bytes.subarray(Math.max(0, start), Math.min(bytes.length, end)));
    }

    function messageBlocks(message, text) {
      utf8 ??= { encoder: new TextEncoder(), decoder: new TextDecoder() };
      const bytes = utf8.encoder.encode(text);
      const blocks = Array.isArray(message.blocks) && message.blocks.length
        ? message.blocks
        : [{ kind: 'paragraph', start: 0, end: bytes.length }];
      return blocks.map(block => ({ kind: block.kind, start: block.start, end: block.end, text: utf8Slice(bytes, block.start, block.end) }));
    }

    function messageBlockHtml(block) {
      if (block.kind === 'code') {
        // A fenced block's fences are its delimiters, not its contents.
        const lines = block.text.split('\n');
        if (/^(```|~~~)/.test(lines[0] || '')) {
          lines.shift();
          if (/^(```|~~~)\s*$/.test(lines[lines.length - 1] || '')) lines.pop();
        }
        return `<pre class="tr-msg-code"><code>${escapeHtml(lines.join('\n'))}</code></pre>`;
      }
      if (block.kind === 'possible_quote') {
        const paragraphs = block.text
          .trim()
          .split(/\n{2,}/)
          .filter(Boolean)
          .map(p => `<p>${escapeHtml(p).replace(/\n/g, '<br>')}</p>`)
          .join('');
        return `<details class="tr-msg-possible-quote"><summary>${window.JournalI18n.renderHtml('journal.window.transcripts.message.possible.quote')}</summary><div class="tr-msg-possible-quote-body">${paragraphs}</div></details>`;
      }
      const html = escapeHtml(block.text.trim()).replace(/\n/g, '<br>');
      return block.kind === 'quote' ? `<blockquote class="tr-msg-quote">${html}</blockquote>` : `<p>${html}</p>`;
    }

    function formatMessageNames(list) {
      return typeof Intl.ListFormat === 'function'
        ? new Intl.ListFormat(window.JournalI18n.formatLocale, { type: 'conjunction' }).format(list)
        : list.join(', ');
    }

    // A message's own send time. On another day than the one shown, its date too.
    function messageSentLabel(sentAt) {
      const when = new Date(sentAt);
      if (Number.isNaN(when.getTime())) return '';
      const parts = window.JournalClock ? window.JournalClock.parts(when) : null;
      const sentDay = parts ? `${parts.year}${parts.month}${parts.day}` : '';
      return sentDay && sentDay !== day ? window.JournalFormat.timestamp(when) : clockOf(when);
    }

    // Recipients, when the source named them. A message to one person inside
    // a conversation addressed to everyone went to that person alone.
    function messageToLine(message, groupAudience) {
      const to = Array.isArray(message.to) ? message.to.filter(name => typeof name === 'string' && name.trim()) : [];
      const cc = Array.isArray(message.cc) ? message.cc.filter(name => typeof name === 'string' && name.trim()) : [];
      if (!to.length && !cc.length) return '';
      if (!to.length) {
        return window.JournalI18n.render('journal.window.transcripts.message.cc.only', [['cc', formatMessageNames(cc)]]);
      }
      if (to.length === 1 && to[0].trim().toLowerCase() === 'everyone') {
        const base = window.JournalI18n.render('journal.window.transcripts.message.to.everyone');
        return cc.length ? `${base} · ${window.JournalI18n.render('journal.window.transcripts.message.cc.only', [['cc', formatMessageNames(cc)]])}` : base;
      }
      if (to.length === 1 && groupAudience && !cc.length) {
        return window.JournalI18n.render('journal.window.transcripts.message.to.only', [['recipient', to[0]]]);
      }
      const names = formatMessageNames(to);
      if (cc.length) {
        return window.JournalI18n.render('journal.window.transcripts.message.to.cc', [
          ['recipients', names],
          ['cc', formatMessageNames(cc)],
        ]);
      }
      return window.JournalI18n.render('journal.window.transcripts.message.to', [['recipients', names]]);
    }

    function messageTruncatedHtml(truncated, cutChars) {
      if (truncated !== true) return '';
      if (Number.isInteger(cutChars) && cutChars > 0) {
        return `<p class="tr-msg-cut">${window.JournalI18n.renderHtml('journal.window.transcripts.message.truncated.chars', [
          ['chars_quantity', window.JournalI18n.cardinalQuantity(cutChars)],
          ['chars', cutChars.toLocaleString(window.JournalI18n.formatLocale)],
        ])}</p>`;
      }
      return `<p class="tr-msg-cut">${window.JournalI18n.renderHtml('journal.window.transcripts.message.truncated')}</p>`;
    }

    function messageAttachmentsHtml(attachments, stream = 'import.email') {
      const list = Array.isArray(attachments)
        ? attachments.filter(item => item && typeof item.name === 'string' && item.name.trim())
        : [];
      if (!list.length) return '';
      let html = '<ul class="tr-msg-attachments">';
      for (const att of list) {
        html += '<li>';
        html += `<span>${window.JournalI18n.renderHtml('journal.window.transcripts.message.attached', [['name', att.name.trim()]])}</span>`;
        const stateLabels = {
          ambiguous: 'journal.window.sources.email.file.state.ambiguous',
          too_large: 'journal.window.sources.email.file.state.too.large',
          over_limit: 'journal.window.sources.email.file.state.over.limit',
          unsupported: 'journal.window.sources.email.file.state.unsupported',
          unavailable: 'journal.window.sources.email.file.state.unavailable',
          reader_unavailable: 'journal.window.sources.email.file.state.reader.unavailable',
          pending: 'journal.window.sources.email.file.state.pending',
          failed: 'journal.window.sources.email.file.state.failed',
          removed: 'journal.window.sources.email.file.state.removed',
          decorative: 'journal.window.sources.email.file.state.decorative',
          encrypted: 'journal.window.sources.email.file.state.encrypted',
          names_only: 'journal.window.sources.email.file.state.names.only',
        };
        if (att.state === 'pending') {
          let pendingKey = 'journal.window.sources.email.file.state.pending';
          if (att.wait === 'reader' && att.pdf_worker_missing === true) {
            pendingKey = 'journal.window.sources.email.file.state.pending.pdf';
          } else if (att.wait === 'reader') {
            pendingKey = 'journal.window.sources.email.file.state.pending.reader';
          } else if (att.wait === 'blocked' && att.thinking_off === true) {
            pendingKey = 'journal.window.sources.email.file.state.pending.thinking';
          }
          html += ` <small>${window.JournalI18n.renderHtml(pendingKey)}</small>`;
        } else if (Object.hasOwn(stateLabels, att.state)) {
          html += ` <small>${window.JournalI18n.renderHtml(stateLabels[att.state])}</small>`;
        }
        if (att.partial === true) {
          html += ` <small>${window.JournalI18n.renderHtml('journal.window.sources.email.file.state.partial')}</small>`;
        }
        const kindLabels = {
          documents: 'journal.window.shared.import.item.kind.document',
          notes: 'journal.window.shared.import.item.kind.note',
          photos: 'journal.window.shared.import.item.kind.photo',
          screenshots: 'journal.window.shared.import.item.kind.screenshot',
        };
        if (Object.hasOwn(kindLabels, att.kind)) {
          html += ` <small>${window.JournalI18n.renderHtml(kindLabels[att.kind])}</small>`;
        }
        if (stream === 'import.email' && typeof att.sender === 'string' && att.sender.trim()) {
          html += ` <small>${window.JournalI18n.renderHtml('journal.window.transcripts.attachment.sender', [['sender', att.sender.trim()]])}</small>`;
        }
        if (Number.isSafeInteger(att.thoughts) && att.thoughts >= 0) {
          html += ` <small>${window.JournalI18n.renderHtml('journal.window.thinking.column.heading.thoughts')} ${att.thoughts.toLocaleString(window.JournalI18n.formatLocale)}</small>`;
        }
        const validId = value => typeof value === 'string' && /^[0-9a-f]{64}$/.test(value);
        if (validId(att.item_ref)) {
          const itemDay = att.item_day || day;
          const itemSegment = att.item_segment || selectedSegment?.key;
          const itemUrl = `/app/transcripts/api/segment/${encodeURIComponent(itemDay)}/${encodeURIComponent(stream)}/${encodeURIComponent(itemSegment)}/items/${att.item_ref}`;
          html += ` <button type="button" class="tr-msg-doc-link" data-item-ref="${att.item_ref}" data-filename="${escapeHtml(att.name)}" data-item-url="${escapeHtml(itemUrl)}" aria-expanded="false">${window.JournalI18n.renderHtml('journal.window.transcripts.show.label')}</button>`;
        } else if (stream === 'import.email' && validId(att.attachment_id) && ['ambiguous', 'too_large', 'failed'].includes(att.state)) {
          const label = att.state === 'failed' ? 'journal.window.chrome.retry' : 'journal.window.sources.email.file.action.bring.in';
          html += ` <button type="button" class="tr-msg-import" data-attachment-id="${att.attachment_id}">${window.JournalI18n.renderHtml(label)}</button>`;
        }
        const source = att.mailbox_reference;
        if (typeof source?.account === 'string' && source.account.includes('@')
            && typeof source.gm_thrid === 'string' && /^[1-9][0-9]{0,19}$/.test(source.gm_thrid)) {
          const id = BigInt(source.gm_thrid);
          if (id <= 0xffffffffffffffffn) {
            const url = `https://mail.google.com/mail/?authuser=${encodeURIComponent(source.account)}#all/${id.toString(16)}`;
            html += ` <a href="${escapeHtml(url)}" target="_blank" rel="noopener noreferrer">${window.JournalI18n.renderHtml('journal.window.sources.email.provider.gmail')}</a>`;
          }
        }
        html += '</li>';
      }
      html += '</ul>';
      return html;
    }

    function messageForwardedHtml(forwarded) {
      const list = Array.isArray(forwarded)
        ? forwarded
        : (forwarded && typeof forwarded === 'object' ? [forwarded] : []);
      let html = '';
      for (const item of list) {
        if (!item || typeof item !== 'object') continue;
        const text = String(item.text || '');
        const hasBlocks = Array.isArray(item.blocks) && item.blocks.length > 0;
        if (!text.trim() && !hasBlocks) continue;
        const author = typeof item.from === 'string' ? item.from.trim() : '';
        const heading = author
          ? window.JournalI18n.renderHtml('journal.window.transcripts.message.forwarded.from', [['author', author]])
          : window.JournalI18n.renderHtml('journal.window.transcripts.message.forwarded.heading');
        const subject = typeof item.subject === 'string' ? item.subject.trim() : '';
        const blocks = messageBlocks(item, text);
        html += '<div class="tr-msg-forwarded">';
        html += `<div class="tr-msg-forwarded-head">${heading}</div>`;
        if (subject) html += `<div class="tr-msg-forwarded-subject">${escapeHtml(subject)}</div>`;
        html += `<div class="tr-msg-forwarded-body">${blocks.map(messageBlockHtml).join('')}</div>`;
        html += messageTruncatedHtml(item.truncated, item.cut_chars);
        html += '</div>';
      }
      return html;
    }

    function messageReplyToHtml(reply) {
      if (!reply || typeof reply !== 'object') return '';
      const author = typeof reply.author === 'string' && reply.author.trim()
        ? reply.author.trim()
        : window.JournalI18n.render('journal.window.transcripts.message.unknown');
      const text = String(reply.text || '');
      const hasAttachments = Array.isArray(reply.attachments) && reply.attachments.length > 0;
      if (!text.trim() && !hasAttachments) return '';
      const sent = reply.sent_at ? messageSentLabel(reply.sent_at) : '';
      const summary = sent
        ? window.JournalI18n.renderHtml('journal.window.transcripts.message.reply.to', [['author', author], ['date', sent]])
        : window.JournalI18n.renderHtml('journal.window.transcripts.message.reply.to.undated', [['author', author]]);
      const blocks = text.trim() ? messageBlocks(reply, text) : [];
      let html = `<details class="tr-msg-reply"><summary>${summary}</summary><div class="tr-msg-reply-body">`;
      html += blocks.map(messageBlockHtml).join('');
      html += messageTruncatedHtml(reply.truncated, reply.cut_chars);
      html += messageAttachmentsHtml(reply.attachments);
      html += '</div></details>';
      return html;
    }

    function messageAddressedToEveryone(message) {
      return Array.isArray(message?.to) && message.to.length === 1 && String(message.to[0]).trim().toLowerCase() === 'everyone';
    }

    // Where a search opened this item: the matched turn, and the byte offset
    // of the match inside it when the journal could find one.
    function linkedPassage() {
      const params = new URLSearchParams(window.location.search);
      const turn = params.get('turn');
      if (!turn) return null;
      const at = params.get('at');
      const offset = at !== null && /^\d+$/.test(at) ? Number(at) : null;
      return { turn, offset };
    }

    function wordCount(text) {
      return (text.match(/\S+/g) || []).length;
    }

    function renderMessageEntry(item, idx, groupAudience, passage) {
      const message = item.message;
      const text = String(item.text || '');
      const who = message.is_owner === true
        ? window.JournalI18n.render('journal.window.transcripts.message.you')
        : message.role === 'assistant' && (!message.author || message.author === 'Assistant')
          ? window.JournalI18n.render('journal.window.transcripts.message.assistant')
          : message.role === 'unknown' && (!message.author || message.author === 'Unknown')
            ? window.JournalI18n.render('journal.window.transcripts.message.unknown')
            : (message.author || '');
      const sent = message.sent_at ? messageSentLabel(message.sent_at) : '';
      const to = messageToLine(message, groupAudience);
      const subject = typeof message.subject === 'string' ? message.subject.trim() : '';
      const blocks = messageBlocks(message, text);
      let fold = -1;
      if (passage && passage.turn === message.turn_id && passage.offset !== null && passage.offset > 0) {
        fold = blocks.findIndex(block => passage.offset >= block.start && passage.offset < block.end);
        if (fold <= 0) fold = -1;
      }
      let html = `<div class="tr-msg" data-idx="${idx}" data-type="message" data-turn-id="${escapeHtml(message.turn_id || '')}" role="listitem" tabindex="0">`;
      if (who || sent) {
        html += '<div class="tr-msg-who">';
        if (who) html += `<b>${escapeHtml(who)}</b>`;
        if (sent) html += `<time datetime="${escapeHtml(message.sent_at)}">${escapeHtml(sent)}</time>`;
        html += '</div>';
      }
      if (to) html += `<div class="tr-msg-to">${escapeHtml(to)}</div>`;
      if (subject) html += `<div class="tr-msg-subject">${escapeHtml(subject)}</div>`;
      html += '<div class="tr-msg-body">';
      if (fold > 0) {
        const before = blocks.slice(0, fold);
        const words = wordCount(before.map(block => block.text).join(' '));
        html += '<div class="tr-msg-fold">';
        html += `<span>${window.JournalI18n.renderHtml('journal.window.transcripts.message.words.before', [['words_quantity', window.JournalI18n.cardinalQuantity(words)], ['words', words.toLocaleString(window.JournalI18n.formatLocale)]])}</span> `;
        html += `<button type="button" class="tr-msg-unfold">${window.JournalI18n.renderHtml('journal.window.transcripts.message.show.from.start')}</button>`;
        html += '</div>';
        html += `<div class="tr-msg-earlier" hidden>${before.map(messageBlockHtml).join('')}</div>`;
        html += `<div class="tr-msg-passage">${blocks.slice(fold).map(messageBlockHtml).join('')}</div>`;
      } else {
        html += blocks.map(messageBlockHtml).join('');
      }
      html += '</div>';
      html += messageTruncatedHtml(message.truncated, message.cut_chars);
      html += messageForwardedHtml(message.forwarded);
      const chat = /^import\.facebook_messenger\./.test(selectedSegment?.stream || '');
      html += messageAttachmentsHtml(message.attachments, chat ? selectedSegment.stream : undefined);
      html += messageReplyToHtml(message.reply_to);
      html += '</div>';
      return html;
    }

    // An older conversation the journal can't place says so, and why.
    function renderUnresolvedNotice(seg) {
      const item = conversationItem(seg);
      if (conversationKind(seg) !== 'conversation') return '';
      // Absence only when the journal confirmed it; no usable record of the
      // original is its own case; otherwise the kept file was inconclusive.
      const reason = {
        original_missing: 'journal.window.transcripts.conversation.reason.original.missing',
        origin_unknown: 'journal.window.transcripts.conversation.reason.origin.unknown',
      }[item.reason_code] || 'journal.window.transcripts.conversation.reason.insufficient.evidence';
      return '<div class="tr-unresolved">'
        + `<p>${window.JournalI18n.renderHtml('journal.window.transcripts.conversation.unresolved')}</p>`
        + `<details class="tr-unresolved-why"><summary>${window.JournalI18n.renderHtml('journal.window.transcripts.conversation.why')}</summary>`
        + `<p>${window.JournalI18n.renderHtml(reason)}</p></details></div>`;
    }

    // Other saved conversations whose time on the day overlaps this one: a
    // fact about time, not a claim they are one meeting. An item with no send
    // time has no time to overlap.
    function overlappingConversations(seg) {
      if (!conversationItem(seg) || isDateOnlyImport(seg)) return [];
      const spanOf = other => [parseTime(other.start), parseTime(other.end)];
      const [start, end] = spanOf(seg);
      return allSegments.filter(other => other !== seg
        && !(other.key === seg.key && other.stream === seg.stream)
        && conversationItem(other)
        && !isDateOnlyImport(other)
        && (() => { const [s0, e0] = spanOf(other); return s0 < end && e0 > start; })());
    }

    function renderAlsoAtThisTime(seg) {
      const others = overlappingConversations(seg);
      if (!others.length) return '';
      const links = others.map(other => {
        const label = window.JournalI18n.render('journal.window.transcripts.also.item', [
          ['label', importItemLabel(other) || humanizeStreamName(other.stream)], ['span', importItemWhen(other)],
        ]);
        return `<a href="${escapeHtml(segmentLocation(other, 'transcript'))}" data-also-key="${escapeHtml(other.key)}" data-also-stream="${escapeHtml(other.stream)}">${escapeHtml(label)}</a>`;
      });
      return `<p class="tr-also">${window.JournalI18n.renderHtml('journal.window.transcripts.also.at.this.time')} ${links.join(' · ')}</p>`;
    }

    function closeMessageAttachment(button, pane) {
      pane.remove();
      button.setAttribute('aria-expanded', 'false');
      button.textContent = window.JournalI18n.render('journal.window.transcripts.show.label');
      const url = new URL(window.location.href);
      if (url.searchParams.get('item') === button.dataset.itemRef) {
        url.searchParams.delete('item');
        ctx.history.replace(url.pathname + url.search + url.hash);
      }
      button.focus();
    }

    async function openMessageAttachment(button) {
      const pane = document.createElement('div');
      pane.className = 'tr-msg-item';
      button.closest('li').appendChild(pane);
      button.setAttribute('aria-expanded', 'true');
      button.textContent = window.JournalI18n.render('journal.window.sources.selective.action.hide');
      try {
        const url = button.dataset.itemUrl;
        const item = await dayRead(url + '/text', { signal: currentSegmentAbort?.signal });
        if (!pane.parentElement) return;
        if (item.preview) {
          const picture = document.createElement('img');
          picture.src = url + '/preview';
          picture.alt = '';
          pane.appendChild(picture);
        }
        const body = document.createElement('pre');
        body.textContent = item.text;
        pane.appendChild(body);
        if (item.original) {
          const original = document.createElement('a');
          original.href = url + '/original';
          original.download = button.dataset.filename;
          original.textContent = window.JournalI18n.render('journal.window.sources.email.file.action.download');
          pane.appendChild(original);
        }
      } catch (error) {
        if (error?.name === 'AbortError') return;
        pane.textContent = window.JournalI18n.render('journal.window.transcripts.response.error.that.file.couldn.t.be.read');
      }
      const back = document.createElement('button');
      back.type = 'button';
      back.textContent = window.JournalI18n.render('journal.window.transcripts.button.label.close');
      back.addEventListener('click', () => closeMessageAttachment(button, pane));
      pane.appendChild(back);
    }

    function wireMessagePane(targetEl) {
      targetEl.querySelectorAll('.tr-msg-unfold').forEach(button => {
        button.addEventListener('click', () => {
          const body = button.closest('.tr-msg-body');
          body.querySelector('.tr-msg-earlier').hidden = false;
          button.closest('.tr-msg-fold').remove();
        });
      });
      targetEl.querySelectorAll('.tr-msg-doc-link').forEach(button => {
        button.addEventListener('click', () => {
          const pane = button.closest('li').querySelector('.tr-msg-item');
          if (pane) closeMessageAttachment(button, pane);
          else openMessageAttachment(button);
        });
      });
      targetEl.querySelectorAll('.tr-msg-import').forEach(button => {
        button.addEventListener('click', async () => {
          const segment = selectedSegment;
          const currentDay = day;
          button.disabled = true;
          const item = button.closest('li') || button.parentElement;
          item.querySelector('.tr-msg-import-error')?.remove();
          const asked = { day: currentDay, segment: segment.key, item_id: button.dataset.attachmentId };
          // While it waits its turn nothing on the journal shows it, and every
          // error it answers with can follow the asking. Only its answer tells.
          const tell = ({ state }) => {
            if (!drawnAt(segment, currentDay, state, button)) return;
            if (state === 'saved') {
              loadSegmentContent(segment, activeTab);
              return;
            }
            button.disabled = false;
            button.textContent = window.JournalI18n.render('journal.window.chrome.retry');
            const text = window.SolWrites.unsettledText(state);
            if (!text) return;
            const line = document.createElement('p');
            line.className = 'tr-msg-import-error tr-analyze-error';
            line.setAttribute('role', 'alert');
            line.textContent = text;
            item.appendChild(line);
          };
          tell(await window.SolWrites.settle(ctx, {
            subject: `attachment ${currentDay} ${segment.key} ${asked.item_id}`,
            intent: 'import',
            kind: 'import',
            send: () => postJson('/app/sources/api/email/attachment', asked),
            late: tell,
          }));
        });
      });
      targetEl.querySelectorAll('.tr-also a').forEach(link => {
        link.addEventListener('click', event => {
          const other = allSegments.find(seg => seg.key === link.dataset.alsoKey && seg.stream === link.dataset.alsoStream);
          if (!other) return;
          event.preventDefault();
          selectSegment(other);
        });
      });
    }

    // Opens the file and marks the message the address names, and answers what to
    // bring into view. The list is already cut to its first entries, and the pane can
    // still be hidden.
    function openLinked(targetEl) {
      const reveal = entry => {
        // A list left closed is found closed.
        if (left && !left.all) linkedMessage = null;
        if (linkedMessage) revealBoundedEntry(targetEl, entry);
      };
      let target = null;
      const linkedId = new URLSearchParams(window.location.search).get('item');
      if (linkedId && /^[0-9a-f]{64}$/.test(linkedId)) {
        const button = [...targetEl.querySelectorAll('.tr-msg-doc-link')].find(el => el.dataset.itemRef === linkedId);
        if (button) {
          const quote = button.closest('details');
          if (quote) quote.open = true;
          reveal(button.closest('.tr-msg, .tr-entry'));
          openMessageAttachment(button);
          target = button;
        }
      }
      const passage = linkedPassage();
      const entry = passage && [...targetEl.querySelectorAll('.tr-msg[data-turn-id]')].find(el => el.dataset.turnId === passage.turn);
      if (entry) {
        reveal(entry);
        entry.classList.add('tr-entry-active');
        target = entry.querySelector('.tr-msg-passage') || entry;
      }
      return target;
    }

    function formatLegacyAudioPlayerHtml(data) {
      const audioMime = audioMimeForUrl(data.audio_file);
      const audioDuration = formatAudioDuration(data.duration);
      const audioLabel = audioDuration
        ? window.JournalI18n.render('journal.window.transcripts.media.audio.duration', [['duration', audioDuration]])
        : window.JournalI18n.render('journal.window.transcripts.media.audio.label');
      return '<div class="tr-audio-players" role="presentation">'
        + '<div class="tr-audio-player">'
        + `<div class="tr-audio-player-label">${escapeHtml(audioLabel)}</div>`
        + `<audio data-role="segment-audio" data-audio-url="${escapeHtml(data.audio_file)}" controls preload="metadata"><source src="${escapeHtml(data.audio_file)}" type="${audioMime}">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.your.browser.does.not.support.audio')}</audio>`
        + '</div></div>';
    }

    function wireAudioLoadedMetadata(audioEl, targetEl) {
      if (!audioEl || audioEl.dataset.speechMetaWired === 'true') return;
      audioEl.dataset.speechMetaWired = 'true';
      audioEl.addEventListener('loadedmetadata', () => {
        if (Number.isFinite(audioEl.duration) && audioEl.duration > 0) {
          return;
        }
        const handleDurationChange = () => {
          if (!Number.isFinite(audioEl.duration) || audioEl.duration === 0) {
            return;
          }
          audioEl.currentTime = audioEl._keptSecond ?? targetEl?._speechCueSeconds ?? 0;
          audioEl.removeEventListener('durationchange', handleDurationChange);
        };
        audioEl.addEventListener('durationchange', handleDurationChange);
        audioEl.currentTime = 1e7;
      }, { once: true });
    }

    function wireSegmentAudioPlayer(audioEl, targetEl) {
      if (!audioEl || audioEl.dataset.speechWired === 'true') return;
      audioEl.dataset.speechWired = 'true';
      wireAudioLoadedMetadata(audioEl, targetEl);

      audioEl.addEventListener('timeupdate', () => {
        const currentSrc = audioEl.getAttribute('src')
          || audioEl.dataset.audioUrl
          || audioEl.src
          || audioEl.querySelector('source')?.getAttribute('src')
          || '';
        const entries = targetEl.querySelectorAll('.tr-entry-audio[data-timestamp]');
        if (!entries.length) return;
        const isPending = audioEl.dataset.sourceState && audioEl.dataset.sourceState !== 'analyzed';
        const hasUrlBoundEntries = [...entries].some(el => Boolean(el.dataset.audioUrl));
        if (isPending && !hasUrlBoundEntries) return;
        const baseTimestamp = Number(targetEl._speechBaseTimestamp || 0);
        let best = null;
        for (const el of entries) {
          const elUrl = el.dataset.audioUrl;
          const elOrigin = el.dataset.audioOrigin;
          if (elUrl && elOrigin !== undefined) {
            if (currentSrc && !currentSrc.endsWith(elUrl) && currentSrc !== elUrl) {
              continue;
            }
            const ts = parseInt(el.dataset.timestamp, 10);
            const origin = parseInt(elOrigin, 10);
            const currentMs = origin + (audioEl.currentTime * 1000);
            if (ts <= currentMs) best = el;
            else if (best) break;
          } else {
            if (isPending) continue;
            const currentMs = baseTimestamp + (audioEl.currentTime * 1000);
            const ts = parseInt(el.dataset.timestamp, 10);
            if (ts <= currentMs) best = el;
            else break;
          }
        }
        if (isPending && !best) return;
        if (best === targetEl._activeAudioEntry) return;
        if (targetEl._activeAudioEntry) targetEl._activeAudioEntry.classList.remove('tr-entry-active');
        targetEl._activeAudioEntry = best;
        targetEl._activeAudioPlayer = best ? audioEl : null;
        if (best) {
          revealBoundedEntry(targetEl, best);
          best.classList.add('tr-entry-active');
          // A player set back where it was leaves the page where it is.
          if (!audioEl.paused || !(Math.abs(audioEl.currentTime - audioEl._keptSecond) <= 0.5)) {
            best.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
          }
        }
      });

      audioEl.addEventListener('ended', () => {
        if (targetEl._activeAudioEntry && (!targetEl._activeAudioPlayer || targetEl._activeAudioPlayer === audioEl)) {
          targetEl._activeAudioEntry.classList.remove('tr-entry-active');
          targetEl._activeAudioEntry = null;
          targetEl._activeAudioPlayer = null;
        }
      });
    }

    function buildSpeechAudioPlayerElement(source, data) {
      const wrap = document.createElement('div');
      wrap.className = 'tr-audio-players';
      wrap.setAttribute('role', 'presentation');
      const inner = document.createElement('div');
      inner.className = 'tr-audio-player';
      const label = document.createElement('div');
      label.className = 'tr-audio-player-label';
      const audioDuration = formatAudioDuration(data.duration);
      label.textContent = audioDuration
        ? window.JournalI18n.render('journal.window.transcripts.media.audio.duration', [['duration', audioDuration]])
        : window.JournalI18n.render('journal.window.transcripts.media.audio.label');
      const audio = document.createElement('audio');
      audio.setAttribute('data-role', 'segment-audio');
      if (source.source_id) audio.setAttribute('data-source-id', source.source_id);
      audio.setAttribute('data-audio-url', source.audio_file);
      audio.setAttribute('data-source-state', source.state || (isSpeechSourceWaiting(source) ? 'pending' : 'analyzed'));
      audio.setAttribute('controls', '');
      audio.setAttribute('preload', 'metadata');
      const srcEl = document.createElement('source');
      srcEl.setAttribute('src', source.audio_file);
      const mime = audioMimeForUrl(source.audio_file);
      if (mime) srcEl.setAttribute('type', mime);
      audio.appendChild(srcEl);
      audio.appendChild(document.createTextNode(
        window.JournalI18n.render('journal.window.transcripts.visible.text.your.browser.does.not.support.audio')
      ));
      inner.appendChild(label);
      inner.appendChild(audio);
      wrap.appendChild(inner);
      return { wrap, audio };
    }

    function getRetargetUiState(seg, sourceId) {
      const key = speechCompositeKey(seg, sourceId);
      if (!key) return { open: false, draftTag: null, receipt: null };
      if (!retargetUiState.has(key)) {
        retargetUiState.set(key, { open: false, draftTag: null, receipt: null });
      }
      return retargetUiState.get(key);
    }

    function speechRetargetOptionList(source, data) {
      const raw = Array.isArray(data.audio_speech?.retarget_options) ? data.audio_speech.retarget_options : [];
      const list = raw.map(opt => ({ ...opt }));
      const boundTag = source.bound_language?.tag;
      if (boundTag && !list.some(opt => opt.tag === boundTag)) {
        list.push({
          tag: boundTag,
          autonym: source.bound_language?.autonym || boundTag,
          tier: 'unavailable',
          offer_state: 'not_offered',
          model_bytes: 0,
          incremental_bytes: 0,
          total_bytes_complete: true,
        });
      }
      return list;
    }

    function retargetOptionLabel(opt) {
      const autonym = opt.autonym || opt.tag || '';
      if (opt.tier === 'local_pilot' || opt.offer_state === 'pilot_enrolled') {
        return window.JournalI18n.render('journal.window.settings.spoken.language.option.pilot.suffix', [['language', autonym]]);
      }
      if (opt.tier === 'unavailable' || opt.offer_state === 'not_offered' || opt.offer_state === 'pilot_dark') {
        return window.JournalI18n.render('journal.window.settings.spoken.language.option.saved.unavailable', [['language', autonym]]);
      }
      return autonym;
    }

    function updateRetargetDrawerDynamicParts(drawerEl, source, data, draftTag) {
      const options = speechRetargetOptionList(source, data);
      const selectedOpt = options.find(opt => opt.tag === draftTag) || options[0] || {
        tag: draftTag || source.bound_language?.tag || '',
        autonym: source.bound_language?.autonym || draftTag || '',
        model_bytes: 0,
        incremental_bytes: 0,
        total_bytes_complete: false,
      };
      const sizeEl = drawerEl.querySelector('[data-role="retarget-size-note"]');
      if (sizeEl) {
        const lane = source.wait?.lane || 'local';
        const localDownloadApplies = lane !== 'confidential' && lane !== 'disabled';
        const hasModel = localDownloadApplies && Number(selectedOpt.model_bytes) > 0;
        const isZeroInc = hasModel
          && selectedOpt.total_bytes_complete === true
          && typeof selectedOpt.incremental_bytes === 'number'
          && selectedOpt.incremental_bytes === 0;
        const hasTotal = localDownloadApplies && selectedOpt.total_bytes_complete === true && Number(selectedOpt.incremental_bytes) > 0;
        if (isZeroInc) {
          sizeEl.hidden = false;
          renderI18nMarkupInto(
            sizeEl,
            'journal.window.transcripts.speech.retarget.size.note.zero.extra',
            [],
            { fixed: { language: makeLangSpan(selectedOpt.tag, selectedOpt.autonym) } }
          );
        } else if (hasTotal) {
          sizeEl.hidden = false;
          renderI18nMarkupInto(
            sizeEl,
            'journal.window.transcripts.speech.retarget.size.note.total',
            [['total_size', formatSpeechBytes(selectedOpt.incremental_bytes)]],
            { fixed: { language: makeLangSpan(selectedOpt.tag, selectedOpt.autonym) } }
          );
        } else if (hasModel) {
          sizeEl.hidden = false;
          renderI18nMarkupInto(
            sizeEl,
            'journal.window.transcripts.speech.retarget.size.note.model.only',
            [['model_size', formatSpeechBytes(selectedOpt.model_bytes)]],
            { fixed: { language: makeLangSpan(selectedOpt.tag, selectedOpt.autonym) } }
          );
        } else {
          sizeEl.hidden = true;
          sizeEl.textContent = '';
        }
      }
      const submitBtn = drawerEl.querySelector('[data-action="submit-retarget"]');
      if (submitBtn) {
        submitBtn.textContent = window.JournalI18n.render(
          'journal.window.transcripts.speech.retarget.submit',
          [['language', selectedOpt.autonym || selectedOpt.tag || '']]
        );
      }
    }

    function renderSpeechWaitCardElement(source, data, targetEl) {
      const wait = source.wait || null;
      const boundTag = source.bound_language?.tag || '';
      const boundAutonym = source.bound_language?.autonym || boundTag;
      const isMissing = source.original_available === false || source.in_trash === true || wait?.state === 'missing_original';
      const waitState = isMissing
        ? (source.in_trash === true ? 'missing_original_trash' : 'missing_original_purged')
        : (wait?.state || 'pending_queued');
      const isAttention = waitState === 'low_disk' || waitState === 'failed_integrity' || waitState === 'failed_runtime';
      const isUnavailable = waitState === 'unknown';

      const card = document.createElement('div');
      card.className = 'tr-speech-wait'
        + (isAttention ? ' tr-speech-wait--attention' : '')
        + (isUnavailable ? ' tr-speech-wait--unavailable' : '');
      card.setAttribute('data-wait-state', waitState);

      const head = document.createElement('div');
      head.className = 'tr-speech-wait-head';
      const dot = document.createElement('span');
      dot.className = 'tr-speech-dot';
      dot.setAttribute('aria-hidden', 'true');
      const headingSpan = document.createElement('span');
      headingSpan.setAttribute('data-role', 'wait-heading');
      head.appendChild(dot);
      head.appendChild(headingSpan);

      const body = document.createElement('p');
      body.className = 'tr-speech-wait-body';
      body.setAttribute('data-role', 'wait-body');

      let progressEl = null;
      const links = [];

      const langBinding = () => ({ fixed: { language: makeLangSpan(boundTag, boundAutonym) } });

      if (waitState === 'missing_original_trash') {
        headingSpan.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.missing.original.trash.heading');
        body.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.missing.original.trash');
        links.push(renderSpeechLink('/app/settings#trash', 'journal.window.transcripts.media.trash.copy.link.open.trash', 'media-open-trash'));
      } else if (waitState === 'missing_original_purged') {
        headingSpan.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.missing.original.purged.heading');
        body.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.missing.original.purged');
      } else if (waitState === 'downloading' || waitState === 'not_installed_auto') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.downloading.heading', [], langBinding());
        const received = Number(wait?.bytes_received || 0);
        const total = Number(wait?.bytes_total || 0);
        const complete = wait?.total_bytes_complete === true && total > 0;
        if (waitState === 'downloading' && complete) {
          const recStr = formatSpeechBytes(received);
          const totStr = formatSpeechBytes(total);
          renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.downloading.body', [['received', recStr], ['total', totStr]], langBinding());
          progressEl = document.createElement('progress');
          progressEl.className = 'tr-speech-wait-progress';
          progressEl.setAttribute('value', String(received));
          progressEl.setAttribute('max', String(total));
          progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.speech.wait.downloading.heading', [['language', boundAutonym]]));
          progressEl.setAttribute('aria-valuetext', `${recStr} / ${totStr}`);
        } else if (waitState === 'downloading' && received > 0) {
          renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.downloading.received.only', [['received', formatSpeechBytes(received)]], langBinding());
          progressEl = document.createElement('progress');
          progressEl.className = 'tr-speech-wait-progress';
          progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.speech.wait.downloading.heading', [['language', boundAutonym]]));
        } else {
          renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.downloading.preparing', [], langBinding());
          if (waitState === 'downloading') {
            progressEl = document.createElement('progress');
            progressEl.className = 'tr-speech-wait-progress';
            progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.speech.wait.downloading.heading', [['language', boundAutonym]]));
          }
        }
      } else if (waitState === 'verifying') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.verifying.heading', [], langBinding());
        body.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.verifying.body');
        progressEl = document.createElement('progress');
        progressEl.className = 'tr-speech-wait-progress';
        progressEl.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.speech.wait.verifying.heading', [['language', boundAutonym]]));
      } else if (waitState === 'offline_retrying') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.offline.heading', [], langBinding());
        const saved = Number(wait?.resumable_bytes || wait?.bytes_received || 0);
        if (saved > 0) {
          renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.offline.body', [['saved', formatSpeechBytes(saved)]], langBinding());
        } else {
          renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.offline.body.zero.saved', [], langBinding());
        }
      } else if (waitState === 'metered_hold') {
        headingSpan.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.metered.heading');
        renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.metered.body', [], langBinding());
        links.push(renderSpeechLink('/app/settings/#transcription', 'journal.window.health.speech.packs.open.settings'));
      } else if (waitState === 'not_installed_manual') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.manual.heading', [], langBinding());
        renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.manual.body', [], langBinding());
        links.push(renderSpeechLink('/app/settings/#transcription', 'journal.window.health.speech.packs.open.settings'));
      } else if (waitState === 'suppressed') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.suppressed.heading', [], langBinding());
        renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.suppressed.body', [], langBinding());
        links.push(renderSpeechLink('/app/settings/#transcription', 'journal.window.health.speech.packs.open.settings'));
      } else if (waitState === 'low_disk') {
        headingSpan.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.low.disk.heading');
        renderI18nMarkupInto(
          body,
          'journal.window.transcripts.speech.wait.low.disk.body',
          [
            ['required', formatSpeechBytes(wait?.required_space_bytes || 0)],
            ['free', formatSpeechBytes(wait?.free_space_bytes || 0)],
          ],
          langBinding()
        );
        links.push(renderSpeechLink('/app/settings/#transcription', 'journal.window.health.speech.packs.open.settings'));
      } else if (waitState === 'failed_integrity' || waitState === 'failed_runtime') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.failed.heading', [], langBinding());
        renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.failed.body', [], langBinding());
        links.push(renderSpeechLink('/app/settings/#transcription', 'journal.window.health.speech.packs.open.settings'));
      } else if (waitState === 'hosted_unavailable') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.hosted.unavailable.heading', [], langBinding());
        const canLocal = wait?.next_action === 'open_thinking';
        renderI18nMarkupInto(
          body,
          canLocal
            ? 'journal.window.transcripts.speech.wait.hosted.unavailable.body.can.local'
            : 'journal.window.transcripts.speech.wait.hosted.unavailable.body.no.local',
          [],
          langBinding()
        );
        if (canLocal) {
          links.push(renderSpeechLink('/app/thinking/', 'journal.window.health.speech.packs.open.thinking'));
        }
      } else if (waitState === 'lane_disabled') {
        headingSpan.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.lane.disabled.heading');
        body.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.lane.disabled.body');
        links.push(renderSpeechLink('/app/settings/#transcription', 'journal.window.health.speech.packs.open.settings'));
        links.push(renderSpeechLink('/app/thinking/', 'journal.window.health.speech.packs.open.thinking'));
      } else if (waitState === 'target_unsupported') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.target.unsupported.heading', [], langBinding());
        body.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.target.unsupported.body');
      } else if (waitState === 'not_offered_yet') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.not.offered.yet.heading', [], langBinding());
        renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.not.offered.yet.body', [], langBinding());
      } else if (waitState === 'unsupported_language') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.unsupported.language.heading', [], langBinding());
        body.textContent = window.JournalI18n.render('journal.window.transcripts.speech.wait.unsupported.language.body');
      } else if (waitState === 'unknown') {
        renderI18nMarkupInto(headingSpan, 'journal.window.transcripts.speech.wait.unknown.heading', [], langBinding());
        renderI18nMarkupInto(body, 'journal.window.transcripts.speech.wait.unknown.body', [], langBinding());
        links.push(renderSpeechLink('/app/health/', 'journal.window.settings.spoken.readiness.view.status'));
      } else {
        headingSpan.textContent = window.JournalI18n.render('journal.window.transcripts.analysis.state.pending');
        renderI18nMarkupInto(body, 'journal.window.transcripts.speech.bound.language', [], langBinding());
      }

      card.appendChild(head);
      card.appendChild(body);
      if (progressEl) card.appendChild(progressEl);
      if (links.length > 0) {
        const linksWrap = document.createElement('div');
        linksWrap.className = 'tr-speech-wait-links';
        links.forEach(link => linksWrap.appendChild(link));
        card.appendChild(linksWrap);
      }

      const uiState = getRetargetUiState(selectedSegment, source.source_id);
      const statusEl = document.createElement('p');
      statusEl.className = 'tr-speech-retarget-status';
      statusEl.setAttribute('data-role', 'retarget-status');
      statusEl.setAttribute('data-source-id', source.source_id || '');
      statusEl.setAttribute('role', 'status');
      statusEl.setAttribute('aria-live', 'polite');
      statusEl.setAttribute('tabindex', '-1');
      if (uiState.receipt?.text) {
        statusEl.textContent = uiState.receipt.text;
        statusEl.hidden = false;
      } else {
        statusEl.hidden = true;
      }
      card.appendChild(statusEl);

      const retargetAllowed = source.retarget_allowed === true
        && source.original_available === true
        && source.in_trash !== true
        && source.state !== 'analyzed';

      if (retargetAllowed) {
        const compositeKey = speechCompositeKey(selectedSegment, source.source_id);
        const busy = retargetInFlight.has(compositeKey);
        if (!uiState.open) {
          const trigger = document.createElement('button');
          trigger.type = 'button';
          trigger.className = 'tr-speech-retarget-trigger';
          trigger.setAttribute('data-action', 'open-retarget');
          trigger.setAttribute('data-source-id', source.source_id || '');
          trigger.textContent = window.JournalI18n.render('journal.window.transcripts.speech.retarget.trigger');
          trigger.addEventListener('click', () => {
            const opts = speechRetargetOptionList(source, data);
            const alternate = opts.find(opt => opt.tag !== boundTag) || opts[0];
            uiState.open = true;
            uiState.draftTag = alternate ? alternate.tag : boundTag;
            patchSpeechSourceInActivePanes(source.source_id, { focusRole: 'retarget-lang' });
          });
          card.appendChild(trigger);
        } else {
          const drawer = document.createElement('div');
          drawer.className = 'tr-speech-retarget-drawer';
          drawer.setAttribute('role', 'region');
          drawer.setAttribute('data-role', 'retarget-drawer');
          drawer.setAttribute('data-source-id', source.source_id || '');
          drawer.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.speech.retarget.trigger'));

          if ((data.audio_speech?.sources || []).length > 1) {
            const sourceMeta = document.createElement('p');
            sourceMeta.className = 'tr-speech-retarget-help';
            sourceMeta.textContent = `${window.JournalI18n.render('journal.window.transcripts.speech.retarget.source.label')}: ${source.source_id}`;
            drawer.appendChild(sourceMeta);
          }

          const field = document.createElement('div');
          field.className = 'tr-speech-retarget-field';
          const selectId = `tr-retarget-lang-${(targetEl.dataset.tab || 'pane')}-${String(source.source_id || 'audio').replace(/[^a-zA-Z0-9_-]/g, '_')}`;
          const lbl = document.createElement('label');
          lbl.setAttribute('for', selectId);
          lbl.textContent = window.JournalI18n.render('journal.window.transcripts.speech.retarget.language.label');
          const select = document.createElement('select');
          select.id = selectId;
          select.className = 'tr-speech-retarget-select';
          select.setAttribute('data-role', 'retarget-lang');
          select.setAttribute('data-source-id', source.source_id || '');

          const options = speechRetargetOptionList(source, data);
          const draftTag = (uiState.draftTag && options.some(o => o.tag === uiState.draftTag))
            ? uiState.draftTag
            : (options.find(o => o.tag !== boundTag)?.tag || options[0]?.tag || boundTag);
          uiState.draftTag = draftTag;

          options.forEach(opt => {
            const optEl = document.createElement('option');
            optEl.value = opt.tag;
            optEl.setAttribute('value', opt.tag);
            if (opt.tag) optEl.setAttribute('lang', opt.tag);
            optEl.textContent = retargetOptionLabel(opt);
            if (opt.tag === draftTag) {
              optEl.setAttribute('selected', '');
            }
            select.appendChild(optEl);
          });
          select.value = draftTag;

          select.addEventListener('change', (e) => {
            uiState.draftTag = e.target.value;
            window.SolFocus?.keepAfterPick?.(select, ctx);
            updateRetargetDrawerDynamicParts(drawer, source, data, uiState.draftTag);
          });

          field.appendChild(lbl);
          field.appendChild(select);
          drawer.appendChild(field);

          const scopeEl = document.createElement('p');
          scopeEl.className = 'tr-speech-retarget-help';
          scopeEl.setAttribute('data-role', 'retarget-scope');
          const defaultLang = data.audio_speech?.default_language;
          const defaultLabel = defaultLang?.autonym || defaultLang?.tag || '';
          if (defaultLabel) {
            renderI18nMarkupInto(
              scopeEl,
              'journal.window.transcripts.speech.retarget.scope',
              [],
              { fixed: { default_language: makeLangSpan(defaultLang?.tag, defaultLabel) } }
            );
          } else {
            scopeEl.textContent = window.JournalI18n.render('journal.window.transcripts.speech.retarget.scope.generic');
          }
          drawer.appendChild(scopeEl);

          const laneEl = document.createElement('p');
          laneEl.className = 'tr-speech-retarget-help';
          const lane = wait?.lane || 'local';
          laneEl.textContent = window.JournalI18n.render(
            lane === 'confidential'
              ? 'journal.window.transcripts.speech.retarget.lane.confidential'
              : lane === 'disabled'
                ? 'journal.window.transcripts.speech.retarget.lane.disabled'
                : 'journal.window.transcripts.speech.retarget.lane.local'
          );
          drawer.appendChild(laneEl);

          const sizeEl = document.createElement('p');
          sizeEl.className = 'tr-speech-retarget-help';
          sizeEl.setAttribute('data-role', 'retarget-size-note');
          sizeEl.hidden = true;
          drawer.appendChild(sizeEl);

          const actions = document.createElement('div');
          actions.className = 'tr-speech-retarget-actions';
          const submitBtn = document.createElement('button');
          submitBtn.type = 'button';
          submitBtn.className = 'tr-speech-retarget-submit';
          submitBtn.setAttribute('data-action', 'submit-retarget');
          submitBtn.setAttribute('data-source-id', source.source_id || '');
          if (busy) {
            if (window.SolFocus?.setBusy) window.SolFocus.setBusy(submitBtn, true);
            else {
              submitBtn.setAttribute('aria-disabled', 'true');
              submitBtn.setAttribute('aria-busy', 'true');
            }
          }
          submitBtn.addEventListener('click', () => {
            if (submitBtn.getAttribute('aria-disabled') === 'true' || retargetInFlight.has(compositeKey)) return;
            submitPendingLanguageRetarget(source, uiState.draftTag, submitBtn);
          });

          const cancelBtn = document.createElement('button');
          cancelBtn.type = 'button';
          cancelBtn.className = 'tr-speech-retarget-cancel';
          cancelBtn.setAttribute('data-action', 'cancel-retarget');
          cancelBtn.setAttribute('data-source-id', source.source_id || '');
          cancelBtn.textContent = window.JournalI18n.render('journal.window.transcripts.speech.retarget.cancel', [['current_language', boundAutonym]]);
          cancelBtn.addEventListener('click', () => {
            uiState.open = false;
            patchSpeechSourceInActivePanes(source.source_id, { focusRole: 'open-retarget' });
          });

          actions.appendChild(submitBtn);
          actions.appendChild(cancelBtn);
          drawer.appendChild(actions);

          drawer.addEventListener('keydown', (e) => {
            if (e.key === 'Escape') {
              e.preventDefault();
              e.stopPropagation();
              uiState.open = false;
              patchSpeechSourceInActivePanes(source.source_id, { focusRole: 'open-retarget' });
            }
          });

          updateRetargetDrawerDynamicParts(drawer, source, data, draftTag);
          card.appendChild(drawer);
        }
      }

      return card;
    }

    function renderSpeechSourceHeaderAndWait(sourceCard, source, data, targetEl) {
      const headEl = sourceCard.querySelector('[data-role="speech-source-head"]');
      const waitSlot = sourceCard.querySelector('[data-role="speech-wait-slot"]');
      const waiting = isSpeechSourceWaiting(source);
      sourceCard.setAttribute('data-source-state', source.state || (waiting ? 'pending' : 'analyzed'));

      if (headEl) {
        if (!waiting) {
          headEl.hidden = true;
          headEl.replaceChildren();
        } else {
          headEl.hidden = false;
          const nodes = [];
          if ((data.audio_speech?.sources || []).length > 1 && source.source_id) {
            const idEl = document.createElement('span');
            idEl.className = 'tr-speech-source-id';
            idEl.textContent = source.source_id;
            nodes.push(idEl);
          }
          if (source.bound_language?.autonym || source.bound_language?.tag) {
            const langPill = document.createElement('span');
            langPill.className = 'tr-speech-pill';
            langPill.setAttribute('data-role', 'bound-language');
            renderI18nMarkupInto(
              langPill,
              'journal.window.transcripts.speech.bound.language',
              [],
              { fixed: { language: makeLangSpan(source.bound_language.tag, source.bound_language.autonym) } }
            );
            nodes.push(langPill);
          }
          if (source.bound_language?.origin === 'owner_correction') {
            const overridePill = document.createElement('span');
            overridePill.className = 'tr-speech-pill';
            overridePill.setAttribute('data-role', 'origin-override');
            overridePill.textContent = window.JournalI18n.render('journal.window.transcripts.speech.origin.override');
            nodes.push(overridePill);
          }
          headEl.replaceChildren(...nodes);
        }
      }

      if (waitSlot) {
        if (!waiting) {
          waitSlot.hidden = true;
          waitSlot.replaceChildren();
        } else {
          waitSlot.hidden = false;
          waitSlot.replaceChildren(renderSpeechWaitCardElement(source, data, targetEl));
        }
      }
    }

    function focusSpeechControlInActivePane(sourceId, focusRole) {
      if (!focusRole || !activeTab) return;
      const pane = tabPanes[activeTab];
      if (!pane) return;
      let target = null;
      if (focusRole === 'retarget-lang') {
        target = pane.querySelector(`[data-role="retarget-lang"][data-source-id="${sourceId}"]`);
      } else if (focusRole === 'open-retarget') {
        target = pane.querySelector(`[data-action="open-retarget"][data-source-id="${sourceId}"]`);
      } else if (focusRole === 'retarget-status') {
        target = pane.querySelector(`[data-role="retarget-status"][data-source-id="${sourceId}"]`);
        if (!target || target.hidden) {
          target = pane.querySelector('[data-role="speech-pane-status"]');
        }
      } else if (focusRole === 'pane-status') {
        target = pane.querySelector('[data-role="speech-pane-status"]');
      }
      if (target && !target.hidden && typeof target.focus === 'function') {
        target.focus();
      }
    }

    function syncPaneSpeechStatus(pane) {
      const el = pane?.querySelector('[data-role="speech-pane-status"]');
      if (!el) return;
      const matchesSeg = paneSpeechReceipt
        && selectedSegment
        && paneSpeechReceipt.day === day
        && paneSpeechReceipt.stream === selectedSegment.stream
        && paneSpeechReceipt.segKey === selectedSegment.key;
      if (matchesSeg && paneSpeechReceipt.text) {
        el.textContent = paneSpeechReceipt.text;
        el.hidden = false;
      } else {
        el.textContent = '';
        el.hidden = true;
      }
    }

    function patchSpeechSourceInActivePanes(sourceId, { focusRole = null } = {}) {
      if (!segmentData || !hasAudioSpeechSources(segmentData)) return;
      const source = segmentData.audio_speech.sources.find(s => s.source_id === sourceId);
      if (!source) return;
      for (const tabId of ['transcript', 'audio']) {
        const pane = tabPanes[tabId];
        if (!pane) continue;
        const card = [...pane.querySelectorAll('.tr-speech-source')].find(c => c.dataset.sourceId === sourceId);
        if (card) {
          renderSpeechSourceHeaderAndWait(card, source, segmentData, pane);
        }
        syncPaneSpeechStatus(pane);
      }
      if (focusRole) focusSpeechControlInActivePane(sourceId, focusRole);
    }

    function reconcileSpeechSourcesDock(dockEl, data, targetEl) {
      const sources = Array.isArray(data.audio_speech?.sources) ? data.audio_speech.sources : [];
      const incomingIds = new Set(sources.map(s => s.source_id));
      const existingById = new Map();

      [...dockEl.children].forEach(child => {
        if (!child.classList?.contains('tr-speech-source')) return;
        const sid = child.dataset.sourceId;
        if (!incomingIds.has(sid)) {
          stopAllAudioIn(child);
          child.remove();
        } else {
          existingById.set(sid, child);
        }
      });

      sources.forEach(source => {
        let card = existingById.get(source.source_id);
        let isNew = false;
        if (!card) {
          isNew = true;
          card = document.createElement('article');
          card.className = 'tr-speech-source';
          card.setAttribute('data-source-id', source.source_id || '');
          const headEl = document.createElement('div');
          headEl.className = 'tr-speech-source-head';
          headEl.setAttribute('data-role', 'speech-source-head');
          const playerSlot = document.createElement('div');
          playerSlot.className = 'tr-speech-source-player';
          playerSlot.setAttribute('data-role', 'speech-source-player');
          const waitSlot = document.createElement('div');
          waitSlot.className = 'tr-speech-wait-slot';
          waitSlot.setAttribute('data-role', 'speech-wait-slot');
          card.appendChild(headEl);
          card.appendChild(playerSlot);
          card.appendChild(waitSlot);
        }

        const playerSlot = card.querySelector('[data-role="speech-source-player"]');
        const existingAudio = playerSlot.querySelector('audio[data-role="segment-audio"]');
        const existingUrl = existingAudio?.dataset?.audioUrl || '';
        const playable = isSpeechSourcePlayable(source);
        const nextSourceState = source.state || (isSpeechSourceWaiting(source) ? 'pending' : 'analyzed');

        if (playable) {
          if (existingAudio && existingUrl === source.audio_file) {
            existingAudio.dataset.sourceState = nextSourceState;
            wireSegmentAudioPlayer(existingAudio, targetEl);
          } else {
            if (existingAudio) stopAudioElement(existingAudio);
            const built = buildSpeechAudioPlayerElement(source, data);
            playerSlot.replaceChildren(built.wrap);
            wireSegmentAudioPlayer(built.audio, targetEl);
          }
          playerSlot.hidden = false;
        } else {
          if (existingAudio) stopAudioElement(existingAudio);
          playerSlot.replaceChildren();
          playerSlot.hidden = true;
        }

        renderSpeechSourceHeaderAndWait(card, source, data, targetEl);

        if (isNew) {
          dockEl.appendChild(card);
        }
      });
      dockEl.hidden = sources.length === 0;
    }

    function renderSpeechProvenanceElement(data) {
      const sources = Array.isArray(data.audio_speech?.sources) ? data.audio_speech.sources : [];
      const withProv = sources.filter(s => s && s.published_provenance);
      if (withProv.length === 0) return null;

      const details = document.createElement('details');
      details.className = 'tr-speech-provenance';
      details.setAttribute('data-role', 'speech-provenance');
      const summary = document.createElement('summary');
      summary.textContent = window.JournalI18n.render('journal.window.transcripts.speech.provenance.summary');
      details.appendChild(summary);

      const list = document.createElement('div');
      list.className = 'tr-speech-provenance-list';
      withProv.forEach(source => {
        const prov = source.published_provenance;
        const item = document.createElement('div');
        item.className = 'tr-speech-provenance-item';
        if (source.source_id) item.setAttribute('data-source-id', source.source_id);

        if (withProv.length > 1 && source.source_id) {
          const srcLine = document.createElement('span');
          srcLine.className = 'tr-speech-source-id';
          srcLine.textContent = source.source_id;
          item.appendChild(srcLine);
        }

        const langLine = document.createElement('span');
        langLine.setAttribute('data-role', 'provenance-language');
        renderI18nMarkupInto(
          langLine,
          'journal.window.transcripts.speech.provenance.language',
          [],
          { fixed: { language: makeLangSpan(prov.spoken_tag, prov.spoken_autonym) } }
        );
        item.appendChild(langLine);

        const timingLine = document.createElement('span');
        timingLine.setAttribute('data-role', 'provenance-timing');
        const timingKey = prov.timing_precision === 'word_bounds'
          ? 'journal.window.transcripts.speech.provenance.timing.word.bounds'
          : prov.timing_precision === 'token_starts'
            ? 'journal.window.transcripts.speech.provenance.timing.token.starts'
            : 'journal.window.transcripts.speech.provenance.timing.segment';
        timingLine.textContent = window.JournalI18n.render(timingKey);
        item.appendChild(timingLine);

        if (prov.spoken_tag === 'hi' && prov.profile_id === 'indic-600m-ext2-r1-hi') {
          const scriptLine = document.createElement('span');
          scriptLine.setAttribute('data-role', 'provenance-script-note');
          renderI18nMarkupInto(
            scriptLine,
            'journal.window.transcripts.speech.provenance.hindi.script.note',
            [],
            { fixed: { language: makeLangSpan(prov.spoken_tag, prov.spoken_autonym || 'हिन्दी') } }
          );
          item.appendChild(scriptLine);
        }
        list.appendChild(item);
      });
      details.appendChild(list);
      return details;
    }

    async function refreshCurrentSegmentInPlace(expectedSeg, expectedDay) {
      try {
        const response = await dayFetch(`/app/transcripts/api/segment/${expectedDay}/${expectedSeg.stream}/${expectedSeg.key}`);
        if (!response.ok) return { ok: false };
        const freshData = await response.json();
        if (
          ctx.disposed
          || day !== expectedDay
          || !selectedSegment
          || selectedSegment.key !== expectedSeg.key
          || selectedSegment.stream !== expectedSeg.stream
        ) {
          return { ok: false, stale: true };
        }
        reconcileLoadedSegmentInPlace(freshData);
        return { ok: true, data: freshData };
      } catch (err) {
        console.debug('transcripts: in-place segment refresh failed', err);
        return { ok: false };
      }
    }

    function reconcileLoadedSegmentInPlace(freshData) {
      segmentData = freshData;
      currentImageFiles = freshData.image_files || {};
      selectedSegmentZone = freshData.capture_zone || null;
      TR_COPY = freshData.transcripts_copy || {};
      if (freshData.data_state) applySegmentDataState(freshData.data_state);

      for (const tabId of ['transcript', 'audio']) {
        const pane = tabPanes[tabId];
        if (!pane) continue;
        if (tabId === 'transcript') {
          renderSegmentTimeline(freshData, true, true, pane, true, true);
        } else if (tabId === 'audio') {
          renderSegmentTimeline(freshData, true, false, pane, false, false);
        }
      }
      renderDamagedNotice(freshData);
      renderWarningNotice(freshData);
    }

    async function submitPendingLanguageRetarget(source, targetTag, submitBtn) {
      if (!selectedSegment || !source?.source_id || !targetTag) return;
      const seg = selectedSegment;
      const reqDay = day;
      const compositeKey = speechCompositeKey(seg, source.source_id);
      if (retargetInFlight.has(compositeKey)) return;

      const isSameSelection = () => (
        !ctx.disposed
        && day === reqDay
        && selectedSegment
        && selectedSegment.key === seg.key
        && selectedSegment.stream === seg.stream
      );

      retargetInFlight.add(compositeKey);
      if (window.SolFocus?.setBusy) window.SolFocus.setBusy(submitBtn, true);
      else {
        submitBtn.setAttribute('aria-disabled', 'true');
        submitBtn.setAttribute('aria-busy', 'true');
      }

      const options = speechRetargetOptionList(source, segmentData || {});
      const targetOpt = options.find(opt => opt.tag === targetTag);
      const targetAutonym = targetOpt?.autonym || targetTag;

      const url = segmentUrl(seg, reqDay);
      const asked = {
        modality: 'audio',
        intent: 'retarget_pending_language',
        source_id: source.source_id,
        language: targetTag,
        expected_revision: source.cas_revision,
      };
      const boundIn = (read) => read?.audio_speech?.sources?.find(s => s.source_id === source.source_id);
      const tell = async ({ state, value, error }) => {
        // What is drawn from here on has a button that can be pressed.
        retargetInFlight.delete(compositeKey);
        if (!drawnAt(seg, reqDay, state)) return;
        // A recording opened again since has a drawer of its own.
        const uiState = getRetargetUiState(seg, source.source_id);
        const body = value || (state === 'saved' ? boundIn(seen) : null) || {};

        if (state === 'saved') {
          const liveSource = segmentData?.audio_speech?.sources?.find(s => s.source_id === source.source_id);
          if (liveSource) {
            if (body.bound_language) liveSource.bound_language = body.bound_language;
            if (body.cas_revision) liveSource.cas_revision = body.cas_revision;
          }
          const savedLang = body.bound_language?.autonym || targetAutonym;
          const savedText = window.JournalI18n.render('journal.window.transcripts.speech.retarget.saved', [['language', savedLang]]);
          uiState.open = false;
          uiState.receipt = { text: savedText, tone: 'ok' };
          paneSpeechReceipt = null;
          patchSpeechSourceInActivePanes(source.source_id, { focusRole: 'retarget-status' });
          const refreshed = await refreshCurrentSegmentInPlace(seg, reqDay);
          if (refreshed.stale || !isSameSelection()) return;
          if (refreshed.ok) {
            const refreshedSource = refreshed.data?.audio_speech?.sources?.find(s => s.source_id === source.source_id);
            if (!refreshedSource || !isSpeechSourceWaiting(refreshedSource)) {
              paneSpeechReceipt = { day: reqDay, stream: seg.stream, segKey: seg.key, text: savedText, tone: 'ok' };
              for (const tabId of ['transcript', 'audio']) syncPaneSpeechStatus(tabPanes[tabId]);
              focusSpeechControlInActivePane(source.source_id, 'pane-status');
            } else {
              focusSpeechControlInActivePane(source.source_id, 'retarget-status');
            }
          }
          return;
        }

        if (state === 'refused') {
          const code = error.reasonCode;
          if (code === 'already_analyzed') {
            const msg = window.JournalI18n.render('journal.window.transcripts.speech.retarget.error.already.analyzed');
            uiState.open = false;
            uiState.receipt = { text: msg, tone: 'err' };
            paneSpeechReceipt = { day: reqDay, stream: seg.stream, segKey: seg.key, text: msg, tone: 'err' };
            const refreshed = await refreshCurrentSegmentInPlace(seg, reqDay);
            if (refreshed.stale || !isSameSelection()) return;
            if (!refreshed.ok) {
              const failMsg = window.JournalI18n.render('journal.window.transcripts.speech.retarget.error.refresh.failed');
              uiState.receipt = { text: failMsg, tone: 'err' };
              paneSpeechReceipt = { day: reqDay, stream: seg.stream, segKey: seg.key, text: failMsg, tone: 'err' };
              patchSpeechSourceInActivePanes(source.source_id, { focusRole: 'retarget-status' });
            } else {
              focusSpeechControlInActivePane(source.source_id, 'retarget-status');
            }
            return;
          }
          if (code === 'raw_media_not_available') {
            const msg = window.JournalI18n.render('journal.window.transcripts.speech.retarget.error.missing.original');
            uiState.open = false;
            uiState.receipt = { text: msg, tone: 'err' };
            paneSpeechReceipt = null;
            const refreshed = await refreshCurrentSegmentInPlace(seg, reqDay);
            if (refreshed.stale || !isSameSelection()) return;
            if (!refreshed.ok) {
              const liveSource = segmentData?.audio_speech?.sources?.find(s => s.source_id === source.source_id);
              if (liveSource) {
                liveSource.original_available = false;
                liveSource.retarget_allowed = false;
              }
              reconcileLoadedSegmentInPlace(segmentData);
            }
            focusSpeechControlInActivePane(source.source_id, 'retarget-status');
            return;
          }
          if (code === 'revision_mismatch') {
            uiState.open = false;
            paneSpeechReceipt = null;
            const refreshed = await refreshCurrentSegmentInPlace(seg, reqDay);
            if (refreshed.stale || !isSameSelection()) return;
            if (refreshed.ok) {
              const msg = window.JournalI18n.render('journal.window.transcripts.speech.retarget.error.changed');
              uiState.receipt = { text: msg, tone: 'err' };
              const refreshedSource = refreshed.data?.audio_speech?.sources?.find(s => s.source_id === source.source_id);
              if (!refreshedSource || !isSpeechSourceWaiting(refreshedSource)) {
                paneSpeechReceipt = { day: reqDay, stream: seg.stream, segKey: seg.key, text: msg, tone: 'err' };
                for (const tabId of ['transcript', 'audio']) syncPaneSpeechStatus(tabPanes[tabId]);
                focusSpeechControlInActivePane(source.source_id, 'pane-status');
              } else {
                patchSpeechSourceInActivePanes(source.source_id, { focusRole: 'retarget-status' });
              }
            } else {
              const failMsg = window.JournalI18n.render('journal.window.transcripts.speech.retarget.error.refresh.failed');
              uiState.receipt = { text: failMsg, tone: 'err' };
              patchSpeechSourceInActivePanes(source.source_id, { focusRole: 'retarget-status' });
            }
            return;
          }
        }

        // Anything else keeps the drawer open and says what is known.
        const errText = window.SolWrites.unsettledText(state) || analysisRefused();
        uiState.receipt = { text: errText, tone: 'err' };
        patchSpeechSourceInActivePanes(source.source_id, { focusRole: 'retarget-status' });
      };
      let seen = null;
      try {
        await tell(await window.SolWrites.settle(ctx, {
          subject: `language ${url} ${source.source_id}`,
          intent: JSON.stringify(asked),
          kind: 'language',
          refused: [
            400, 'unsupported_language', 'raw_media_not_available', 'ambiguous_source', 'already_analyzed',
            'invalid_operation_for_state', 'revision_mismatch'
          ],
          send: () => postJson(`${url}/reprocess`, asked),
          check: async () => {
            seen = await readSegment(url);
            return seen;
          },
          shown: (read) => boundIn(read)?.bound_language?.tag === targetTag
            && boundIn(read).cas_revision !== asked.expected_revision,
          late: tell,
        }));
      } finally {
        if (submitBtn && submitBtn.isConnected) {
          if (window.SolFocus?.setBusy) window.SolFocus.setBusy(submitBtn, false);
          else {
            submitBtn.removeAttribute('aria-disabled');
            submitBtn.removeAttribute('aria-busy');
          }
        }
      }
    }

    function renderSegmentTimeline(data, showAudio, showScreen, targetEl, showBrowser = true, showImage = false) {
      const browserOnlyView = showBrowser && !showAudio && !showScreen && !showImage;
      const imageOnlyView = showImage && !showAudio && !showScreen && !showBrowser;
      const chunks = (data.chunks || []).filter(c => {
        if (browserOnlyView && c.type !== 'browser') return false;
        if (imageOnlyView && c.type !== 'image') return false;
        if (c.type === 'transcript' && (!showAudio || !showScreen)) return false;
        if (c.type === 'audio' && !showAudio) return false;
        if (c.type === 'screen' && !showScreen) return false;
        if (c.type === 'browser' && !showBrowser) return false;
        if (c.type === 'image' && !showImage) return false;
        return true;
      });
      const dataState = data.data_state || {};

      if (isBodySummarySegment() && showAudio && showScreen) {
        setPaneEntryCount(targetEl, null);
        targetEl.innerHTML = renderBodyContextCard(data);
        attachBodyWindowButtons(targetEl);
        return;
      }

      const textOnlyScreen = showScreen
        && Object.keys(currentVideoFiles).length === 0
        && Object.keys(currentImageFiles).length === 0;

      // Build flat list of all screen and image frames for modal navigation. This
      // pane stays when another is drawn, so its controls keep this one.
      const paneFrames = chunks.filter(c => c.type === 'screen' || c.type === 'image');
      allScreenFrames = paneFrames;
      currentFrameIndex = -1;

      const granolaNotes = data.granola && showAudio ? renderGranolaContext(data.granola) : '';
      if (chunks.length === 0 && granolaNotes) {
        setPaneEntryCount(targetEl, 0);
        targetEl.innerHTML = granolaNotes
          + `<p class="tr-granola-empty">${escapeHtml(GRANOLA_COPY.noTranscript)}</p>`;
        return;
      }

      const useAudioSpeechDock = showAudio && hasAudioSpeechSources(data) && !data.granola;
      let bodyContainer = targetEl;

      if (useAudioSpeechDock) {
        let paneStatusEl = targetEl.querySelector('[data-role="speech-pane-status"]');
        let dockEl = targetEl.querySelector('[data-role="speech-sources"]');
        let bodyHostEl = targetEl.querySelector('[data-role="speech-timeline-body"]');
        if (!paneStatusEl || !dockEl || !bodyHostEl) {
          stopAllAudioIn(targetEl);
          targetEl.replaceChildren();
          paneStatusEl = document.createElement('p');
          paneStatusEl.className = 'tr-speech-pane-status';
          paneStatusEl.setAttribute('data-role', 'speech-pane-status');
          paneStatusEl.setAttribute('role', 'status');
          paneStatusEl.setAttribute('aria-live', 'polite');
          paneStatusEl.setAttribute('tabindex', '-1');
          paneStatusEl.hidden = true;
          dockEl = document.createElement('div');
          dockEl.className = 'tr-speech-sources';
          dockEl.setAttribute('data-role', 'speech-sources');
          bodyHostEl = document.createElement('div');
          bodyHostEl.className = 'tr-speech-timeline-body';
          bodyHostEl.setAttribute('data-role', 'speech-timeline-body');
          targetEl.appendChild(paneStatusEl);
          targetEl.appendChild(dockEl);
          targetEl.appendChild(bodyHostEl);
        }
        syncPaneSpeechStatus(targetEl);
        reconcileSpeechSourcesDock(dockEl, data, targetEl);
        bodyContainer = bodyHostEl;
      }

      if (chunks.length === 0) {
        setPaneEntryCount(targetEl, 0);
        if (useAudioSpeechDock) {
          const anyWaiting = data.audio_speech.sources.some(isSpeechSourceWaiting);
          if (anyWaiting) {
            let extraHtml = '';
            if (showAudio && showScreen && showImage) {
              const otherStates = Object.keys(dataState)
                .filter(modality => modality !== 'audio' && dataState[modality] && dataState[modality] !== 'analyzed')
                .map(modality => renderDataStateAffordance(modality, dataState[modality], data))
                .filter(Boolean);
              if (otherStates.length > 0) {
                extraHtml = `<div class="tr-state-stack">${otherStates.join('')}</div>`;
              }
            }
            bodyContainer.innerHTML = extraHtml;
          } else if (showAudio && !showScreen && !showImage && dataState.audio && dataState.audio !== 'analyzed') {
            bodyContainer.innerHTML = renderDataStateAffordance('audio', dataState.audio, data);
          } else if (showAudio && showScreen && showImage) {
            const states = Object.keys(dataState)
              .filter(modality => dataState[modality] && dataState[modality] !== 'analyzed')
              .map(modality => renderDataStateAffordance(modality, dataState[modality], data))
              .filter(Boolean);
            if (states.length > 0) {
              bodyContainer.innerHTML = `<div class="tr-state-stack">${states.join('')}</div>`;
            } else {
              bodyContainer.innerHTML = renderEmptyDataState('audio', data);
            }
          } else {
            bodyContainer.innerHTML = renderEmptyDataState('audio', data);
          }
          const provEl = renderSpeechProvenanceElement(data);
          if (provEl) bodyContainer.appendChild(provEl);
          return;
        }

        const legacyPlayerHtml = (showAudio && isLegacyAudioPlayable(data)) ? formatLegacyAudioPlayerHtml(data) : '';
        if (showAudio && !showScreen && !showImage && dataState.audio && dataState.audio !== 'analyzed') {
          targetEl.innerHTML = legacyPlayerHtml + renderDataStateAffordance('audio', dataState.audio, data);
          if (legacyPlayerHtml) wireAudioLoadedMetadata(targetEl.querySelector('audio[data-role="segment-audio"]'), targetEl);
          return;
        }
        if (!showAudio && showScreen && !showImage && dataState.screen && dataState.screen !== 'analyzed') {
          targetEl.innerHTML = renderDataStateAffordance('screen', dataState.screen, data);
          return;
        }
        if (!showAudio && !showScreen && showImage && dataState.image && dataState.image !== 'analyzed') {
          targetEl.innerHTML = renderDataStateAffordance('image', dataState.image, data);
          return;
        }
        if (showAudio && showScreen && showImage) {
          const states = Object.keys(dataState)
            .filter(modality => dataState[modality] && dataState[modality] !== 'analyzed')
            .map(modality => renderDataStateAffordance(modality, dataState[modality], data))
            .filter(Boolean);
          if (states.length > 0) {
            targetEl.innerHTML = legacyPlayerHtml + `<div class="tr-state-stack">${states.join('')}</div>`;
            if (legacyPlayerHtml) wireAudioLoadedMetadata(targetEl.querySelector('audio[data-role="segment-audio"]'), targetEl);
            return;
          }
        }
        const tabType = imageOnlyView ? 'image' : browserOnlyView ? 'browser' : !showScreen ? 'audio' : !showAudio ? 'screen' : 'transcript';
        const tabEmptyMap = {
          transcript: { icon: window.ConveyIcons.svg('file-text'), heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.no.transcript.entries'), desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.this.segment.has.no.transcript.content') },
          audio: { icon: window.ConveyIcons.svg('volume-2'), heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.no.audio.entries'), desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.this.segment.has.no.audio.content') },
          screen: { icon: window.ConveyIcons.svg('monitor'), heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.no.screen.entries'), desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.this.segment.has.no.screen.observations') },
          browser: { icon: window.ConveyIcons.svg('file-text'), heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.no.page.entries'), desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.this.segment.has.no.page.content') },
          image: { icon: window.ConveyIcons.svg('eye'), heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.no.photos'), desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.this.segment.has.no.photos') }
        };
        const emptyInfo = tabEmptyMap[tabType] || tabEmptyMap.transcript;
        targetEl.innerHTML = legacyPlayerHtml + window.SurfaceState.empty(emptyInfo);
        if (legacyPlayerHtml) wireAudioLoadedMetadata(targetEl.querySelector('audio[data-role="segment-audio"]'), targetEl);
        return;
      }

      // A terminal's moments show their text. How they were recorded goes in
      // one fold after the last of them.
      const terminalMoments = new Map();
      for (const chunk of chunks) {
        const moment = terminalMoment(chunk);
        if (moment) terminalMoments.set(chunk, moment);
      }
      const spoken = chunks.filter(chunk => !terminalMoments.has(chunk) || terminalMoments.get(chunk).html);

      // Group sequential basic screen frames together
      const displayItems = textOnlyScreen ? spoken : groupBasicScreenFrames(spoken);
      const groupEntriesByIdx = new Map();
      setPaneEntryCount(targetEl, displayItems.length);
      targetEl._speechBaseTimestamp = chunks[0]?.timestamp || 0;
      targetEl._activeAudioEntry = null;
      targetEl._activeAudioPlayer = null;
      targetEl._speechCueSeconds = null;

      const conversationHead = selectedSegment && showAudio && showScreen
        ? renderUnresolvedNotice(selectedSegment) + renderAlsoAtThisTime(selectedSegment)
        : '';
      const groupAudience = displayItems.some(item => messageAddressedToEveryone(item.message));
      const passage = linkedPassage();
      let body = renderBodyStrip(data.body_window);
      if (browser && body) {
        body = '<details class="tr-b-body"><summary>'
          + window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.body.context')
          + '</summary>' + body + '</details>';
      }
      const ownTab = showImage || showBrowser || showAudio === showScreen ? '' : showAudio ? 'audio' : 'screen';
      // A file waiting in the recordings list above has its own card there.
      const cardAbove = ownTab === 'audio' && useAudioSpeechDock && data.audio_speech.sources.some(isSpeechSourceWaiting);
      // A screenshot's own entry says where its text stands.
      const partShown = modality => chunks.some(chunk => chunk.type === modality && !chunk.screenshot);
      const owedCard = ownTab && partShown(ownTab) && !cardAbove && !data.granola ? renderOwedCard(ownTab, data) : '';
      const lostPart = modality => partShown(modality) ? renderLostPart(modality, data) : '';
      let html = (owedCard && `<div class="tr-owed">${owedCard}</div>`) + body + granolaNotes + conversationHead;
      html += `<div class="tr-unified" role="list" aria-label="${window.JournalI18n.renderHtml('journal.window.transcripts.entries.quantity', transcriptCount('items', displayItems.length))}">`;

      // Audio player section (if we have audio and no per-source speech dock already mounted players)
      if (!useAudioSpeechDock && data.audio_file && showAudio) {
        html += formatLegacyAudioPlayerHtml(data);
      }

      const audioPurged = data.media_purged?.audio && !data.audio_file && showAudio;
      const screenPurged = data.media_purged?.screen && showScreen && chunks.some(c => c.type === 'screen');
      const purgeNotice = (modality) => {
        const unrecorded = mediaMissingUnrecorded(data, modality);
        const cls = unrecorded ? 'tr-purge-notice tr-purge-notice--unrecorded' : 'tr-purge-notice';
        const attr = unrecorded ? ' data-missing-unrecorded="true"' : '';
        return `<div class="${cls}" role="presentation"${attr}>${escapeHtml(data.media_removal[modality])}`
          + (mediaInTrash(data, modality) ? ` · ${mediaTrashLink()}` : '') + '</div>';
      };
      html += audioPurged ? purgeNotice('audio') : lostPart('audio');
      html += screenPurged ? purgeNotice('screen') : lostPart('screen');

      // Render items (chunks or groups)
      displayItems.forEach((item, idx) => {
        if (item.type === 'screen-group') {
          groupEntriesByIdx.set(idx, item.entries || []);
          // Render collapsed group of basic frames
          html += renderScreenGroup(item, idx);
        } else if (item.type === 'audio') {
          const timeStr = item.time || '';
          let audioAttrs = '';
          if (item.audio_url && item.audio_origin !== undefined) {
            audioAttrs = ` data-audio-url="${escapeHtml(item.audio_url)}" data-audio-origin="${item.audio_origin}"`;
          }
          html += `<div class="tr-entry tr-entry-audio" data-idx="${idx}" data-type="audio" data-timestamp="${item.timestamp}"${audioAttrs} role="listitem" tabindex="0" aria-label="${window.JournalI18n.renderHtml('journal.window.transcripts.entry.play.from.time', [['time', readerClock(timeStr)]])}">`;
          html += entryTimeHtml(timeStr);
          html += '<div class="tr-entry-content">';
          html += `<span class="sr-only">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.audio.variant2')} </span>`;
          html += `<div class="tr-speaker-slot" data-speaker-slot>${renderSpeakerSlot(item, idx, data)}</div>`;
          html += `<div class="tr-entry-text">${renderAudioText(item)}</div>`;
          html += '</div></div>';
        } else if (item.type === 'transcript' && item.message) {
          html += renderMessageEntry(item, idx, groupAudience, passage);
        } else if (item.type === 'markdown' && item.desktop_activity) {
          html += renderDesktopActivityEntry(item, idx);
        } else if (item.type === 'markdown' || item.type === 'transcript') {
          // A caption cue's clock arrives with milliseconds; the line shows seconds.
          const timeStr = String(item.time || '').replace(/^(\d{2}:\d{2}:\d{2})\.\d+$/, '$1');
          const speaker = item.speaker ? `<strong>${escapeHtml(item.speaker)}:</strong> ` : '';
          const text = item.type === 'transcript'
            ? speaker + escapeHtml(item.text || '').replace(/\n/g, '<br>')
            : window.AppServices.renderMarkdown(item.markdown) || '';
          html += `<div class="tr-entry tr-entry-transcript" data-idx="${idx}" data-type="${escapeHtml(item.type)}" data-timestamp="${item.timestamp ?? ''}" role="listitem" tabindex="0">`;
          html += entryTimeHtml(timeStr);
          html += '<div class="tr-entry-content">';
          html += `<div class="tr-entry-text">${text}</div>`;
          if (selectedSegment?.stream === 'import.facebook') html += messageAttachmentsHtml(item.attachments, selectedSegment.stream);
          html += '</div></div>';
        } else if (item.type === 'calendar') {
          // A calendar note reads as plain text, one field per line.
          const timeStr = item.time || '';
          const text = escapeHtml(item.text || '').replace(/\n/g, '<br>');
          html += `<div class="tr-entry tr-entry-transcript" data-idx="${idx}" data-type="calendar" data-timestamp="${item.timestamp}" role="listitem" tabindex="0">`;
          html += entryTimeHtml(timeStr);
          html += '<div class="tr-entry-content">';
          html += `<div class="tr-entry-text">${text}</div>`;
          html += '</div></div>';
        } else if (item.type === 'browser') {
          const timeStr = item.time || '';
          const markdown = window.AppServices.renderMarkdown(item.markdown) || '';
          const source = item.source_ref || {};
          const siteName = source.site_name || source.site || source.file || window.JournalI18n.render('journal.window.transcripts.kind.pages');
          const title = source.title || '';
          html += `<div class="tr-entry tr-entry-browser" data-idx="${idx}" data-type="browser" data-timestamp="${item.timestamp}" role="listitem">`;
          html += entryTimeHtml(timeStr);
          html += '<div class="tr-entry-content">';
          html += `<span class="sr-only">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.pages')} </span>`;
          html += `<div class="tr-browser-site">${escapeHtml(siteName)}${title ? `<span class="tr-browser-title">${escapeHtml(title)}</span>` : ''}</div>`;
          html += `<div class="tr-entry-text">${markdown}</div>`;
          html += '</div></div>';
        } else if (item.type === 'image') {
          html += renderPhotoEntry(item, idx);
        } else if (terminalMoments.has(item)) {
          html += '<div class="tr-entry tr-entry-terminal" role="listitem">';
          html += entryTimeHtml(item.time);
          html += '<div class="tr-entry-content">';
          html += `<span class="sr-only">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.screen.variant2')} </span>`;
          html += `<div class="tr-screen-text">${terminalMoments.get(item).html}</div>`;
          html += '</div></div>';
        } else if (item.type === 'screen' && item.screenshot) {
          html += renderScreenshotEntry(item, idx);
        } else if (item.type === 'screen') {
          if (textOnlyScreen) {
            const timeStr = item.time || '';
            const rawMd = timeStr ? withoutLeadingTimeHeading(item.markdown) : item.markdown;
            const markdown = renderScreenChunkMarkdown(rawMd) || window.JournalI18n.render('journal.window.transcripts.media.screen.activity');
            html += '<div class="tr-entry" role="listitem">';
            html += entryTimeHtml(timeStr);
            html += '<div class="tr-entry-content">';
            html += `<span class="sr-only">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.screen.variant2')} </span>`;
            html += `<div class="tr-screen-text">${markdown}</div>`;
            html += '</div></div>';
          } else {
            // Enhanced screen frame - render fully
            html += renderEnhancedScreenEntry(item, idx);
          }
        }
      });

      html += '</div>';
      if (terminalMoments.size > 0) {
        if (displayItems.every(item => terminalMoments.has(item) && !terminalMoments.get(item).hasText)) {
          html += `<p class="tr-terminal-empty">${window.JournalI18n.renderHtml('journal.window.transcripts.terminal.empty')}</p>`;
        }
        html += renderTerminalDetails(terminalMoments);
      }
      bodyContainer.innerHTML = html;
      if (useAudioSpeechDock) {
        const provEl = renderSpeechProvenanceElement(data);
        if (provEl) bodyContainer.appendChild(provEl);
      }
      wireMessagePane(bodyContainer);
      attachBodyWindowButtons(bodyContainer);
      attachSpeakerPickerHandlers(bodyContainer);
      trimHeadingMilliseconds(bodyContainer);
      boundEntryList(bodyContainer);
      targetEl._linked = openLinked(bodyContainer);
      if (browser) browser.indexMinutes(bodyContainer, revealBoundedEntry);
      collapseLongPreBlocks(bodyContainer);
      // A pre inside a closed disclosure has no measurable height, so re-check
      // once one opens. 'toggle' does not bubble; listen in the capture phase.
      if (targetEl.dataset.preToggleWired !== 'true') {
        targetEl.dataset.preToggleWired = 'true';
        targetEl.addEventListener('toggle', () => collapseLongPreBlocks(targetEl), true);
      }

      // Wire every mounted audio element in this pane once (legacy single player or per-source dock players).
      const paneAudioPlayers = [...targetEl.querySelectorAll('audio[data-role="segment-audio"]')];
      paneAudioPlayers.forEach(audio => wireSegmentAudioPlayer(audio, targetEl));

      const findAudioForEntry = (entry) => {
        const players = [...targetEl.querySelectorAll('audio[data-role="segment-audio"]')];
        if (players.length === 0) return null;
        const audioUrl = entry.dataset.audioUrl;
        if (audioUrl) {
          const exact = players.find(a =>
            a.dataset.audioUrl === audioUrl
            || a.getAttribute('src') === audioUrl
            || a.querySelector('source')?.getAttribute('src') === audioUrl
          );
          if (exact) return exact;
        }
        return players.find(a => !a.dataset.sourceState || a.dataset.sourceState === 'analyzed') || players[0];
      };

      // Set the player to an entry's line: played on a click, only cued for a
      // link's moment.
      const seekToEntry = (entry, play) => {
        const targetAudio = findAudioForEntry(entry);
        if (!targetAudio) return;
        const audioUrl = entry.dataset.audioUrl;
        const audioOrigin = entry.dataset.audioOrigin;
        const timestamp = parseInt(entry.dataset.timestamp, 10);
        let offsetSec;
        if (audioUrl && audioOrigin !== undefined) {
          offsetSec = Math.max(0, (timestamp - parseInt(audioOrigin, 10)) / 1000);
          if (targetAudio.getAttribute('src') !== audioUrl && targetAudio.src !== audioUrl) {
            targetAudio.src = audioUrl;
            targetAudio.dataset.audioUrl = audioUrl;
          }
        } else if (segmentData?.audio_file || targetAudio.dataset.audioUrl) {
          const baseTimestamp = chunks[0]?.timestamp || timestamp;
          offsetSec = Math.max(0, (timestamp - baseTimestamp) / 1000);
        } else {
          return;
        }
        targetAudio._keptSecond = undefined;
        targetAudio.currentTime = offsetSec;
        targetEl._speechCueSeconds = play ? null : offsetSec;
        if (targetEl._activeAudioEntry && targetEl._activeAudioEntry !== entry) {
          targetEl._activeAudioEntry.classList.remove('tr-entry-active');
        }
        targetEl._activeAudioEntry = entry;
        targetEl._activeAudioPlayer = targetAudio;
        entry.classList.add('tr-entry-active');
        if (play) {
          const playResult = targetAudio.play();
          if (playResult && typeof playResult.catch === 'function') playResult.catch(() => {});
        }
      };

      // Add click handlers for audio entries to seek
      bodyContainer.querySelectorAll('.tr-entry-audio').forEach(entry => {
        entry.addEventListener('click', e => {
          if (e.target.closest('[data-action="speaker-picker"]')) return;
          seekToEntry(entry, true);
        });
      });

      // Add keyboard handler for audio entries
      bodyContainer.querySelectorAll('.tr-entry-audio').forEach(entry => {
        entry.addEventListener('keydown', e => {
          if (e.target !== entry) return;
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            entry.click();
          }
        });
      });

      // A link's moment: bring the line being said at that second into view,
      // marked, with the player set there. Nothing plays until the owner asks.
      // The match is on the clock each line shows, the one an agent reads; a
      // re-transcribed recording cues the line that now holds that second.
      const moment = selectedSegment && momentFor(selectedSegment);
      if (moment && !moment.cued) {
        let cue = null;
        for (const entry of bodyContainer.querySelectorAll('.tr-entry-audio[data-timestamp]')) {
          const clock = String(displayItems[entry.dataset.idx]?.time || '').replace(/:/g, '');
          if (!/^\d{6}$/.test(clock)) continue;
          if (clock > moment.clock) break;
          cue = entry;
        }
        if (cue) {
          moment.cued = true;
          revealBoundedEntry(bodyContainer, cue);
          targetEl._activeAudioEntry = cue;
          cue.classList.add('tr-entry-active');
          // This pane isn't showing yet: activateTab brings the line into
          // view once it is.
          moment.reveal = { pane: targetEl, entry: cue };
          seekToEntry(cue, false);
        }
      }

      // Add click handlers for enhanced screen and image entries to open modal
      targetEl.querySelectorAll('.tr-entry-screen, .tr-entry-image').forEach(entry => {
        // A screenshot's image sits in its own button; other thumbnails are
        // the target themselves.
        const thumb = entry.querySelector('.tr-entry-shot-open') || entry.querySelector('.tr-entry-thumb');
        if (thumb) {
          thumb.addEventListener('click', (e) => {
            e.stopPropagation();
            const frameIdx = parseInt(entry.dataset.frameIdx, 10);
            if (!isNaN(frameIdx)) openImageModal(frameIdx, paneFrames);
          });
        }
      });

      // Add click handlers for group headers to expand/collapse
      targetEl.querySelectorAll('.tr-group-header').forEach(header => {
        header.addEventListener('click', () => {
          const groupEl = header.parentElement;
          const isExpanded = groupEl.classList.toggle('expanded');
          header.setAttribute('aria-expanded', String(isExpanded));
          if (!isExpanded) return;
          if (groupEl.dataset.prefetched === 'true') return;
          const groupIdx = parseInt(groupEl.dataset.idx, 10);
          if (isNaN(groupIdx)) return;
          const entries = groupEntriesByIdx.get(groupIdx) || [];
          prefetchGroupThumbnails(
            entries,
            groupEl,
            targetEl,
            currentSegmentAbort?.signal
          );
        });
        header.addEventListener('keydown', e => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            header.click();
          }
        });
      });

      // Add click handlers for group grid items to open modal
      targetEl.querySelectorAll('.tr-group-item').forEach(item => {
        item.addEventListener('click', () => {
          const frameIdx = parseInt(item.dataset.frameIdx, 10);
          if (!isNaN(frameIdx)) openImageModal(frameIdx, paneFrames);
        });
        item.addEventListener('keydown', e => {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            item.click();
          }
        });
      });

      // Set up lazy loading for canvas thumbnails using IntersectionObserver
      if (!textOnlyScreen) {
        setupLazyCanvasLoading(targetEl);
      }
    }

    function prefetchGroupThumbnails(entries, groupEl, targetEl, signal) {
      const frameIdsByVideo = new Map();
      for (const entry of entries) {
        const filename = entry.source_ref?.filename;
        const frameId = entry.source_ref?.frame_id;
        if (!filename || !frameId) continue;
        if (!frameIdsByVideo.has(filename)) {
          frameIdsByVideo.set(filename, new Set());
        }
        frameIdsByVideo.get(filename).add(frameId);
      }

      const jobs = [];
      for (const [filename, frameIds] of frameIdsByVideo.entries()) {
        const url = currentVideoFiles[filename];
        if (!url) continue;
        jobs.push(
          frameCapture.prefetchThumbnails(url, Array.from(frameIds), null, signal)
        );
      }

      if (jobs.length > 0) {
        groupEl.dataset.prefetched = 'true';
        Promise.all(jobs).finally(() => {
          setupLazyCanvasLoading(targetEl);
        });
      }
    }

    // Lazy load canvas thumbnails when they become visible
    function setupLazyCanvasLoading(targetEl = panel) {
      const canvases = targetEl.querySelectorAll('canvas[data-video-url]');
      if (canvases.length === 0) return;

      const observer = new IntersectionObserver((entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            const canvas = entry.target;
            observer.unobserve(canvas);
            loadCanvasThumbnail(canvas);
          }
        }
      }, { rootMargin: '100px' });

      canvases.forEach(canvas => observer.observe(canvas));
    }

    // Load a single canvas thumbnail
    function loadCanvasThumbnail(canvas) {
      const videoUrl = canvas.dataset.videoUrl;
      const frameId = parseInt(canvas.dataset.frameId, 10);

      if (!videoUrl || isNaN(frameId)) {
        canvas.classList.remove('loading');
        return;
      }

      // Draw at thumbnail size (120x68) - no overlays on thumbnails
      frameCapture.drawThumbnail(canvas, videoUrl, frameId, {
        width: 120,
        height: 68
      });
    }

    function groupBasicScreenFrames(chunks) {
      // Group sequential basic screen frames, keep audio and enhanced screens separate
      const result = [];
      let currentGroup = null;

      for (const chunk of chunks) {
        const isBasicScreen = chunk.type === 'screen' && chunk.basic === true && !chunk.screenshot;

        if (isBasicScreen) {
          // Add to current group or start new one
          if (!currentGroup) {
            currentGroup = {
              type: 'screen-group',
              entries: [],
              startTime: chunk.time,
              endTime: chunk.time
            };
          }
          currentGroup.entries.push(chunk);
          currentGroup.endTime = chunk.time;
        } else {
          // Flush any pending group
          if (currentGroup) {
            result.push(currentGroup);
            currentGroup = null;
          }
          result.push(chunk);
        }
      }

      // Flush final group
      if (currentGroup) {
        result.push(currentGroup);
      }

      return result;
    }

    function findFrameIndex(chunk) {
      // Find this chunk's index in allScreenFrames by matching source_ref
      const ref = chunk.source_ref;
      if (!ref) return -1;
      const raw = ref?.raw || '';
      return allScreenFrames.findIndex(f => {
        const source = f.source_ref;
        if (!source) return false;
        if (ref.frame_id != null) {
          return source.filename === ref.filename && source.frame_id === ref.frame_id
            && (!raw || source.raw === raw);
        }
        // A raw path alone identifies a still image, not a frame in a video.
        return !!raw && source.frame_id == null && source.raw === raw;
      });
    }

    // Get video URL for a chunk
    function getVideoUrlForChunk(chunk) {
      const filename = chunk.source_ref?.filename;
      return filename ? currentVideoFiles[filename] : null;
    }

    function getImageUrlForChunk(chunk) {
      const raw = chunk.source_ref?.raw;
      return raw ? currentImageFiles[raw] : null;
    }

    function renderScreenGroup(group, idx) {
      const count = group.entries.length;
      const timeRange = group.startTime === group.endTime
        ? readerClock(group.startTime)
        : readerSpan(group.startTime, group.endTime);
      const countText = window.JournalI18n.render('journal.window.transcripts.media.frame.count', transcriptCount('frames', count));

      let html = `<div class="tr-group" data-idx="${idx}" role="listitem">`;
      html += `<div class="tr-group-header" role="button" tabindex="0" aria-expanded="false" aria-controls="tr-group-grid-${idx}">`;
      html += `<svg class="tr-group-chevron" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M9 18l6-6-6-6"/></svg>`;
      html += `<span class="tr-group-time">${timeRange}</span>`;
      html += `<span class="tr-group-count">${countText}</span>`;
      html += '</div>';

      // Grid of thumbnails (hidden until expanded)
      html += `<div class="tr-group-grid" id="tr-group-grid-${idx}">`;
      for (const entry of group.entries) {
        const videoUrl = getVideoUrlForChunk(entry);
        const imageUrl = getImageUrlForChunk(entry);
        const frameId = entry.source_ref?.frame_id;
        const analysis = entry.source_ref?.analysis || {};
        const category = analysis.primary || 'unknown';
        const description = analysis.visual_description || category;
        const frameIdx = findFrameIndex(entry);

        if (imageUrl) {
          html += `<div class="tr-group-item" data-clock="${escapeHtml(entry.time || '')}" data-frame-idx="${frameIdx}" title="${escapeHtml(description)}" role="button" tabindex="0">`;
          html += `<img src="${escapeHtml(imageUrl)}" alt="${escapeHtml(description || window.JournalI18n.render('journal.window.transcripts.status.text.screen.image'))}">`;
          html += `<span class="tr-group-item-badge">${escapeHtml(category)}</span>`;
          html += '</div>';
        } else if (videoUrl && frameId) {
          html += `<div class="tr-group-item" data-clock="${escapeHtml(entry.time || '')}" data-frame-idx="${frameIdx}" title="${escapeHtml(description)}" role="button" tabindex="0">`;
          html += `<canvas class="loading" data-video-url="${escapeHtml(videoUrl)}" data-frame-id="${frameId}"></canvas>`;
          html += `<span class="tr-group-item-badge">${escapeHtml(category)}</span>`;
          html += '</div>';
        }
      }
      html += '</div>';

      html += '</div>';
      return html;
    }

    // A screenshot in its moment: the image at its own shape beside its text,
    // or, until its text is searchable, where that stands.
    // A screen entry's text opens with its own time as a heading, which the
    // time column already shows. Drop that one line, so every heading the text
    // itself carries can show.
    function withoutLeadingTimeHeading(markdown) {
      return String(markdown || '').replace(/^\s*#{1,6}[ \t]+\d{1,2}:\d{2}(?::\d{2}(?:\.\d{1,3})?)?[ \t]*(?:\r?\n|$)/, '');
    }

    // Each drawn screenshot label gets its own id: the same entry can be drawn
    // in more than one tab.
    let shotLabelSeq = 0;

    function renderPhotoEntry(chunk, idx) {
      const photo = chunk.photo || null;
      const timeStr = chunk.time || '';
      const imageUrl = getImageUrlForChunk(chunk);
      const frameIdx = findFrameIndex(chunk);
      const label = photoEntryLabel(photo, selectedSegment);
      const caption = photo && typeof photo.caption === 'string' && photo.caption.trim()
        ? photo.caption.trim()
        : '';
      const description = photo
        ? (typeof photo.description === 'string' && photo.description.trim() ? photo.description.trim() : '')
        : (chunk.markdown || '');
      const altText = caption || description || label;
      const size = photo && photo.width && photo.height
        ? ` width="${Number(photo.width)}" height="${Number(photo.height)}"`
        : '';

      shotLabelSeq += 1;
      const labelId = `tr-photo-label-${shotLabelSeq}`;
      let html = `<div class="tr-entry tr-entry-image tr-entry-photo" data-idx="${idx}" data-frame-idx="${frameIdx}" data-type="image" role="listitem">`;
      html += entryTimeHtml(timeStr);
      html += '<div class="tr-entry-content">';
      if (imageUrl) {
        html += `<button type="button" class="tr-entry-shot-open" aria-labelledby="${labelId}">`
          + `<img class="tr-entry-thumb tr-entry-shot" src="${escapeHtml(imageUrl)}" alt="${escapeHtml(altText)}"${size} loading="lazy">`
          + '</button>';
      }
      html += '<div class="tr-entry-desc">';
      html += `<div class="tr-shot-label" id="${labelId}"${imageUrl ? ' aria-hidden="true"' : ''}>${escapeHtml(label)}</div>`;
      if (photo && photo.time_source === 'upload_fallback') {
        html += `<p class="tr-photo-time-note" data-time-source="upload_fallback">${escapeHtml(PHOTO_COPY.uploadFallback)}</p>`;
      }
      if (caption) {
        const captionHtml = escapeHtml(caption).replace(/\n/g, '<br>');
        html += '<div class="tr-photo-caption" data-photo-part="caption">'
          + `<div class="tr-photo-part-label">${escapeHtml(PHOTO_COPY.captionLabel)}</div>`
          + `<p class="tr-photo-caption-text">${captionHtml}</p>`
          + '</div>';
      }
      if (photo) {
        if (photo.description_state === 'described' && description) {
          const descHtml = window.AppServices.renderMarkdown(description) || '';
          const fold = browser && imageUrl;
          const tag = fold ? 'details' : 'div';
          const head = fold ? 'summary' : 'div';
          html += `<${tag} class="tr-photo-description" data-photo-part="description">`
            + `<${head} class="tr-photo-part-label">${escapeHtml(PHOTO_COPY.descriptionLabel)}</${head}>`
            + `<div class="tr-image-text">${descHtml}</div>`
            + `</${tag}>`;
        } else if (photo.description_state === 'pending' && photo.source_kind === photosStreamKind) {
          html += `<div class="tr-shot-final" data-photo-state="pending"><p>${escapeHtml(PHOTO_COPY.pending)}</p></div>`;
        } else if (photo.description_state === 'no_processing') {
          html += `<div class="tr-shot-final" data-photo-state="no_processing"><p>${escapeHtml(PHOTO_COPY.noProcessing)}</p>`
            + `<p class="tr-shot-action"><a href="/app/thinking/">${escapeHtml(PHOTO_COPY.noProcessingAction)}</a></p></div>`;
        } else if (photo.description_state === 'unavailable') {
          html += `<div class="tr-shot-final" data-photo-state="unavailable"><p>${escapeHtml(PHOTO_COPY.unavailable)}</p></div>`;
        }
      } else if (description) {
        const markdown = window.AppServices.renderMarkdown(description) || '';
        if (markdown) {
          html += `<div class="tr-image-text">${markdown}</div>`;
        }
      }
      html += '</div>';
      html += '</div></div>';
      return html;
    }

    function renderScreenshotEntry(chunk, idx) {
      const shot = chunk.screenshot || {};
      const timeStr = chunk.time || '';
      const imageUrl = getImageUrlForChunk(chunk);
      const frameIdx = findFrameIndex(chunk);
      const device = screenshotDevice(selectedSegment && selectedSegment.stream);
      const label = device ? `${SCREENSHOT_COPY.J1} · ${device}` : SCREENSHOT_COPY.J1;
      const searchable = shot.text === 'searchable';
      const description = searchable ? (chunk.source_ref?.analysis?.visual_description || '') : '';
      const alt = description || SCREENSHOT_COPY.J5;
      const size = shot.width && shot.height ? ` width="${Number(shot.width)}" height="${Number(shot.height)}"` : '';

      let html = `<div class="tr-entry tr-entry-screen tr-entry-screenshot" data-idx="${idx}" data-frame-idx="${frameIdx}" data-type="screen" role="listitem">`;
      html += entryTimeHtml(timeStr);
      html += '<div class="tr-entry-content">';
      // A screen reader hears J1 once: the visible label names the button that
      // opens the viewer, and is not read again on its own. With no image the
      // label is read where it stands.
      shotLabelSeq += 1;
      const labelId = `tr-shot-label-${shotLabelSeq}`;
      if (imageUrl) {
        html += `<button type="button" class="tr-entry-shot-open" aria-labelledby="${labelId}">`
          + `<img class="tr-entry-thumb tr-entry-shot" src="${escapeHtml(imageUrl)}" alt="${escapeHtml(alt)}"${size} loading="lazy">`
          + '</button>';
      }
      html += '<div class="tr-entry-desc">';
      html += `<div class="tr-shot-label" id="${labelId}"${imageUrl ? ' aria-hidden="true"' : ''}>${escapeHtml(label)}</div>`;
      if (searchable) {
        let markdown = withoutLeadingTimeHeading(chunk.markdown);
        // A raw screen chunk puts the analysis category before its caption.
        if (chunk.source_ref?.analysis) {
          markdown = markdown.replace(/^\r?\n\*\*Category:\*\* [^\r\n]*(?:\r?\n|$)/, '');
        }
        html += renderScreenChunkMarkdown(markdown);
      } else if (shot.text === 'no_processing') {
        html += `<div class="tr-shot-final"><p>${escapeHtml(SCREENSHOT_COPY.J6)}</p>`
          + `<p class="tr-shot-action"><a href="/app/thinking/">${escapeHtml(SCREENSHOT_COPY.J6_ACTION)}</a></p></div>`;
      } else if (shot.text === 'unreadable') {
        html += `<div class="tr-shot-final"><p>${escapeHtml(SCREENSHOT_COPY.J7)}</p>`
          + `<p class="tr-shot-action"><button type="button" class="tr-analyze-action" data-modality="screen">${escapeHtml(BTN_LABEL_FAILED)}</button></p></div>`;
      } else {
        html += `<p class="tr-shot-waiting">${escapeHtml(SCREENSHOT_COPY.J3)}</p>`;
      }
      html += '</div>';
      html += '</div></div>';
      return html;
    }

    function renderEnhancedScreenEntry(chunk, idx) {
      const timeStr = chunk.time || '';
      const monitor = chunk.source_ref?.monitor || '';
      const videoUrl = getVideoUrlForChunk(chunk);
      const imageUrl = getImageUrlForChunk(chunk);
      const frameId = chunk.source_ref?.frame_id;
      const frameIdx = findFrameIndex(chunk);

      let html = `<div class="tr-entry tr-entry-screen" data-idx="${idx}" data-frame-idx="${frameIdx}" data-type="screen" role="listitem">`;
      html += entryTimeHtml(timeStr);
      html += '<div class="tr-entry-content">';
      html += `<span class="sr-only">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.screen.variant2')} </span>`;

      if (imageUrl) {
        const description = chunk.source_ref?.analysis?.visual_description || window.JournalI18n.render('journal.window.transcripts.media.screen.image');
        html += `<img class="tr-entry-thumb" src="${escapeHtml(imageUrl)}" alt="${escapeHtml(description)}">`;
      } else if (videoUrl && frameId) {
        html += `<canvas class="tr-entry-thumb loading" data-video-url="${escapeHtml(videoUrl)}" data-frame-id="${frameId}"></canvas>`;
      }

      html += '<div class="tr-entry-desc">';
      if (monitor) {
        const monitorPos = getMonitorPosition(monitor);
        if (monitorPos) html += `<span class="tr-entry-badge tr-entry-badge-monitor">${monitorPos}</span>`;
      }
      if (chunk.markdown) {
        const rawMd = timeStr ? withoutLeadingTimeHeading(chunk.markdown) : chunk.markdown;
        html += renderScreenChunkMarkdown(rawMd);
      }
      html += '</div>';

      html += '</div></div>';
      return html;
    }

    // A screen chunk's markdown carries its payload in a fenced ```json block
    // (see core/crates/solstone-core-format/src/content/raw_screen.rs). Rendered
    // as-is, one five-minute block is dozens of full JSON dumps stacked down the
    // pane. Fold every block that actually parses behind a disclosure and leave
    // anything that does not parse exactly as it rendered before.
    const TR_JSON_FENCE = /```json[^\S\r\n]*\r?\n([\s\S]*?)\r?\n?```/g;

    // Only counts we can read straight off the parsed value. Nothing inferred:
    // a shape we do not recognise gets no summary rather than a guessed one.
    function screenJsonSummary(value) {
      if (!value || typeof value !== 'object' || Array.isArray(value)) return '';
      const parts = [];
      [['windows', 'window', 'windows'], ['panes', 'pane', 'panes']].forEach(([key, one, many]) => {
        const list = value[key];
        if (!Array.isArray(list) || list.length === 0) return;
        parts.push(`${list.length} ${list.length === 1 ? one : many}`);
      });
      return parts.join(', ');
    }

    const TR_TRAILING_BOLD_HEADING = /(?:^|\r?\n)\s*\*\*([^*\r\n]+?):\*\*\s*$/;

    function rawJsonLabel(parsed) {
      const summary = screenJsonSummary(parsed);
      return summary
        ? window.JournalI18n.render('journal.window.transcripts.raw.json.summary', [['summary', String(summary)]])
        : window.JournalI18n.render('journal.window.transcripts.status.text.raw.json');
    }

    // A terminal saves the codes that color and move its text along with it.
    const TR_TERMINAL_CODES = /(?:\x1b\]|\x9d)[^\x07\x1b\x9c]*(?:\x07|\x1b\\|\x9c)?|(?:\x1b[PX^_]|[\x90\x98\x9e\x9f])[^\x1b\x9c]*(?:\x1b\\|\x9c)?|(?:\x1b\[|\x9b)[0-?]*[ -/]*[@-~]|\x1b[ -/]*[0-~]|[\x00-\x08\x0b-\x1f\x7f-\x9f]/g;

    function terminalText(content) {
      return String(content || '').replace(TR_TERMINAL_CODES, '')
        .replace(/[^\S\n]+$/gm, '').replace(/^\n+|\n+$/g, '');
    }

    // The payload is one JSON value, whose own line breaks are escaped, so only
    // the closing fence can start a line. The text itself may hold a fence.
    const TR_TERMINAL_PAYLOAD = /```json[^\S\r\n]*\r?\n([\s\S]*?)\r?\n```(?=\s|$)/;

    // One moment of a terminal: its text, and apart from it how it was
    // recorded. Null for anything that doesn't read as one, which then shows as
    // any other screen moment.
    function terminalMoment(chunk) {
      if (chunk.type !== 'screen' || chunk.source_ref?.analysis?.primary !== 'tmux') return null;
      const source = withoutLeadingTimeHeading(chunk.markdown);
      const payload = TR_TERMINAL_PAYLOAD.exec(source);
      if (!payload && !source.includes('```json')) return { about: source.trim(), html: '' };
      let saved = null;
      try {
        saved = JSON.parse(payload[1]);
      } catch {
        return null;
      }
      if (!Array.isArray(saved?.panes)) return null;
      const texts = saved.panes.map(pane => terminalText(pane?.content)).filter(text => text.trim());
      // Anything saved after the payload, such as a note that part of it is
      // missing, stays with the text.
      const after = source.slice(payload.index + payload[0].length).trim();
      return {
        about: source.slice(0, payload.index).replace(TR_TRAILING_BOLD_HEADING, '').trim(),
        label: rawJsonLabel(saved),
        raw: payload[1],
        hasText: texts.length > 0,
        html: texts.map(text => `<pre tabindex="0">${escapeHtml(text)}</pre>`).join('') + (after ? renderScreenChunkMarkdown(after) : ''),
      };
    }

    function renderTerminalDetails(moments) {
      const abouts = new Set([...moments.values()].map(moment => moment.about).filter(Boolean));
      return '<details class="tr-raw-json tr-terminal-details">'
        + `<summary>${window.JournalI18n.renderHtml('journal.window.transcripts.damaged.details.trigger')}</summary>`
        + '<div class="tr-entry-desc">'
        + [...abouts].map(about => window.AppServices.renderMarkdown(about) || '').join('')
        + [...moments].filter(([, moment]) => moment.raw).map(([chunk, moment]) => `<p>${escapeHtml([readerClock(chunk.time), moment.label].filter(Boolean).join(' · '))}</p>`
          + `<pre>${escapeHtml(moment.raw)}</pre>`).join('')
        + '</div></details>';
    }

    function renderRawJsonDisclosure(raw, parsed, heading = '') {
      const base = rawJsonLabel(parsed);
      const label = heading ? `${heading} · ${base}` : base;
      return '<details class="tr-raw-json">'
        + `<summary>${escapeHtml(label)}</summary>`
        + `<pre>${escapeHtml(raw)}</pre>`
        + '</details>';
    }

    function renderScreenChunkMarkdown(text) {
      const source = String(text || '');
      if (!source.includes('```json')) {
        return window.AppServices.renderMarkdown(source) || '';
      }

      let html = '';
      let cursor = 0;
      let match;
      TR_JSON_FENCE.lastIndex = 0;
      while ((match = TR_JSON_FENCE.exec(source)) !== null) {
        let parsed;
        try {
          parsed = JSON.parse(match[1]);
        } catch {
          continue; // not JSON after all, so leave the fence in the markdown run
        }
        let before = source.slice(cursor, match.index);
        let heading = '';
        const headingMatch = TR_TRAILING_BOLD_HEADING.exec(before);
        if (headingMatch) {
          heading = headingMatch[1].trim();
          before = before.slice(0, headingMatch.index);
        }
        html += window.AppServices.renderMarkdown(before) || '';
        const isEmptyObj = parsed && typeof parsed === 'object' && !Array.isArray(parsed) && Object.keys(parsed).length === 0;
        if (!isEmptyObj) {
          html += renderRawJsonDisclosure(match[1], parsed, heading);
        }
        cursor = match.index + match[0].length;
      }
      if (cursor === 0) {
        return window.AppServices.renderMarkdown(source) || '';
      }
      return html + (window.AppServices.renderMarkdown(source.slice(cursor)) || '');
    }

    // The time an entry shows, with the 24-hour one it stands for beside it.
    function entryTimeHtml(time) {
      return `<div class="tr-entry-time" data-clock="${escapeHtml(time || '')}">${escapeHtml(readerClock(time))}</div>`;
    }

    // Entry headings arrive as HH:MM:SS.mmm. Milliseconds are not a time anyone
    // reads, so the heading shows seconds and keeps the exact value in a title
    // for the case where two entries land in the same second.
    const TR_HEADING_CLOCK = /^(\d{2}:\d{2}:\d{2})(\.\d{1,3})?( · .+)?$/;
    const TR_HEADING_SELECTOR = ['.tr-screen-text', '.tr-entry-desc', '.tr-md-content']
      .flatMap(scope => ['h1', 'h2', 'h3', 'h4', 'h5', 'h6'].map(tag => `${scope} ${tag}`))
      .join(', ');

    function trimHeadingMilliseconds(root) {
      root.querySelectorAll(TR_HEADING_SELECTOR).forEach(heading => {
        const text = heading.textContent.trim();
        const match = TR_HEADING_CLOCK.exec(text);
        if (!match) return;
        if (match[2]) heading.setAttribute('title', text);
        heading.dataset.clock = match[1];
        heading.textContent = readerClock(match[1]) + (match[3] || '');
      });
    }

    // A block can hold dozens of entries; open only the first few and put the
    // rest behind one control, so the pane opens at a readable height.
    const TR_ENTRY_VISIBLE_MAX = 8;

    function boundEntryList(targetEl) {
      const list = targetEl.querySelector('.tr-unified');
      if (!list) return;
      const items = Array.from(list.children).filter(item => item.getAttribute('role') === 'listitem');
      // An entry is found again by its time in this tab. Its number moves when
      // the recording is read again.
      const tab = targetEl.closest('.tr-tab-pane')?.getAttribute('aria-labelledby') || '';
      const times = new Map();
      for (const item of items) {
        const time = item.dataset.timestamp || item.dataset.type || '';
        const nth = times.get(time) || 0;
        times.set(time, nth + 1);
        item.dataset.place = `${tab}/${time}/${nth}`;
      }
      const rest = items.slice(TR_ENTRY_VISIBLE_MAX);
      if (rest.length === 0) return;

      rest.forEach(entry => { entry.hidden = true; });
      // X-03: the list label is read aloud, and it counted every entry the pane
      // built while the bound below was hiding all but the first few — so a
      // screen reader was told about entries it could not reach. The label says
      // what is rendered; the button beside it carries the rest.
      const shown = items.length - rest.length;
      list.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.entries.shown', [...transcriptCount('shown', shown), ...transcriptCount('total', items.length)]));

      const more = document.createElement('button');
      more.type = 'button';
      more.className = 'tr-entry-more';
      more.setAttribute('aria-expanded', 'false');
      more.textContent = window.JournalI18n.render('journal.window.transcripts.entries.show.remaining', transcriptCount('remaining', rest.length));
      more.addEventListener('click', () => {
        const expanded = more.getAttribute('aria-expanded') !== 'true';
        rest.forEach(entry => { entry.hidden = !expanded; });
        more.setAttribute('aria-expanded', String(expanded));
        list.setAttribute('aria-label', expanded
          ? window.JournalI18n.render('journal.window.transcripts.entries.quantity', transcriptCount('items', items.length))
          : window.JournalI18n.render('journal.window.transcripts.entries.shown', [...transcriptCount('shown', shown), ...transcriptCount('total', items.length)]));
        more.textContent = expanded
          ? window.JournalI18n.render('journal.window.transcripts.visible.text.show.fewer.entries')
          : window.JournalI18n.render('journal.window.transcripts.entries.show.remaining', transcriptCount('remaining', rest.length));
        if (expanded) collapseLongPreBlocks(targetEl);
        else linkedMessage = null;
      });
      list.insertAdjacentElement('afterend', more);
    }

    // Playback walks every entry, including the ones the bound above is holding
    // back; open the rest rather than highlighting something nobody can see.
    function revealBoundedEntry(targetEl, entry) {
      if (!entry.hidden) return;
      targetEl.querySelector('.tr-entry-more[aria-expanded="false"]')?.click();
    }

    const TR_PRE_COLLAPSE_MAX_HEIGHT = 256; // fallback only, when the computed max-height is not a usable number

    function collapseLongPreBlocks(root) {
      root.querySelectorAll('.tr-entry-desc pre, .tr-screen-text pre').forEach(pre => {
        if (pre.dataset.trPreChecked) return;
        if (!pre.scrollHeight) return; // unmeasurable while the pane is hidden; try again once it is shown
        pre.dataset.trPreChecked = '1';
        const computedMax = parseFloat(getComputedStyle(pre).maxHeight);
        const maxHeight = Number.isFinite(computedMax) ? computedMax : TR_PRE_COLLAPSE_MAX_HEIGHT;
        if (pre.scrollHeight <= maxHeight + 2) return;

        const toggle = document.createElement('button');
        toggle.type = 'button';
        toggle.className = 'tr-pre-toggle';
        toggle.textContent = window.JournalI18n.render('journal.window.transcripts.visible.text.show.full.output');
        toggle.setAttribute('aria-expanded', 'false');
        toggle.addEventListener('click', () => {
          const expanded = pre.classList.toggle('tr-pre-expanded');
          toggle.textContent = expanded ? window.JournalI18n.render('journal.window.transcripts.visible.text.show.less.output') : window.JournalI18n.render('journal.window.transcripts.visible.text.show.full.output');
          toggle.setAttribute('aria-expanded', String(expanded));
        });
        pre.insertAdjacentElement('afterend', toggle);
      });
    }

    // The day's screen frames and screenshots in time order, one segment at a
    // time: the open segment's, then its neighbours' as the viewer reaches them.
    function screenSegmentsInDayOrder() {
      return allSegments
        .filter(seg => (seg.types || []).includes('screen') || (seg.types || []).includes('image'))
        .slice()
        .sort((a, b) => (parseTime(a.start) - parseTime(b.start))
          || String(a.stream).localeCompare(String(b.stream))
          || String(a.key).localeCompare(String(b.key)));
    }

    function viewerFrame(chunk, files, seg) {
      if (chunk && chunk.type === 'glow-frame') {
        return {
          chunk,
          seg,
          image: chunk.glow_frame?.image_url || null,
          video: null,
        };
      }
      const raw = chunk.source_ref?.raw;
      const filename = chunk.source_ref?.filename;
      return {
        chunk,
        seg,
        image: raw ? (files.image_files || {})[raw] || null : null,
        video: filename ? (files.video_files || {})[filename] || null : null,
      };
    }

    function openImageModal(frameIndex, paneFrames = allScreenFrames) {
      if (frameIndex < 0 || frameIndex >= paneFrames.length) return;
      closeOpenImageModal?.();

      currentFrameIndex = frameIndex;
      const triggerElement = document.activeElement;
      const prevOverflow = document.body.style.overflow;
      const openSegment = selectedSegment;
      const viewerRead = new AbortController();
      const frames = paneFrames.map(chunk => viewerFrame(
        chunk,
        { image_files: currentImageFiles, video_files: currentVideoFiles },
        openSegment
      ));
      const isGlowOpen = isGlowSegment(openSegment) || frames.some(frame => frame.chunk?.type === 'glow-frame');
      let index = frameIndex;
      let loadingNeighbour = false;
      let asked = null;
      const exhausted = { '-1': false, '1': false };

      const modal = document.createElement('div');
      modal.className = 'tr-screenshot-modal';
      modal.id = 'trImageModal';
      modal.setAttribute('role', 'dialog');
      modal.setAttribute('aria-modal', 'true');
      modal.setAttribute('aria-label', isGlowOpen
        ? window.JournalI18n.render('journal.window.transcripts.glow.frame.viewer.label')
        : window.JournalI18n.render('journal.window.transcripts.accessible.label.screenshot.viewer'));

      // Where the next segment holding frames sits, from the frames at this end.
      const neighbourPosition = (order, direction) => {
        const edge = direction > 0 ? frames[frames.length - 1].seg : frames[0].seg;
        if (!edge) return -1;
        const at = order.findIndex(seg => seg.key === edge.key && seg.stream === edge.stream);
        if (at >= 0) return at;
        const start = parseTime(edge.start);
        const after = order.findIndex(seg => parseTime(seg.start) > start);
        if (direction > 0) return after < 0 ? order.length - 1 : after - 1;
        return after < 0 ? order.length : after;
      };

      const hasNeighbour = direction => {
        if (isGlowOpen) return false;
        if (exhausted[String(direction)]) return false;
        const order = screenSegmentsInDayOrder();
        const next = neighbourPosition(order, direction) + direction;
        return next >= 0 && next < order.length;
      };

      // Load the frames of the nearest segment that has any, in this direction.
      const extend = async direction => {
        if (isGlowOpen) return false;
        const order = screenSegmentsInDayOrder();
        let position = neighbourPosition(order, direction);
        for (let step = 0; step < 50; step += 1) {
          position += direction;
          if (position < 0 || position >= order.length) break;
          const seg = order[position];
          asked = seg;
          let data;
          try {
            const response = await dayFetch(`/app/transcripts/api/segment/${day}/${seg.stream}/${seg.key}`, { signal: viewerRead.signal });
            if (viewerRead.signal.aborted) return false;
            // Gone from the day: look past it. With no answer nobody knows
            // what is there, so the next press asks again.
            if (response.status === 404) continue;
            if (!response.ok) return false;
            data = await response.json();
            if (viewerRead.signal.aborted) return false;
          } catch (_) {
            return false;
          }
          const found = (data.chunks || [])
            .filter(chunk => chunk.type === 'screen' || chunk.type === 'image')
            .map(chunk => viewerFrame(chunk, data, seg))
            .filter(frame => frame.image || frame.video);
          if (found.length === 0) continue;
          if (direction > 0) {
            frames.push(...found);
          } else {
            frames.unshift(...found);
            index += found.length;
          }
          return true;
        }
        exhausted[String(direction)] = true;
        return false;
      };

      const drawFrame = (canvas, frame) => {
        const f = frame.chunk;
        const frameId = f.source_ref?.frame_id;
        const boxCoords = f.source_ref?.box_2d;
        const participants = f.source_ref?.participants || [];
        const objects = f.source_ref?.objects;

        if (frame.image) {
          frameCapture.drawStill(canvas, frame.image, { objects });
        } else if (frame.video && frameId) {
          // A neighbour's frames were never read here, and the open recording's
          // times go when it is drawn again.
          frameCapture.noteFrameTime(frame.video, frameId, f.source_ref?.offset);
          frameCapture.drawFull(canvas, frame.video, frameId, {
            boxCoords,
            participants,
            objects
          });
        } else {
          canvas.classList.remove('loading');
        }
      };

      const updateModalContent = () => {
        const frame = frames[index];
        const f = frame.chunk;
        const glowFrame = f.type === 'glow-frame' ? (f.glow_frame || null) : null;
        const shot = f.screenshot;
        const photo = f.type === 'image' ? (f.photo || null) : null;
        modal.setAttribute('aria-label', glowFrame
          ? window.JournalI18n.render('journal.window.transcripts.glow.frame.viewer.label')
          : (f.type === 'image' ? PHOTO_COPY.viewerLabel : window.JournalI18n.render('journal.window.transcripts.accessible.label.screenshot.viewer')));
        const monitor = (shot || glowFrame) ? '' : (f.source_ref?.monitor || '');
        const monitorPos = getMonitorPosition(monitor);
        const analysis = f.source_ref?.analysis || {};
        const category = (shot || glowFrame) ? '' : (analysis.primary || '');
        const searchableShot = !shot || shot.text === 'searchable';
        const photoCaption = photo && typeof photo.caption === 'string' && photo.caption.trim() ? photo.caption.trim() : '';
        const description = glowFrame
          ? (glowFrame.state === 'analyzed' && glowFrame.description.trim()
            ? glowFrame.description.trim()
            : glowFrameStateNote(glowFrame.state))
          : f.type === 'image'
            ? (photo ? (photo.description || '') : (f.markdown || ''))
            : (searchableShot ? (analysis.visual_description || '') : '');
        const imageUrl = frame.image;
        const altText = glowFrame
          ? (glowFrame.description.trim() || glowLensLabel(glowFrame.lens))
          : (photoCaption || description || (shot ? SCREENSHOT_COPY.J5 : f.type === 'image' ? PHOTO_COPY.label : window.JournalI18n.render('journal.window.transcripts.media.screen.image')));
        const device = shot ? screenshotDevice(frame.seg && frame.seg.stream) : '';
        const shotLabel = glowFrame
          ? glowLensLabel(glowFrame.lens)
          : shot
            ? (device ? `${SCREENSHOT_COPY.J1} · ${device}` : SCREENSHOT_COPY.J1)
            : (f.type === 'image' ? photoEntryLabel(photo, frame.seg) : '');
        const modalImgCapClass = photo && photo.library_copy ? ' class="tr-modal-img-cap-512"' : '';
        const modalCanvasCapClass = photo && photo.library_copy ? 'loading tr-modal-img-cap-512' : 'loading';
        const hasPrev = index > 0 || hasNeighbour(-1);
        const hasNext = index < frames.length - 1 || hasNeighbour(1);
        const modalFooter = (photoCaption || description)
          ? `<div class="tr-modal-description">${photoCaption ? `<div class="tr-modal-photo-caption"><span class="tr-modal-part-label">${escapeHtml(PHOTO_COPY.captionLabel)}</span> <span class="tr-modal-part-text">${escapeHtml(photoCaption)}</span></div>` : ''}${description ? `<div class="tr-modal-photo-desc">${photo ? `<span class="tr-modal-part-label">${escapeHtml(PHOTO_COPY.descriptionLabel)}</span> ` : ''}<span class="tr-modal-part-text">${escapeHtml(description)}</span></div>` : ''}</div>`
          : '';

        modal.innerHTML = `
          <div class="tr-modal-nav${hasPrev ? '' : ' disabled'}" data-dir="prev" title="${window.JournalI18n.renderHtml('journal.window.transcripts.tooltip.previous.frame.left.arrow')}" role="button" tabindex="${hasPrev ? '0' : '-1'}">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M15 18l-6-6 6-6"/></svg>
          </div>
          <div class="tr-modal-center">
            <div class="tr-modal-header">
              ${shotLabel ? `<span class="tr-modal-badge">${escapeHtml(shotLabel)}</span>` : ''}
              ${f.time && (glowFrame || frame.seg !== openSegment) ? `<span class="tr-modal-badge">${escapeHtml(readerClock(f.time))}</span>` : ''}
              ${monitorPos ? `<span class="tr-modal-badge tr-modal-badge-monitor">${monitorPos}</span>` : ''}
              ${category ? `<span class="tr-modal-badge tr-modal-badge-category">${escapeHtml(category)}</span>` : ''}
              <button class="tr-modal-close" title="${window.JournalI18n.renderHtml('journal.window.transcripts.tooltip.close.esc')}" aria-label="${window.JournalI18n.renderHtml('journal.window.transcripts.accessible.name.close')}">&times;</button>
            </div>
            <div class="tr-modal-img-wrap">
              ${imageUrl && !f.source_ref?.objects?.items?.length
                ? `<img id="trModalImage"${modalImgCapClass} src="${escapeHtml(imageUrl)}" alt="${escapeHtml(altText)}">`
                : `<canvas id="trModalCanvas" class="${modalCanvasCapClass}" role="img" aria-label="${escapeHtml(altText)}"></canvas>`}
            </div>
            ${modalFooter}
          </div>
          <div class="tr-modal-nav${hasNext ? '' : ' disabled'}" data-dir="next" title="${window.JournalI18n.renderHtml('journal.window.transcripts.tooltip.next.frame.right.arrow')}" role="button" tabindex="${hasNext ? '0' : '-1'}">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M9 18l6-6-6-6"/></svg>
          </div>
        `;

        // Draw video frames, and stills that carry object boxes, to the modal canvas.
        // Other still images are loaded directly.
        const canvas = modal.querySelector('#trModalCanvas');
        if (canvas) {
          drawFrame(canvas, frame);
        }
      };

      const navigateFrame = async (delta) => {
        if (loadingNeighbour) return;
        let newIndex = index + delta;
        if (newIndex < 0 || newIndex >= frames.length) {
          loadingNeighbour = true;
          const grew = await extend(delta);
          loadingNeighbour = false;
          asked = null;
          if (!document.contains(modal)) return;
          if (!grew) {
            updateModalContent();
            modal.querySelector('.tr-modal-close')?.focus();
            return;
          }
          newIndex = index + delta;
        }
        if (newIndex >= 0 && newIndex < frames.length) {
          index = newIndex;
          currentFrameIndex = frames[index].seg === openSegment ? paneFrames.indexOf(frames[index].chunk) : -1;
          updateModalContent();
          modal.querySelector('.tr-modal-close')?.focus();
        }
      };

      let stopKeys = () => {};
      const closeModal = () => {
        viewerRead.abort();
        if (closeOpenImageModal === closeModal) {
          closeOpenImageModal = null;
          viewerSegments = null;
        }
        modal.remove();
        stopKeys();
        document.body.style.overflow = prevOverflow;
        if (triggerElement && document.contains(triggerElement)) triggerElement.focus();
        currentFrameIndex = -1;
        settleDay();
      };

      // The viewer is modal, so a key goes to it alone: nothing under it, such
      // as the day's arrow keys, acts while it is open.
      const handleKeys = (e) => {
        e.stopPropagation();
        const nav = (e.key === 'Enter' || e.key === ' ') && document.activeElement?.closest?.('.tr-modal-nav:not(.disabled)');
        if (nav && modal.contains(nav)) {
          e.preventDefault();
          navigateFrame(nav.dataset.dir === 'prev' ? -1 : 1);
        } else if (e.key === 'Escape') closeModal();
        else if (e.key === 'ArrowLeft') { e.preventDefault(); navigateFrame(-1); }
        else if (e.key === 'ArrowRight') { e.preventDefault(); navigateFrame(1); }
        else if (e.key === 'Tab') {
          const focusable = [...modal.querySelectorAll('button:not([disabled]), [tabindex="0"]')];
          if (focusable.length === 0) return;
          const currentIndex = focusable.indexOf(document.activeElement);
          if (e.shiftKey) {
            e.preventDefault();
            focusable[currentIndex <= 0 ? focusable.length - 1 : currentIndex - 1].focus();
          } else {
            e.preventDefault();
            focusable[currentIndex >= focusable.length - 1 ? 0 : currentIndex + 1].focus();
          }
        }
      };

      // Event delegation for modal clicks
      modal.addEventListener('click', (e) => {
        const target = e.target.closest('.tr-modal-close, .tr-modal-nav:not(.disabled)');
        if (target) {
          if (target.classList.contains('tr-modal-close')) closeModal();
          else if (target.classList.contains('tr-modal-nav')) {
            navigateFrame(target.dataset.dir === 'prev' ? -1 : 1);
          }
        } else if (e.target === modal || e.target.classList.contains('tr-modal-img-wrap')) {
          closeModal();
        }
      });

      document.body.style.overflow = 'hidden';
      document.body.appendChild(modal);
      closeOpenImageModal = closeModal;
      viewerSegments = () => [...frames.map(frame => frame.seg), asked];
      updateModalContent();
      modal.querySelector('.tr-modal-close')?.focus();
      stopKeys = ctx.on(document, 'keydown', handleKeys, true);
    }

    function updateZoom() {
      zoom.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.timeline.detail.range', [['start_time', clockLabel(range.start)], ['end_time', clockLabel(range.end)]]));
      zoomHeight = zoom.clientHeight - ZOOM_PADDING;
      const rangeLen = range.end - range.start;
      if (rangeLen > 0) {
        zoomPpm = zoomHeight / rangeLen;
        buildZoomGrid();
        buildZoomSegments();
      }
    }

    // Rail content is inset below the header and keeps a compact bottom
    // gutter; the zoom rail also reserves the band naming its stream columns.
    const RAIL_BOTTOM = 12;          // the rails' `bottom: 12px` insets
    const ZOOM_STREAMS_HEIGHT = 48;  // must equal .tr-zoom-streams' height
    const DAY_PADDING = HEADER_HEIGHT + RAIL_BOTTOM;
    const ZOOM_PADDING = HEADER_HEIGHT + ZOOM_STREAMS_HEIGHT + RAIL_BOTTOM;

    function listWithAnd(items) {
      if (items.length < 2) return items.join('');
      return window.JournalI18n.render('journal.window.map.list.conjunction', [
        ['leading', window.JournalI18n.list(items.slice(0, -1))], ['last', items[items.length - 1]],
      ]);
    }

    // One quiet line when part of the day was recorded on another clock, so
    // the grid's times (each on its own recording's clock) read right.
    function dayZonesText(zones) {
      if (!zones || !Array.isArray(zones.zones) || zones.zones.length === 0) return '';
      const places = zones.zones.filter(zone => zone.place).map(zone => zone.label);
      const offsets = zones.zones.filter(zone => !zone.place).map(zone => zone.label);
      const named = places.length
        ? [window.JournalI18n.render('journal.window.chrome.zone.time', [['label', listWithAnd(places)]])]
        : [];
      const text = listWithAnd(named.concat(offsets));
      if (!text) return '';
      const id = zones.all ? 'journal.window.chrome.day.zones.all' : 'journal.window.chrome.day.zones.part';
      return window.JournalI18n.render(id, [['zones', text]]);
    }

    function renderDayZones(zones) {
      const el = document.getElementById('trDayZones');
      if (!el) return;
      const text = dayZonesText(zones);
      el.textContent = text;
      el.hidden = !text;
    }

    // Under the day's bar, only while some of its recordings wait for their
    // language.
    function renderDayWaitingSpeech(waiting) {
      const el = document.getElementById('trDayWaitingSpeech');
      if (!el) return;
      const count = Number(waiting?.entries) || 0;
      el.replaceChildren();
      if (count) {
        renderI18nMarkupInto(el, 'journal.window.day.speech.waits', [['count', count]],
          { fixed: { language: makeLangSpan(waiting.tag, waiting.language) } });
      }
      el.hidden = !count;
    }

    function journalToday() {
      if (window.JournalClock) return window.JournalClock.today();
      const now = new Date();
      return String(now.getFullYear()) +
        String(now.getMonth() + 1).padStart(2, '0') +
        String(now.getDate()).padStart(2, '0');
    }

    function resolveRangeModalityState(modality, rg, segments) {
      const rgStart = parseTime(rg.start);
      const rgEnd = parseTime(rg.end);
      const streamSet = Array.isArray(rg.streams) && rg.streams.length ? new Set(rg.streams) : null;
      const matched = (segments || []).filter(seg => {
        if (!(seg.types || []).includes(modality)) return false;
        if (streamSet && !streamSet.has(seg.stream)) return false;
        const sStart = parseTime(seg.start);
        const sEnd = parseTime(seg.end);
        return sStart < rgEnd && sEnd > rgStart || (sStart === sEnd && sStart >= rgStart && sStart <= rgEnd);
      });
      if (!matched.length) return { state: rg.state || 'analyzed', reason: '' };
      const pick = (target) => matched.find(seg => seg.data_state?.[modality] === target);
      for (const candidate of ['analyzing', 'failed_final', 'failed', 'pending', 'waiting_for_language']) {
        const hit = pick(candidate);
        if (hit) return { state: candidate, reason: modalityReasonCode(hit, modality) };
      }
      if (pick('analyzed')) return { state: 'analyzed', reason: '' };
      for (const candidate of ['empty', 'purged']) {
        const hit = pick(candidate);
        if (hit) return { state: candidate, reason: modalityReasonCode(hit, modality) };
      }
      return { state: rg.state || 'analyzed', reason: '' };
    }

    // The day rail's blocks: audio and screen as the journal merged them, then
    // each import, written message, page visit, desktop activity and photo.
    // Each block says what it is, so the day switch can draw what it leaves
    // out faintly. A range of audio is spoken words.
    function drawDayIndicators(ranges, segments) {
      segmentsLane.innerHTML = '';
      const kindOf = (el, kind) => { el.dataset.showKind = kind; };
      (ranges.audio || []).forEach(rg => {
        const resolved = resolveRangeModalityState('audio', rg, segments);
        kindOf(addSegmentIndicator('audio', parseTime(rg.start), parseTime(rg.end), 0, rg.streams, resolved.state, rg.think, null, resolved.reason), 'transcripts');
      });
      (ranges.screen || []).forEach(rg => {
        const resolved = resolveRangeModalityState('screen', rg, segments);
        kindOf(addSegmentIndicator('screen', parseTime(rg.start), parseTime(rg.end), 1, rg.streams, resolved.state, rg.think, null, resolved.reason), 'other');
      });
      [...markdownOnlySegments(segments), ...writtenSegments(segments)].forEach(seg => {
        kindOf(addSegmentIndicator('markdown', parseTime(seg.start), parseTime(seg.end), 0, [seg.stream], 'analyzed', seg.think, seg), showKind(seg));
      });
      browserOnlySegments(segments).forEach(seg => {
        kindOf(addSegmentIndicator('browser', parseTime(seg.start), parseTime(seg.end), 1, [seg.stream], 'analyzed', seg.think, seg), 'other');
      });
      desktopActivityOnlySegments(segments).forEach(seg => {
        kindOf(addSegmentIndicator('desktop_activity', parseTime(seg.start), parseTime(seg.end), 1, [seg.stream], 'analyzed', seg.think, seg), 'other');
      });
      imageOnlySegments(segments).forEach(seg => {
        const state = seg.data_state?.image || 'analyzed';
        kindOf(addSegmentIndicator('image', parseTime(seg.start), parseTime(seg.end), 1, [seg.stream], state, seg.think, seg, modalityReasonCode(seg, 'image')), 'other');
      });
      segments.filter(seg => seg.transaction_timing).forEach(seg => {
        const el = addSegmentIndicator('markdown', parseTime(seg.start), parseTime(seg.end), 0, [seg.stream], seg.data_state.transaction, seg.think, seg);
        el.title = datedImportLabel(importItemLabel(seg) || humanizeStreamName(seg.stream), importItemWhen(seg));
        el.setAttribute('aria-label', el.title);
        kindOf(el, showKind(seg));
      });
      glowOnlySegments(segments).forEach(seg => {
        const state = seg.data_state?.glow || 'analyzed';
        const reason = modalityReasonCode(seg, 'glow');
        kindOf(addSegmentIndicator('glow', parseTime(seg.start), parseTime(seg.end), 0, [seg.stream], state, seg.think, seg, reason), 'transcripts');
      });
      layoutOverlappingDaySegments();
    }

    // Separate segments whose rendered boxes or 14px ::after click targets
    // overlap inside the same day-rail column into side-by-side sub-lanes so
    // no segment blocks clicks on another.
    function layoutOverlappingDaySegments() {
      const MIN_HIT_PX = 14;
      for (const colClass of ['tr-seg-col-0', 'tr-seg-col-1']) {
        const nodes = Array.from(segmentsLane.querySelectorAll('.' + colClass));
        if (nodes.length < 2) continue;
        const items = nodes.map((el, order) => {
          const top = parseFloat(el.style.top) || 0;
          const height = parseFloat(el.style.height) || 2;
          const mid = top + height / 2;
          const half = Math.max(height, MIN_HIT_PX) / 2;
          return { el, order, hitStart: mid - half, hitEnd: mid + half };
        }).sort((a, b) => a.hitStart - b.hitStart || a.hitEnd - b.hitEnd || a.order - b.order);

        let cluster = [];
        let clusterEnd = -Infinity;
        const flush = () => {
          if (cluster.length < 2) { cluster = []; return; }
          const laneEnds = [];
          const assigned = [];
          for (const item of cluster) {
            let lane = laneEnds.findIndex(end => end <= item.hitStart);
            if (lane === -1) {
              lane = laneEnds.length;
              laneEnds.push(item.hitEnd);
            } else {
              laneEnds[lane] = item.hitEnd;
            }
            assigned.push({ el: item.el, lane });
          }
          const lanes = laneEnds.length;
          if (lanes > 1) {
            for (const { el, lane } of assigned) {
              el.dataset.segLanes = String(lanes);
              if (typeof el.style?.setProperty === 'function') {
                el.style.setProperty('--seg-lanes', String(lanes));
                el.style.setProperty('--seg-lane', String(lane));
              } else if (el.style) {
                el.style['--seg-lanes'] = String(lanes);
                el.style['--seg-lane'] = String(lane);
              }
            }
          }
          cluster = [];
        };

        for (const item of items) {
          if (cluster.length && item.hitStart >= clusterEnd) {
            flush();
            clusterEnd = -Infinity;
          }
          cluster.push(item);
          if (item.hitEnd > clusterEnd) clusterEnd = item.hitEnd;
        }
        flush();
      }
    }

    // The key above the rails names only the kinds this day draws, on either
    // rail.
    function renderLegend() {
      const legend = document.getElementById('trLegend');
      if (!legend) return;
      const drawn = new Set(allSegments.filter(seg => !isDateOnlyImport(seg))
        .map(seg => isBlueskyStream(seg.stream) ? 'social' : pillKind(seg)));
      for (const kind of ['audio', 'screen', 'browser', 'image', 'social', 'glow']) {
        if (segmentsLane.querySelector('.tr-seg-' + kind)) drawn.add(kind);
      }
      if (segmentsLane.querySelector('.tr-seg-failed') || zoomSegments.querySelector('.tr-seg-failed')) drawn.add('failed');
      if (Array.from(segmentsLane.querySelectorAll('.tr-seg-markdown')).some(el => !el.classList.contains('tr-seg-social'))) drawn.add('markdown');
      for (const kind of ['sleep', 'workout']) {
        if (bodyEventsLane.querySelector('.tr-body-event-' + kind)) drawn.add(kind);
      }
      legend.querySelectorAll('[data-legend-kind]').forEach(item => {
        item.hidden = !drawn.has(item.dataset.legendKind);
      });
      renderSocialFilter();
    }

    function renderSocialFilter() {
      const bar = document.getElementById('trSocialFilter');
      if (!bar) return;
      const hasSocial = allSegments.some(isSocialSegment);
      bar.hidden = !hasSocial;
      if (!hasSocial) {
        socialDayFilter = 'all';
      }
      if (!bar.dataset.wired) {
        bar.dataset.wired = 'true';
        bar.querySelectorAll('[data-social-filter]').forEach(btn => {
          btn.addEventListener('click', () => {
            const next = btn.dataset.socialFilter || 'all';
            if (next === socialDayFilter) return;
            socialDayFilter = next;
            bar.querySelectorAll('[data-social-filter]').forEach(b => {
              b.setAttribute('aria-pressed', String((b.dataset.socialFilter || 'all') === socialDayFilter));
            });
            buildZoomSegments();
          });
        });
      }
      bar.querySelectorAll('[data-social-filter]').forEach(btn => {
        btn.setAttribute('aria-pressed', String((btn.dataset.socialFilter || 'all') === socialDayFilter));
      });
    }

    // The newest thing a device captured today. Imports, written messages and
    // what an agent wrote are not a device capturing.
    const CAPTURED_TYPES = ['audio', 'screen', 'browser', 'desktop_activity', 'image', 'glow'];
    function latestCapture(segments) {
      let latest = null;
      for (const seg of segments) {
        if (seg.item || isDateOnlyImport(seg) || isWrittenOrUnplaced(seg)) continue;
        if (!(seg.types || []).some(type => CAPTURED_TYPES.includes(type))) continue;
        if (window.JournalFormat.streamSays(seg.stream).imported) continue;
        const end = parseTime(seg.end);
        if (!latest || end > parseTime(latest.end) || (end === parseTime(latest.end) && seg.key > latest.key)) latest = seg;
      }
      return latest;
    }

    // On today, one quiet line by the heading: which device last added
    // something, and when. It states a fact; whether capture is healthy is the
    // status icon's to say. Nothing captured today, nothing said.
    function renderLatest() {
      const line = document.getElementById('trDayLatest');
      if (!line) return;
      const latest = day === journalToday() ? latestCapture(allSegments) : null;
      line.hidden = !latest;
      if (!latest) {
        line.textContent = '';
        line.removeAttribute('title');
        return;
      }
      line.textContent = window.JournalI18n.render('journal.window.transcripts.day.latest', [
        ['device', humanizeStreamName(latest.stream)],
        ['time', clockLabel(parseTime(latest.end))],
      ]);
      line.title = latest.stream;
    }

    // What a read of the day drew from, to tell a changed day from the same one.
    function dayShape(data) {
      return JSON.stringify([data.revision, data.photo_groups || [], data.audio || [], data.screen || [], data.segments || []]);
    }

    // The owner is in the middle of something a redraw would disturb.
    function ownerMidAction() {
      return Boolean(drag) || (segPick.on && !browser) || deleteSegmentModal.style.display !== 'none'
        || Boolean(document.getElementById('trImageModal')) || document.activeElement === segmentPicker
        || Boolean(browser && (browser.busy() || bodyPanel.classList.contains('visible')));
    }

    // A redraw replaces the rails' blocks. The one holding the focus is found
    // again by what it stands for, so the focus stays where the owner left it.
    function railFocus() {
      const el = document.activeElement;
      if (!el) return null;
      if (el.parentElement === zoomSegments) {
        const members = pillMembers.get(el);
        return {
          lane: zoomSegments,
          key: el.dataset.key,
          keys: members ? members.map(m => m.key) : [el.dataset.key],
          stream: el.dataset.stream,
        };
      }
      if (el.parentElement === segmentsLane) return { lane: segmentsLane, start: el.dataset.startMinute, col: el.classList.contains('tr-seg-col-1') };
      return null;
    }

    function restoreRailFocus(focused) {
      if (!focused) return;
      const match = [...focused.lane.children].find(el => (focused.lane === zoomSegments
        ? el.dataset.stream === focused.stream
          && (focused.keys || [focused.key]).some(key => pillMatchesSegment(el, key, focused.stream))
        : el.dataset.startMinute === focused.start && el.classList.contains('tr-seg-col-1') === focused.col));
      if (match) match.focus({ preventScroll: true });
    }

    function redrawDetail() {
      const focused = railFocus();
      buildZoomSegments();
      dimLeftOut();
      restoreRailFocus(focused);
    }

    // Today, while the page is open and in view, the day is read again on the
    // now line's tick, so what arrives shows without a reload. Only the rails,
    // the key and the latest line are redrawn: the range, the open segment
    // and the reading pane stay as the owner left them. A tick is skipped
    // while the owner is mid-action.
    const dayURL = (on = day) => dayAddress(ctx.route.view, on);
    function readTodayAgain() {
      if (refused || document.hidden || todayRead || dayLoad !== 'ready' || day !== journalToday() || (!browser && ownerMidAction())) return;
      readDayAgain();
    }

    // Only the newest read is drawn, so one that began before a delete cannot
    // put back what the delete took. `own` follows a change made on this page.
    let dayAsked = 0;
    function readDayAgain(own = false, failed = null) {
      const epoch = dayEpoch;
      const asked = ++dayAsked;
      const newest = () => epoch === dayEpoch && asked === dayAsked;
      todayRead = dayFetch(dayURL())
        .then(r => {
          if (!r.ok) throw new Error(`day read answered ${r.status}`);
          return r.json();
        })
        .then(data => { if (newest()) takeDayAgain(data, own); })
        .catch(err => {
          if (!newest() || err?.name === 'AbortError') return;
          console.warn('transcripts: reading the day again did not complete:', err);
          failed?.();
        })
        .finally(() => { if (newest()) todayRead = null; });
    }

    // Memories draws the whole day again, so a change waits until the owner is
    // done. It never waits when what they have open is gone or has changed, or
    // when any picture is gone: one made private leaves the screen at once.
    let dayWaits = false;
    function takeDayAgain(data, own) {
      const held = ownerMidAction() && !(browser && (own || openEntryChanged(data)));
      dayWaits = Boolean(browser) && held && dayShape(data) !== drawnDayShape;
      if (!held) applyTodayAgain(data);
    }

    function openEntryChanged(data) {
      const pictured = new Set(data.segments.filter(seg => seg.visual).map(segmentChoiceId));
      if (allSegments.some(seg => seg.visual && !pictured.has(segmentChoiceId(seg)))) return true;
      return [selectedSegment, ...(viewerSegments?.() || [])].filter(Boolean).some(seg => {
        const row = data.segments.find(other => sameSegmentId(other, seg));
        return !row || (!seg.locationRow && JSON.stringify(row) !== JSON.stringify(seg));
      });
    }

    // The owner is done with what a changed day was waiting for.
    function settleDay() {
      if (!dayWaits || dayLoad !== 'ready' || ownerMidAction()) return;
      dayWaits = false;
      readDayAgain();
    }

    function listedImports(segments) {
      return segments.filter(seg => seg.item || isWrittenOrUnplaced(seg)).map(segmentChoiceId).join('\n');
    }

    function applyTodayAgain(data) {
      const shape = dayShape(data);
      if (shape === drawnDayShape) return;
      drawnDayShape = shape;
      if (browser) {
        // The viewer can be displaying a neighbour of the selected entry.
        closeOpenImageModal?.();
        useBrowserInventory(data);
        renderDayZones(data.zones);
        renderDayWaitingSpeech(data.waiting_speech);
        renderLatest();
        // A recording can remain while a private photo or another part of it
        // disappears. Retire the old reader before opening the live record.
        const replacement = selectedSegment && data.segments.find(seg => sameSegmentId(seg, selectedSegment));
        const changed = replacement && !selectedSegment.locationRow && JSON.stringify(replacement) !== JSON.stringify(selectedSegment);
        if (changed) {
          currentSegmentAbort?.abort();
          resetSegmentSelection();
        }
        browser.sync('refresh');
        updateMomentBar();
        if (changed) {
          if (replacement.location_only) selectLocationSegment(replacement, false);
          else selectSegment(replacement, false);
          ctx.history.replace(segmentLocation(replacement, defaultTabForSegment(replacement)));
        }
        return;
      }
      const before = new Map(allSegments.map(seg => [segmentChoiceId(seg), seg]));
      const importsBefore = listedImports(allSegments);
      const hadNone = allSegments.length === 0;
      const switchBefore = dayShowsSwitch();
      // A segment that has not changed keeps its object.
      allSegments = (data.segments || []).map(seg => {
        const old = before.get(segmentChoiceId(seg));
        return old && JSON.stringify(old) === JSON.stringify(seg) ? old : seg;
      });
      renderDayZones(data.zones);

      // The day rail only widens: what was in view stays in view.
      const bounds = computeTimelineBounds(data);
      if (bounds.start < timelineStart || bounds.end > timelineEnd) {
        timelineStart = Math.min(timelineStart, bounds.start);
        timelineEnd = Math.max(timelineEnd, bounds.end);
        timeline.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.timeline.day.range', [['start_time', clockLabel(timelineStart)], ['end_time', clockLabel(timelineEnd)]]));
        ppm = height / (timelineEnd - timelineStart);
        buildGrid();
        renderTimeline();
        renderBodyEvents(dayBodyWindow);
        if (updateNowPosition) updateNowPosition();
      }

      const focused = railFocus();
      renderDayWaitingSpeech(data.waiting_speech);
      drawDayIndicators(data, allSegments);
      buildZoomSegments();
      dimLeftOut();
      restoreRailFocus(focused);
      if (!selectedSegment && hadNone && allSegments.length) panel.innerHTML = dayInvitationHtml;
      if (switchBefore !== dayShowsSwitch()) applyShow();
      else if (!selectedSegment && (hadNone || listedImports(allSegments) !== importsBefore)) refreshUnselectedLocation(null, true);
      syncStretchButton();
      renderLegend();
      renderLatest();

      browser?.sync('refresh');
      // A device first met since the page loaded has its label read once.
      const unread = [...new Set(allSegments.map(seg => seg.stream))].filter(stream => window.JournalFormat.needsStreamLabel(stream));
      if (!unread.length) return;
      const asked = dayEpoch;
      Promise.all(unread.map(stream => window.JournalFormat.noteLiveStream(stream))).then(() => {
        if (asked !== dayEpoch || ownerMidAction()) return;
        redrawDetail();
        renderLatest();
      });
    }

    let browserRevision, browserGroups = [];
    function useBrowserInventory(data) {
      browserRevision = data.revision;
      browserGroups = data.photo_groups || [];
      allSegments = data.segments.filter(seg => !seg.location_only);
      locationSegments = data.segments.filter(seg => seg.location_only);
      locationLoad = 'ready';
    }

    function nowMinute() {
      if (!window.JournalClock) {
        const now = new Date();
        return now.getHours() * 60 + now.getMinutes();
      }
      const parts = window.JournalClock.parts(window.JournalClock.now());
      return parseInt(parts.hour, 10) * 60 + parseInt(parts.minute, 10);
    }

    // Load combined transcript data. A day step has read its day already.
    function loadDayData(given = null) {
      const epoch = dayEpoch;
      trashLink = null;
      dayLoad = 'pending';
      if (browser) {
        dayAsked++;
        todayRead = null;
        dayWaits = false;
      }
      browser?.sync('pending');
      syncStretchButton();
      if (!selectedSegment) {
        panel.innerHTML = window.SurfaceState.loading({ text: window.JournalI18n.render('journal.window.transcripts.text.loading.this.day'), busy: false });
      }
      (given ? Promise.resolve(given) : dayFetch(dayURL())
      .then(async r => {
        if (!r.ok) {
          let payload = {};
          try {
            payload = await r.json();
          } catch (_) {
            payload = {};
          }
          throw new window.ApiError({
            status: r.status,
            statusText: r.statusText,
            serverMessage: payload.error || window.JournalI18n.render('journal.window.transcripts.day.load.error.status', [['status', String(r.status)]]),
            url: r.url,
            reasonCode: payload.reason_code,
            rawDetail: payload.detail,
          });
        }
        return r.json();
      }))
      .then(data => {
        if (epoch !== dayEpoch) return;
        // Apply dynamic timeline bounds from ranges
        renderDayZones(data.zones);
        renderDayWaitingSpeech(data.waiting_speech);
        const bounds = computeTimelineBounds(data);
        timelineStart = bounds.start;
        timelineEnd = bounds.end;
        timeline.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.timeline.day.range', [['start_time', clockLabel(timelineStart)], ['end_time', clockLabel(timelineEnd)]]));

        // Recalculate pixels-per-minute with new bounds
        height = timeline.clientHeight - DAY_PADDING;
        ppm = height / (timelineEnd - timelineStart);

        // Set initial selection range within bounds
        // Center on current time if viewing today, otherwise midpoint
        const todayStr = journalToday();
        const nowMin = nowMinute();
        let center;
        if (day === todayStr) {
          center = Math.max(timelineStart, Math.min(timelineEnd, nowMin));
        } else {
          center = (timelineStart + timelineEnd) / 2;
        }
        range = { start: snap(center - DEFAULT_LEN / 2), end: snap(center + DEFAULT_LEN / 2) };
        if (range.start < timelineStart) {
          range = { start: timelineStart, end: timelineStart + DEFAULT_LEN };
        }
        if (range.end > timelineEnd) {
          range = { start: timelineEnd - DEFAULT_LEN, end: timelineEnd };
        }
        const daySegs = data.segments || [];
        if (day !== todayStr && daySegs.length > 0) {
          const hasInRange = daySegs.some(seg => {
            const s = parseTime(seg.start);
            const e = parseTime(seg.end);
            return s === e ? (s >= range.start && s < range.end) : (e > range.start && s < range.end);
          });
          if (!hasInRange) {
            const firstMin = parseTime(daySegs[0].start);
            let start = snap(firstMin - DEFAULT_LEN / 2);
            if (start < timelineStart) start = timelineStart;
            if (start + DEFAULT_LEN > timelineEnd) start = Math.max(timelineStart, timelineEnd - DEFAULT_LEN);
            range = { start, end: start + DEFAULT_LEN };
          }
        }

        // Build the grid and render timeline
        if (!browser) {
          buildGrid();
          renderTimeline();
          drawDayIndicators(data, data.segments || []);
        }
        drawnDayShape = dayShape(data);
        fetchDayBodyWindow()
          .then(payload => {
            dayBodyWindow = payload;
            browser?.sync('body');
            if (!browser) {
              renderBodyEvents(dayBodyWindow);
              renderLegend();
            }
          })
          .catch(() => {
            dayBodyWindow = null;
            renderBodyEvents(null);
            renderLegend();
          });

        // Now-marker for today. A reload of the day replaces the one it had.
        nowTimer?.();
        nowTimer = null;
        updateNowPosition = null;
        timeline.querySelectorAll('.tr-now-marker').forEach(old => old.remove());
        if (day === todayStr) {
          const marker = document.createElement('div');
          marker.className = 'tr-now-marker';
          marker.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.accessible.label.current.time'));
          const lbl = document.createElement('span');
          lbl.className = 'tr-now-label';
          lbl.textContent = window.JournalI18n.render('journal.window.transcripts.visible.text.now');
          marker.appendChild(lbl);
          timeline.appendChild(marker);

          updateNowPosition = function() {
            const currentNowMin = nowMinute();
            if (currentNowMin < timelineStart || currentNowMin > timelineEnd) {
              marker.style.display = 'none';
            } else {
              marker.style.display = '';
              marker.style.top = (HEADER_HEIGHT + y(currentNowMin)) + 'px';
            }
          };
          updateNowPosition();
          // The same tick reads today again. It rests while the page is out of
          // view or cut off, and comes once when the page returns.
          nowTimer = ctx.visibleInterval(() => {
            updateNowPosition();
            browser?.placeNow();
            renderLatest();
            readTodayAgain();
          }, 60000);
        }

        // Store segments and update zoom
        if (browser) useBrowserInventory(data);
        else allSegments = data.segments || [];
        dayLoad = 'ready';
        syncStretchButton();
        if (allSegments.length && !selectedSegment) {
          panel.innerHTML = dayInvitationHtml;
        }
        if (!browser) {
          updateZoom();
          applyShow();
          renderLegend();
        }
        renderLatest();
        reportTranscriptsReady(allSegments.length || (browser && locationSegments.length) ? 'content' : 'empty');
        refreshUnselectedLocation(null);

        putPicksBack();
        browser?.sync('ready');
        // Check for hash fragment to auto-select segment
        const { segKey, tab: tabIdFromHash, moment } = hashLocation();
        if (segKey) {
          const seg = linkedSegment(segKey);
          if (seg) {
            linkMoment(seg, moment);
            linkedMessage = moment ? null : 'new';
            // selectSegment recenters the detail zoom range when needed.
            selectSegment(seg, false, tabIdFromHash);
          } else {
            restoreLocationLink();
          }
        }
      })
      .catch(err => {
        if (epoch !== dayEpoch) return;
        console.error('transcripts: day data load did not complete:', err);
        dayLoad = 'error';
        browser?.sync('error');
        syncStretchButton();
        zoomSegments.innerHTML = '';
        renderStreamHeads([]);
        segmentPicker.innerHTML = `<option value="">${window.JournalI18n.renderHtml('journal.window.transcripts.option.label.choose.a.segment')}</option>`;
        segmentPicker.disabled = true;
        panel.innerHTML = window.SurfaceState.error({
          heading: browser ? window.JournalI18n.render('journal.window.transcripts.browse.dayerror')
            : window.JournalI18n.render('journal.window.transcripts.owner.heading.transcripts.couldn.t.be.loaded'),
          desc: window.CONVEY_COPY?.RELOAD_HINT || window.JournalI18n.render('journal.window.transcripts.owner.desc.reload.to.try.again'),
          retry: true,
          retryLabel: window.CONVEY_COPY?.ACTION_TRY_AGAIN || window.JournalI18n.render('journal.window.transcripts.day.load.retry'),
          serverMessage: err.serverMessage,
          detail: err,
        });
        const retry = panel.querySelector('.surface-state-retry');
        if (retry) retry.addEventListener('click', () => loadDayData());
        reportTranscriptsReady('error');
        refreshUnselectedLocation(null);
      });
    }

    // The place the journal worked out for a location entry, and only the kind
    // of entry when it has no name to give.
    function locationName(seg) {
      return seg.place || window.JournalI18n.render('journal.window.transcripts.kind.location');
    }

    function locationAddonHtml() {
      if (locationLoad === 'error') {
        return `<p data-location-notice="true">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.location.for.this.day.couldn.t')}</p>`;
      }
      if (locationLoad === 'ready' && locationSegments.length > 0) {
        const count = locationSegments.length;
        const collapsedText = window.JournalI18n.render('journal.window.transcripts.location.show.count', transcriptCount('segments', count));
        // Name each row's device only when more than one sent location this day.
        const manyLocationStreams = new Set(locationSegments.map(s => humanizeStreamName(s.stream))).size > 1;
        const rowsHtml = locationSectionExpanded ? `
          <div class="tr-location-rows">
            ${locationSegments.map(s => {
              const deviceSuffix = manyLocationStreams
                ? ` · <span title="${escapeHtml(s.stream)}">${escapeHtml(humanizeStreamName(s.stream))}</span>`
                : '';
              const hasReadings = typeof s.location_readings === 'number';
              const readings = hasReadings ? s.location_readings : null;
              const text = readerClock(s.start) + ' · ' + locationName(s);
              const dataReadingsAttr = hasReadings ? ` data-readings="${readings}"` : '';
              return `<button type="button" class="tr-location-row" data-key="${escapeHtml(s.key)}" data-stream="${escapeHtml(s.stream)}"${dataReadingsAttr}>${escapeHtml(text)}${deviceSuffix}</button>`;
            }).join('')}
          </div>
        ` : '';
        return `
          <div class="tr-location-section" data-location-section="true">
            <h3 class="tr-location-heading">${window.JournalI18n.renderHtml('journal.window.transcripts.section.heading.location')}</h3>
            <button type="button" class="tr-location-toggle" aria-expanded="${locationSectionExpanded}">
              ${escapeHtml(locationSectionExpanded ? window.JournalI18n.render('journal.window.transcripts.status.text.hide.location.segments') : collapsedText)}
            </button>
            ${rowsHtml}
          </div>
        `;
      }
      return '';
    }

    function wireLocationAddonListeners() {
      const toggle = panel.querySelector('.tr-location-toggle');
      if (toggle) {
        toggle.addEventListener('click', () => {
          locationSectionExpanded = !locationSectionExpanded;
          refreshUnselectedLocation(null);
        });
      }
      panel.querySelectorAll('.tr-location-row').forEach(row => {
        row.addEventListener('click', () => {
          const seg = locationSegments.find(s => s.key === row.dataset.key && s.stream === row.dataset.stream);
          if (seg) selectLocationSegment(seg);
        });
      });
    }

    function renderDayImports(glanceHtml, importsChanged) {
      const listed = allSegments.filter(seg => seg.item || isWrittenOrUnplaced(seg));
      const filtered = dayShowsSwitch() && showFilter !== 'everything';
      const imports = filtered ? listed.filter(shownUnder) : listed;
      const leftOut = filtered ? listed.filter(seg => conversationKind(seg) === 'conversation').length : 0;
      const existing = panel.querySelector('.tr-day-imports, .tr-day-left-out');
      if (!imports.length && !leftOut) {
        if (glanceHtml || existing) panel.innerHTML = glanceHtml || dayInvitationHtml;
        return;
      }
      if (existing && !glanceHtml && !importsChanged) return;

      const list = document.createElement('ul');
      list.className = 'tr-day-imports';
      list.setAttribute('role', 'list');
      const ordered = [
        ...imports.filter(isDateOnlyImport),
        ...imports.filter(seg => !isDateOnlyImport(seg)),
      ];
      for (const seg of ordered) {
        const row = document.createElement('li');
        const button = document.createElement('button');
        button.type = 'button';
        button.append(
          deleteDialogElement('strong', null, importItemLabel(seg) || humanizeStreamName(seg.stream)),
          deleteDialogElement('span', 'tr-day-import-when', importItemWhen(seg)),
        );
        button.addEventListener('click', () => selectSegment(seg));
        row.append(button);
        list.append(row);
      }
      const shown = imports.length ? [list] : [];
      // A conversation the journal can't place belongs to neither filter, so
      // a filtered day names it rather than hide it, and links back.
      if (leftOut) {
        const note = deleteDialogElement('p', 'tr-day-left-out');
        const everything = document.createElement('a');
        everything.href = showHref('everything');
        everything.addEventListener('click', event => {
          event.preventDefault();
          chooseShow('everything');
        });
        note.append(...window.JournalI18n.renderMarkup('journal.window.transcripts.show.left.out', [
          ['conversations_quantity', window.JournalI18n.cardinalQuantity(leftOut)],
          ['conversations', leftOut.toLocaleString(window.JournalI18n.formatLocale)],
        ], { elements: { everything } }));
        shown.push(note);
      }
      panel.replaceChildren(...shown);
    }

    // ----- The day switch: everything, transcripts or messages -----
    // Shown only on a day that holds messages or a conversation. Its state is
    // the address (?show=), so a day step keeps it and back undoes it.
    const SHOW_CHOICES = ['everything', 'transcripts', 'messages'];
    let showFilter = readShow();

    function readShow() {
      const value = new URLSearchParams(window.location.search).get('show');
      return SHOW_CHOICES.includes(value) ? value : 'everything';
    }

    function showHref(choice) {
      const url = new URL(window.location.href);
      if (choice === 'everything') url.searchParams.delete('show');
      else url.searchParams.set('show', choice);
      return url.pathname + url.search + url.hash;
    }

    function dayShowsSwitch() {
      return allSegments.some(isWrittenOrUnplaced);
    }

    // What an item is, for the switch: spoken, written, a conversation the
    // journal can't place, or something else (screen, notes, photos…).
    function showKind(seg) {
      if (isGlowSegment(seg)) return 'transcripts';
      const kind = conversationKind(seg);
      if (kind) return kind;
      if (seg.item) return seg.item.kind === 'transcripts' ? 'transcripts' : 'other';
      return (seg.types || []).includes('audio') ? 'transcripts' : 'other';
    }

    function shownUnder(seg) {
      return showFilter === 'everything' || !dayShowsSwitch() || showKind(seg) === showFilter;
    }

    const showSwitch = document.createElement('nav');
    showSwitch.className = 'tr-show';
    showSwitch.hidden = true;
    showSwitch.setAttribute('aria-label', window.JournalI18n.render('journal.window.transcripts.show.label'));
    for (const choice of SHOW_CHOICES) {
      const link = document.createElement('a');
      link.className = 'tr-show-item';
      link.dataset.show = choice;
      link.textContent = window.JournalI18n.render(`journal.window.transcripts.show.${choice}`);
      link.addEventListener('click', event => {
        event.preventDefault();
        chooseShow(choice);
      });
      showSwitch.append(link);
    }
    document.querySelector('.tr-day-head')?.append(showSwitch);

    function chooseShow(choice) {
      if (choice === showFilter) return;
      ctx.history.push(showHref(choice));
      showFilter = choice;
      applyShow();
    }

    // Draw the switch and what it leaves out. Left-out blocks stay on the
    // day, faint, so the day still reads as the day.
    function applyShow() {
      const visible = dayShowsSwitch();
      showSwitch.hidden = !visible;
      for (const link of showSwitch.querySelectorAll('.tr-show-item')) {
        link.href = showHref(link.dataset.show);
        if (link.dataset.show === showFilter) link.setAttribute('aria-current', 'page');
        else link.removeAttribute('aria-current');
      }
      dimLeftOut();
      if (!selectedSegment && dayLoad === 'ready') renderDayImports(null, true);
    }

    function dimLeftOut() {
      const active = dayShowsSwitch() && showFilter !== 'everything';
      for (const block of [...segmentsLane.querySelectorAll('.tr-seg'), ...zoomSegments.querySelectorAll('.tr-zoom-pill')]) {
        block.classList.toggle('tr-show-dim', active && block.dataset.showKind !== showFilter);
      }
    }

    function refreshUnselectedLocation(glanceHtml = null, importsChanged = false) {
      if (selectedSegment) return;
      if (importsChanged && !allSegments.length) panel.querySelector('.tr-day-imports')?.remove();

      // Remove existing [data-location-section] and [data-location-notice] before painting a new one
      panel.querySelectorAll('[data-location-section]').forEach(el => el.remove());
      panel.querySelectorAll('[data-location-notice]').forEach(el => el.remove());

      if (dayLoad === 'error') {
        const addon = locationAddonHtml();
        if (addon) {
          panel.insertAdjacentHTML('beforeend', addon);
          wireLocationAddonListeners();
        }
        return;
      }

      if (allSegments.length === 0) {
        if (dayLoad === 'pending') {
          const addon = locationAddonHtml();
          if (addon) {
            panel.insertAdjacentHTML('beforeend', addon);
            wireLocationAddonListeners();
          }
          return;
        }
        if (dayLoad === 'ready') {
          if (locationLoad === 'pending') {
            return;
          }
          if (locationLoad === 'error') {
            panel.innerHTML = `<p data-location-notice="true">${window.JournalI18n.renderHtml('journal.window.transcripts.visible.text.location.for.this.day.couldn.t')}</p>`;
            return;
          }
          if (locationLoad === 'ready') {
            if (locationSegments.length === 0) {
              panel.innerHTML = window.SurfaceState.empty({
                icon: window.ConveyIcons.svg('calendar-days'),
                heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.nothing.here'),
                desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.no.observations.were.found.for.this')
              });
            } else {
              panel.innerHTML = locationAddonHtml();
              wireLocationAddonListeners();
            }
            return;
          }
        }
      }

      renderDayImports(glanceHtml, importsChanged);
      const addon = locationAddonHtml();
      if (addon) {
        panel.insertAdjacentHTML('beforeend', addon);
        wireLocationAddonListeners();
      }
    }

    // The day builds the initial range. Resolve a location link only once
    // both lists have settled, so that range cannot overwrite its selection.
    function restoreLocationLink() {
      if (dayLoad !== 'ready' || locationLoad === 'pending' || selectedSegment) return;
      const { segKey } = hashLocation();
      if (!segKey || linkedSegment(segKey)) return;
      const stream = new URLSearchParams(window.location.search).get('stream');
      const matches = locationSegments.filter(s => s.key === segKey && (!stream || s.stream === stream));
      if (matches.length === 1) {
        selectLocationSegment(matches[0], false, { recenter: !browser });
      } else if (!matches.length && (stream || browser)) {
        showSegmentInTrash(stream, segKey);
      }
    }

    function loadLocationData() {
      if (browser) return;
      locationLoad = 'pending';
      return dayRead(`/app/transcripts/api/location/${day}`)
        .catch(err => {
          console.error('transcripts: location data load failed:', err);
          return null;
        })
        .then(data => {
          if (Array.isArray(data?.segments)) {
            locationSegments = data.segments;
            locationLoad = 'ready';
          } else {
            locationSegments = [];
            locationLoad = 'error';
          }
          refreshUnselectedLocation(null);
          restoreLocationLink();
          putPicksBack();
          browser?.sync('location');
        });
    }

    function resizeOverviewIndicators() {
      document.querySelectorAll('.tr-seg, .tr-body-event').forEach(el => {
        const start = Number(el.dataset.startMinute);
        const end = Number(el.dataset.endMinute);
        el.style.top = y(start) + 'px';
        el.style.height = Math.max(el.classList.contains('tr-body-event') ? 4 : 2, y(end) - y(start)) + 'px';
      });
    }

    // Both navigators use the same day inventory and evidence reader. The
    // browser never needs to open a recording to find out what kind it is.
    function browseKind(seg) {
      if (seg.locationRow) return 'location';
      if (isFolderSegment(seg)) return 'folder';
      if (seg.visual?.kind === 'screenshot' || isShotMoment(seg)) return 'screenshots';
      if (isPhotoSegment(seg) && (seg.visual || !seg.timing || seg.types?.includes('image'))) return 'image';
      if (desktopActivityOnlySegments([seg]).length) return 'desktop activity';
      if (!seg.types?.length && !isWrittenOrUnplaced(seg) && !isGlowSegment(seg)) return 'unknown';
      return pillKind(seg);
    }
    function browseLabel(seg) {
      if (seg.transaction_timing) return humanizeStreamName(seg.stream);
      const kind = browseKind(seg);
      const type = ({ both: 'audio + screen', browser: 'pages', markdown: 'import', image: 'photo' })[kind] || kind;
      const device = humanizeStreamName(seg.stream);
      if (kind === 'unknown') return device || window.JournalI18n.render('journal.window.transcripts.browse.unknown');
      if (!device) return segmentTypeLabel(type);
      return shouldOmitStreamType(seg.stream, type) ? device : device + ' · ' + segmentTypeLabel(type);
    }
    const browser = ctx.route.view === 'memories' ? window.TranscriptBrowser.mount(ctx, {
      place: ctx.place?.list || null,
      state: () => ({
        day, dayLoad, locationLoad, range, today: day === journalToday(), revision: browserRevision, selected: selectedSegment, picking: segPick.on,
        groups: browserGroups, segments: allSegments, locations: locationSegments, events: dayBodyWindow?.events || [],
      }),
      clock: (m, second) => readerClock(hhmm(m) + (second === undefined ? '' : ':' + String(second).padStart(2, '0'))), clockLabel, shortClock, clockValue: hhmm, minutes: parseTime, minuteForIso, moment: isMomentSegment, photo: isPhotoSegment,
      whenNamed: (draw) => (named ? draw() : onceNamed(draw).catch(() => {})),
      untimed: isDateOnlyImport, identity: segmentChoiceId, kind: browseKind, label: browseLabel,
      kindLabel: kind => {
        const type = ({ both: 'audio + screen', browser: 'pages', markdown: 'import', image: 'photo', screenshots: 'screen' })[kind] || kind;
        return type === 'unknown' ? '' : segmentTypeLabel(type);
      },
      title: seg => seg.locationRow ? locationName(seg) : importItemLabel(seg) || segmentTimelineState(seg).label || '',
      locationMapHref,
      stateLabel: seg => segmentTimelineState(seg).label,
      read: dayRead,
      linkNotice() {
        if (!trashLink) return null;
        const notice = document.createElement('div');
        notice.setAttribute('role', 'status');
        if (trashLink.pending) {
          notice.textContent = window.JournalI18n.render('journal.window.transcripts.browse.entry.loading');
        } else if (trashLink.failed) {
          const link = trashLink;
          notice.textContent = window.JournalI18n.render('journal.window.transcripts.browse.entry.error');
          const retry = document.createElement('button');
          retry.type = 'button';
          retry.textContent = window.JournalI18n.render('journal.window.transcripts.browse.retry');
          retry.addEventListener('click', () => {
            if (link === trashLink) showSegmentInTrash(link.stream, link.key);
          });
          notice.append(retry);
        } else if (trashLink.trash) {
          notice.innerHTML = segmentInTrashHtml(trashLink.trash);
          notice.querySelector('[data-open-trash]')?.addEventListener('click', goToSettingsTrash);
        } else {
          notice.textContent = window.JournalI18n.render('journal.window.transcripts.browse.entry.absent');
        }
        return notice;
      },
      // An import can keep every item in a stream of its own, all under one
      // label. They are one source, or one for each account the journal knows.
      sourceOf(seg) {
        const family = /^(import\.[^.]+)\../.exec(seg.stream)?.[1];
        if (!family || humanizeStreamName(family) !== humanizeStreamName(seg.stream)) return seg.stream;
        const account = seg.social_item?.account_handle;
        return account ? family + '@' + account : family;
      },
      sourceAccount: source => source.includes('@', 1) ? source.slice(source.indexOf('@', 1)) : '',
      sourceLabel: source => source === '@body' ? window.JournalI18n.render('journal.window.transcripts.browse.body') : humanizeStreamName(source.split('@')[0]),
      retryLocation() {
        loadLocationData();
        browser.sync('location');
      },
      openBody(event, pressed) {
        openBodyWindowFromIso(event.start, event.end,
          window.JournalI18n.render('journal.window.transcripts.body.context'), event.label, pressed);
      },
      open(seg, tab, clock) {
        if (seg.locationRow) return selectLocationSegment(seg);
        left = null;
        linkMoment(seg, clock);
        selectSegment(seg, true, tab, true);
      },
      clear() {
        closeOpenImageModal?.();
        currentSegmentAbort?.abort();
        resetSegmentSelection();
      },
      reload() { changeDay(day); },
      refreshInventory() {
        if (!todayRead && dayLoad === 'ready') readDayAgain();
      },
      settleDay,
      // For a day that lists nothing: whether no day in the journal lists
      // anything, and whether a device is already set up to add to it. null
      // when that isn't so, or isn't known.
      async emptiness() {
        const asked = day;
        const { day: newest } = await dayRead('/app/transcripts/api/open-day?view=memories');
        if (newest !== asked) return null;
        const [body, start] = await Promise.all([dayRead('/app/body/api/index'), dayRead('/app/home/api/first-minutes')]);
        if (body.coverage !== null || start.devices_known === false) return null;
        return { waiting: Boolean(start.devices?.length) };
      },
      now: () => day === journalToday() ? nowMinute() : null,
      linkedMinute() {
        const at = /^([01]\d|2[0-3])([0-5]\d)\d{2}_/.exec(hashLocation().segKey || '');
        return at ? Number(at[1]) * 60 + Number(at[2]) : null;
      },
      pick: {
        get words() { return TRASH_COPY; },
        count: n => renderTranscriptCopy(TRASH_COPY.selected, { n }),
        has: seg => segPick.chosen.has(segmentChoiceId(seg)),
        size: () => segPick.chosen.size,
        note: seg => {
          const note = segPick.notes.get(segmentChoiceId(seg));
          return note ? TRASH_COPY.notes[note] || TRASH_COPY.notes.other : '';
        },
        set(segs, on) {
          for (const seg of segs) {
            const id = segmentChoiceId(seg);
            if (segPick.chosen.has(id) === on) continue;
            if (on) segPick.chosen.set(id, seg);
            else segPick.chosen.delete(id);
            segPick.notes.delete(id);
          }
        },
        // Only what the list shows can stay chosen.
        keep(segs) {
          const listed = new Map(segs.map(seg => [segmentChoiceId(seg), seg]));
          for (const id of [...segPick.chosen.keys()]) {
            if (listed.has(id)) segPick.chosen.set(id, listed.get(id));
            else {
              segPick.chosen.delete(id);
              segPick.notes.delete(id);
            }
          }
        },
        start: () => setSegPickMode(true),
        stop: () => setSegPickMode(false),
        remove() {
          const segs = [...segPick.chosen.values()];
          if (segs.length) showDeleteSegmentModal(segs);
        },
      },
      stretch: {
        label: () => STRETCH_COPY.button,
        open: (start, end) => showStretchDialog({ start, end }),
      },
    }) : null;
    browser?.sync('history');
    // What had no answer is asked for again once the journal answers.
    ctx.onReturn(() => {
      if (refused) return;
      browser?.again();
      return Promise.all([
        locationLoad === 'error' && loadLocationData(),
        trashLink?.failed && showSegmentInTrash(trashLink.stream, trashLink.key),
        named && selectedSegment && segmentAgain?.(),
      ]);
    });

    function initTranscripts() {
      // Resize observers
      new ResizeObserver(() => {
        if (browser || dayLoad === 'pending') return;
        height = timeline.clientHeight - DAY_PADDING;
        ppm = height / (timelineEnd - timelineStart);
        buildGrid();
        resizeOverviewIndicators();
        renderTimeline();
        if (updateNowPosition) updateNowPosition();
      }).observe(timeline);

      new ResizeObserver(() => {
        if (!browser && dayLoad !== 'pending') updateZoom();
      }).observe(zoom);

      loadDayData();
      loadLocationData();

      // Popstate and a later hashchange share this restore, and an in-flight load
      // of the same segment and tab is already that page. The activeTab == null guard
      // is what stops a stale in-flight record from swallowing a tab change after the tab is shown.
      function restoreHistoryLocation() {
        closeOpenImageModal?.();
        // Back leaves what a delete dialog was asking about.
        if (browser && deleteSegmentModal.style.display !== 'none') closeDeleteSegmentModal(false);
        if (browser && segPick.on) setSegPickMode(false);
        if (bodyPanel.classList.contains('visible')) closeBodyPanel();
        restoreHistorySelection();
        // Reconcile the address against the incoming stream, even when two
        // devices share the same fragment and there is no hashchange.
        browser?.sync('history');
      }

      function restoreHistorySelection() {
        const show = readShow();
        if (show !== showFilter) {
          showFilter = show;
          applyShow();
        }
        const { segKey, tab: tabIdFromHash, moment } = hashLocation();
        if (!segKey) {
          currentSegmentAbort?.abort();
          resetSegmentSelection();
          return;
        }
        const seg = linkedSegment(segKey);
        if (!seg) {
          // Both popstate and hashchange can restore the same location.
          const stream = new URLSearchParams(window.location.search).get('stream');
          if (trashLink && trashLink.key === segKey && trashLink.stream === stream) return;
          if (selectedSegment?.locationRow && selectedSegment.key === segKey &&
              (!stream || selectedSegment.stream === stream)) return;
          resetSegmentSelection();
          restoreLocationLink();
          return;
        }
        let wantedTab = tabIdFromHash || defaultTabForSegment(seg);
        const samePair = selectedSegment
          && selectedSegment.key === seg.key
          && selectedSegment.stream === seg.stream;
        if (samePair && segmentData && activeTab) wantedTab = tabToOpen(wantedTab, segmentData);
        if (!samePair) linkedMessage = moment ? null : 'new';
        // Another moment of the recording already open is a place of its own:
        // load it again so its line is cued.
        // Coming back to a moment from another recording cues it again.
        if ((momentFor(seg)?.clock || null) !== moment || (moment && !samePair)) {
          linkMoment(seg, moment);
          if (moment) {
            selectSegment(seg, false, wantedTab);
            return;
          }
        }
        const inFlightMatches = activeTab == null
          && inFlightSegmentRequest
          && inFlightSegmentRequest.key === seg.key
          && inFlightSegmentRequest.stream === seg.stream
          && inFlightSegmentRequest.tab === wantedTab;
        if (samePair && (activeTab === wantedTab || inFlightMatches)) {
          return;
        }
        if (
          samePair
          && segmentData
          && activeTab
          && activeTab !== wantedTab
          && [...tabsContainer.querySelectorAll('.tr-tab')].some((tab) => tab.dataset.tab === wantedTab)
        ) {
          activateTab(wantedTab);
          return;
        }
        selectSegment(seg, false, wantedTab);
      }

      ctx.on(window, 'popstate', () => {
        askName();
        restoreHistoryLocation();
      });
      ctx.on(window, 'hashchange', restoreHistoryLocation);
    }

    initTranscripts();

    // A day step: the page stays and shows another day. Everything that belongs
    // to the old day goes (its reads, its selection, its timeline, the now line,
    // the analyze poller); what belongs to the journal stays (known voices and
    // people, the calendar the date picker read).
    function changeDay(next, given = null) {
      dayWaits = false;
      dayScope.abort();
      dayScope = window.SolStore.createAbort();
      dayEpoch += 1;
      leftPicks = null;
      if (currentSegmentAbort) currentSegmentAbort.abort();
      closeOpenImageModal?.();
      if (deleteSegmentModal.style.display !== 'none') closeDeleteSegmentModal(false);
      if (bodyPanel.classList.contains('visible')) closeBodyPanel();
      if (segPick.on) setSegPickMode(false);
      resetSegmentSelection();
      nowTimer?.();
      nowTimer = null;
      updateNowPosition = null;
      timeline.querySelectorAll('.tr-now-marker').forEach(marker => marker.remove());
      todayRead = null;
      drawnDayShape = '';
      day = next;
      showFilter = readShow();
      browserGroups = [];
      allSegments = [];
      socialDayFilter = 'all';
      locationSegments = [];
      locationLoad = 'pending';
      locationSectionExpanded = false;
      dayBodyWindow = null;
      segmentsLane.innerHTML = '';
      bodyEventsLane.innerHTML = '';
      zoomSegments.innerHTML = '';
      renderStreamHeads([]);
      segmentPicker.innerHTML = `<option value="">${window.JournalI18n.renderHtml('journal.window.transcripts.option.label.choose.a.segment')}</option>`;
      segmentPicker.disabled = true;
      renderDayZones(null);
      renderDayWaitingSpeech(null);
      renderLegend();
      renderLatest();
      window.DateNav?.setDay?.(next);
      browser?.sync('history');
      loadDayData(given);
      loadLocationData();
    }

    // Keyboard navigation for segment stepping
    ctx.on(document, 'keydown', (e) => {
      if (e.key === 'Escape' && deleteSegmentModal.style.display !== 'none') {
        e.preventDefault();
        closeDeleteSegmentModal();
        return;
      }
      if (e.key === 'Escape' && bodyPanel.classList.contains('visible')
          && !document.getElementById('trImageModal')) {
        e.preventDefault();
        closeBodyPanel();
        return;
      }
      const tag = e.target.tagName;
      if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || e.target.isContentEditable) return;
      if (document.getElementById('trImageModal')) return;
      if (deleteSegmentModal.style.display !== 'none') return;
      if (browser && document.querySelector('.tr-b-dialog[open]')) return;
      if (browser && e.key === 'Escape' && segPick.on) {
        e.preventDefault();
        setSegPickMode(false);
        browser.focusFoot();
        return;
      }
      if (browser && e.key === 'Escape' && selectedSegment) {
        e.preventDefault();
        browser.back();
        return;
      }
      if (e.key === ']') { e.preventDefault(); navigateSegment(1); }
      else if (e.key === '[') { e.preventDefault(); navigateSegment(-1); }
    });

    ctx.on(window, 'click', (event) => {
      if (event.target === deleteSegmentModal) {
        closeDeleteSegmentModal();
      }
    });

    // Leaving the page, or the view, stops the poller and any active audio. (Not
    // `beforeunload`, which keeps the page out of the browser's back-forward cache.)
    ctx.on(window, 'pagehide', () => {
      stopAnalyzePoller();
      stopAllAudioIn(panel);
    });
    ctx.onDispose(() => {
      if (currentSegmentAbort) currentSegmentAbort.abort();
      closeOpenImageModal?.();
      closeSpeakerPicker({ restoreFocus: false });
      frameCapture.dispose();
      stopAnalyzePoller();
      stopAllAudioIn(panel);
      retargetInFlight.clear();
      retargetUiState.clear();
      paneSpeechReceipt = null;
    });

    panel.addEventListener('click', (event) => {
      const trashButton = event.target.closest('.tr-trash-segment-action');
      if (trashButton && panel.contains(trashButton)) {
        event.preventDefault();
        if (selectedSegment) showDeleteSegmentModal([selectedSegment]);
        return;
      }
      const button = event.target.closest('.tr-analyze-action');
      if (!button || !panel.contains(button)) return;
      event.preventDefault();
      performAnalyzeNow(button, button.dataset.modality);
    });

    // Click on timeline to set range
    timeline.addEventListener('click', (e) => {
      if (e.target.closest('.tr-sel')) return;
      const box = timeline.getBoundingClientRect();
      const py = e.clientY - box.top - HEADER_HEIGHT;
      let mid = snap(mFromY(py));
      let start = Math.max(timelineStart, Math.min(timelineEnd - DEFAULT_LEN, mid - DEFAULT_LEN / 2));
      start = snap(start);
      range = { start, end: snap(start + DEFAULT_LEN) };
      renderTimeline();
      updateZoom();
    });

    // Drag handlers for main selection
    function onPointerMove(ev) {
      if (!drag) return;
      ev.preventDefault();
      const dy = ev.clientY - drag.y0;
      const dMin = Math.round((dy / ppm) / STEP) * STEP;

      if (drag.mode === 'move') {
        const len = drag.r0.end - drag.r0.start;
        let s = drag.r0.start + dMin;
        s = Math.max(timelineStart, Math.min(timelineEnd - len, s));
        s = snap(s);
        range = { start: s, end: snap(s + len) };
      } else if (drag.mode === 'start') {
        let s = drag.r0.start + dMin;
        s = Math.max(timelineStart, Math.min(drag.r0.end - MIN_LEN, s));
        range = { start: snap(s), end: snap(drag.r0.end) };
      } else if (drag.mode === 'end') {
        let e = drag.r0.end + dMin;
        e = Math.min(timelineEnd, Math.max(drag.r0.start + MIN_LEN, e));
        range = { start: snap(drag.r0.start), end: snap(e) };
      }
      renderTimeline();
      updateZoom();
    }

    function onPointerUp() {
      drag = null;
      ctx.bodyClass('tr-dragging', false);
      window.removeEventListener('pointermove', onPointerMove);
      window.removeEventListener('pointerup', onPointerUp);
    }

    function beginDrag(mode) {
      return (ev) => {
        ev.stopPropagation();
        ev.preventDefault();
        ctx.bodyClass('tr-dragging', true);
        drag = { mode, y0: ev.clientY, r0: { ...range } };
        ctx.on(window, 'pointermove', onPointerMove);
        ctx.on(window, 'pointerup', onPointerUp);
      };
    }

    sel.addEventListener('pointerdown', beginDrag('move'));
    sel.querySelector('[data-handle="start"]').addEventListener('pointerdown', beginDrag('start'));
    sel.querySelector('[data-handle="end"]').addEventListener('pointerdown', beginDrag('end'));

    function getMonitorPosition(monitor) {
      if (!monitor) return null;
      // Extract position from monitor string (e.g., "center_DP-3" -> "Center")
      const pos = monitor.split('_')[0];
      if (!pos) return null;
      // Capitalize first letter
      return pos.charAt(0).toUpperCase() + pos.slice(1);
    }

    const TRASH_COPY = transcriptTrashCopy();
    const GLOW_TRASH_COPY = {
      moveTitle: window.JournalI18n.render('journal.window.transcripts.glow.delete.title'),
      eraseTitle: window.JournalI18n.render('journal.window.transcripts.glow.delete.erase.title'),
      learningMove: {
        both: window.JournalI18n.render('journal.window.transcripts.glow.delete.learning.note.both'),
        voice: window.JournalI18n.render('journal.window.transcripts.glow.delete.learning.note.voice'),
        face: window.JournalI18n.render('journal.window.transcripts.glow.delete.learning.note.face'),
      },
      learningErase: {
        both: window.JournalI18n.render('journal.window.transcripts.glow.delete.erase.learning.note.both'),
        voice: window.JournalI18n.render('journal.window.transcripts.glow.delete.erase.learning.note.voice'),
        face: window.JournalI18n.render('journal.window.transcripts.glow.delete.erase.learning.note.face'),
      },
    };
    let dialogGlowDetails = { status: 'idle', map: new Map() };

    function glowDetailForDialog(seg) {
      if (isOpenSegment(seg) && isGlowDetail(segmentData)) return segmentData;
      return dialogGlowDetails.map.get(segmentChoiceId(seg)) || null;
    }

    function isGlowDialogBlocked(segs) {
      return Boolean(
        Array.isArray(segs)
        && segs.some(isGlowSegment)
        && (dialogGlowDetails.status === 'loading' || dialogGlowDetails.status === 'failed')
      );
    }

    function readDialogGlowDetails(segs) {
      dialogGlowDetails = { status: 'idle', map: new Map() };
      const glowSegs = (segs || []).filter(isGlowSegment);
      if (glowSegs.length === 0) return;
      const missing = glowSegs.filter(seg => !(isOpenSegment(seg) && isGlowDetail(segmentData)));
      if (missing.length === 0) {
        dialogGlowDetails = { status: 'ready', map: new Map() };
        return;
      }
      const asked = segs;
      dialogGlowDetails = { status: 'loading', map: new Map() };
      Promise.all(missing.map(seg => dayFetch(`/app/transcripts/api/segment/${day}/${seg.stream}/${seg.key}`)
        .then(resp => (resp.ok ? resp.json() : null))
        .then(data => (isGlowDetail(data) ? [segmentChoiceId(seg), data] : null))
        .catch(() => null)))
        .then(results => {
          if (deleteDialogSegs !== asked || deleteSegmentModal.style.display === 'none') return;
          if (results.some(entry => entry === null)) {
            dialogGlowDetails = { status: 'failed', map: new Map() };
          } else {
            const map = new Map();
            results.forEach(([id, data]) => map.set(id, data));
            dialogGlowDetails = { status: 'ready', map };
          }
          renderDeleteStep(deleteSegmentModalBody.dataset.step || 'move');
        });
    }

    function glowDialogNodes(segs, step) {
      const glowSegs = (segs || []).filter(isGlowSegment);
      if (glowSegs.length === 0) return [];
      if (dialogGlowDetails.status === 'loading') {
        return [deleteDialogElement('p', 'tr-delete-glow-status', STRETCH_COPY.checking)];
      }
      if (dialogGlowDetails.status === 'failed') {
        const box = deleteDialogElement('div', 'tr-delete-glow-failed');
        box.append(deleteDialogElement('p', 'tr-delete-glow-status', STRETCH_COPY.failed));
        const retryBtn = deleteDialogElement('button', 'btn-secondary tr-delete-glow-retry', STRETCH_COPY.retry);
        retryBtn.type = 'button';
        retryBtn.addEventListener('click', () => {
          if (!deleteDialogSegs) return;
          readDialogGlowDetails(deleteDialogSegs);
          renderDeleteStep(deleteSegmentModalBody.dataset.step || 'move');
        });
        box.append(retryBtn);
        return [box];
      }
      let taughtVoice = false;
      let taughtFace = false;
      glowSegs.forEach(seg => {
        const detail = glowDetailForDialog(seg);
        if (detail?.taught_voice === true) taughtVoice = true;
        if (detail?.taught_face === true) taughtFace = true;
      });
      const noteKey = (taughtVoice && taughtFace) ? 'both' : taughtVoice ? 'voice' : taughtFace ? 'face' : null;
      if (!noteKey) return [];
      const table = step === 'erase' ? GLOW_TRASH_COPY.learningErase : GLOW_TRASH_COPY.learningMove;
      return [deleteDialogElement('p', 'tr-delete-glow-learning', table[noteKey])];
    }

    // What waits in the trash of the originals of what the dialog would erase,
    // asked as it opens.
    let eraseOriginals = null;

    function askEraseOriginals(path, body) {
      eraseOriginals?.drop();
      eraseOriginals = null;
      if (!path) return;
      eraseOriginals = window.EraseOriginals.ask(`/app/transcripts/api/${path}/originals`, body, deleteDialogCount(), syncDeleteButtons);
      // What the last button is described by.
      eraseOriginals.node.id = 'trDeleteSegmentModalOriginals';
    }

    // Whether the dialog knows what it would delete.
    function deleteReady() {
      if (stretchDialog) return stretchDialog.state === 'ready' && Boolean(stretchDialog.plan) && !stretchDialog.plan.empty;
      return Boolean(deleteDialogSegs) && !isGlowDialogBlocked(deleteDialogSegs);
    }

    // The one place that says which acts the dialog offers.
    function syncDeleteButtons() {
      const ready = deleteReady();
      deleteSegmentModalConfirm.disabled = !ready;
      deleteSegmentModalErase.disabled = !ready;
      deleteSegmentModalEraseConfirm.disabled = !ready || !eraseOriginals?.ready;
      if (deleteSegmentModalBody.dataset.step === 'erase') window.BackupErase?.warnIn(deleteSegmentModalBody, eraseOriginals);
    }

    deleteSegmentModalErase.textContent = TRASH_COPY.buttons.eraseNow;
    deleteSegmentModalCancel.textContent = TRASH_COPY.buttons.cancel;
    deleteSegmentModalConfirm.textContent = TRASH_COPY.buttons.moveToTrash;
    deleteSegmentModalBack.textContent = TRASH_COPY.buttons.back;
    deleteSegmentModalEraseConfirm.textContent = TRASH_COPY.buttons.eraseNow;

    function deleteDialogElement(tag, className, text) {
      const node = document.createElement(tag);
      if (className) node.className = className;
      if (text != null) node.textContent = text;
      return node;
    }

    // What a delete takes from each segment, so the confirm states its reach:
    // a screenshot's segment holds its screenshot and what was made from it.
    // Where the page knows a segment's kinds it lists only what it holds, and a
    // photo's is its photo; otherwise audio, screen frames and a transcript.
    function segmentKinds(seg) {
      if (isGlowSegment(seg)) {
        const detail = glowDetailForDialog(seg);
        if (!detail) return { glow: true };
        const items = Array.isArray(detail.glow?.items) ? detail.glow.items : [];
        return {
          glow: true,
          audio: Boolean(detail.parts?.audio) || items.some(item => item && item.modality === 'voice'),
          cameraFrames: Boolean(detail.parts?.camera_frames) || items.some(item => item && item.modality === 'frame'),
          typedWords: Boolean(detail.parts?.typed_words) || items.some(item => item && item.modality === 'typed'),
          tappedNotes: Boolean(detail.parts?.tapped_notes) || items.some(item => item && item.modality === 'tapped'),
        };
      }
      if (isFolderSegment(seg)) {
        const result = { folderActivity: true };
        const fKinds = Array.isArray(seg.folder?.kinds) ? seg.folder.kinds : [];
        fKinds.forEach((k) => {
          if (k === 'notes' || k === 'documents' || k === 'transcripts' || k === 'screenshots' || k === 'photos') {
            result[k] = true;
          }
        });
        const activityOnly = seg.folder
          ? seg.folder.activity_only === true
          : (Array.isArray(seg.types) && seg.types.length === 1 && seg.types[0] === 'folder_activity');
        if (activityOnly) result.folderActivityOnly = true;
        return result;
      }
      if (isScreenshotsStream(seg.stream)) return { screenshot: true };
      const types = Array.isArray(seg.types) ? seg.types : null;
      if (!types) return null;
      const audio = types.includes('audio');
      const screen = types.includes('screen');
      if (isPhotoSegment(seg)) return { photo: true };
      // Saved written messages, or a conversation the journal can't place,
      // are the segment's own: no audio or frames to take.
      const kind = conversationKind(seg);
      if (!audio && !screen && kind === 'messages') {
        return conversationItem(seg)?.turn_count === 1 ? { message: true } : { messages: true };
      }
      if (!audio && !screen && kind === 'conversation') return { conversation: true };
      if (!audio && !screen) {
        // Nothing here was recorded, so the dialog names what it does hold.
        const { photo, imported } = TRASH_COPY.parts;
        const names = { image: photo, markdown: imported, transaction: imported,
          browser: segmentTypeLabel('pages'), desktop_activity: segmentTypeLabel('desktop activity') };
        return types.length ? { own: types.map((type) => names[type]).filter(Boolean) } : null;
      }
      return { audio, screen, transcript: true };
    }

    // The day's list says which entries hold a location, and so does the read of
    // the one that is open.
    const holdsLocation = seg => Boolean((browser && seg.holds_location) || (isOpenSegment(seg) && segmentData?.holds_location));

    function segmentParts(segs, holdsLoc) {
      const recorded = segs.filter(seg => !seg.locationRow);
      const kinds = recorded.map((seg) => segmentKinds(seg) || { audio: true, screen: true, transcript: true });
      const any = (kind) => kinds.some((held) => held[kind]);
      const messageCount = kinds.filter((held) => held.message).length;
      const hasMessages = any('messages') || messageCount > 1;
      const hasSingleMessage = !hasMessages && messageCount === 1;
      const allFolderActivityOnly = kinds.length > 0 && kinds.every((held) => held.folderActivityOnly === true);
      return [
        ...(any('folderActivity') ? ['folderActivity'] : []),
        ...(any('notes') ? ['notes'] : []),
        ...(any('documents') ? ['documents'] : []),
        ...(any('transcripts') ? ['transcripts'] : []),
        ...(any('screenshots') ? ['screenshots'] : []),
        ...(any('photos') ? ['photos'] : []),
        ...(any('audio') ? ['audio'] : []),
        ...(any('cameraFrames') ? ['cameraFrames'] : []),
        ...(any('typedWords') ? ['typedWords'] : []),
        ...(any('tappedNotes') ? ['tappedNotes'] : []),
        ...(any('screen') ? ['screen'] : []),
        ...(any('photo') ? ['photo'] : []),
        ...(any('screenshot') ? ['screenshot'] : []),
        ...(any('transcript') ? ['transcript'] : []),
        ...(hasSingleMessage ? ['message'] : []),
        ...(hasMessages ? ['messages'] : []),
        ...(any('conversation') ? ['conversation'] : []),
        ...new Set(kinds.flatMap((held) => held.own || [])),
        ...(allFolderActivityOnly || !recorded.length ? [] : ['analysis']),
        ...(holdsLoc || recorded.length < segs.length ? ['location'] : []),
      ];
    }

    // What the dialog's segments would take of the imports that made them, read
    // when it opens: null until the journal answers, or if it doesn't.
    let dialogImports = null;
    const BODY_IMPORT_STREAMS = new Set(['import.strava', 'import.apple_health', 'import.oura', 'import.garmin', 'import.email']);
    const isImportStream = (stream) => typeof stream === 'string' && stream.startsWith('import.') && !BODY_IMPORT_STREAMS.has(stream) && !isBlueskyStream(stream);

    function readDialogImports(segs) {
      dialogImports = null;
      const asked = segs;
      fetch('/app/transcripts/api/segments/imports', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', accept: 'application/json' },
        body: JSON.stringify({ segments: segs.map((seg) => ({ day, stream: seg.stream, key: seg.key })) }),
      })
        .then(response => (response.ok ? response.json() : null))
        .then((answer) => {
          if (!Array.isArray(answer?.imports) || deleteDialogSegs !== asked) return;
          dialogImports = answer.imports;
          if (deleteSegmentModal.style.display !== 'none') renderDeleteStep(deleteSegmentModalBody.dataset.step || 'move');
        })
        .catch(() => {});
    }

    // The paragraph about the import, with its link when the owner should go there.
    function importLine(text, href) {
      if (!href) return deleteDialogElement('p', 'tr-delete-import', text);
      const line = deleteDialogElement('p', 'tr-delete-import');
      const link = deleteDialogElement('a', null, TRASH_COPY.imports.openImport);
      link.href = href;
      line.append(deleteDialogElement('span', null, `${text} `), link);
      return line;
    }

    // Which of a string's forms the kept upload decides: its name, one, several,
    // none, or unknown when the journal didn't say.
    function keptForm(imp, withNone = true) {
      const kept = imp?.kept;
      if (typeof kept !== 'number') return 'unknown';
      if (kept >= 1 && imp.label) return 'label';
      if (kept === 1) return 'one';
      if (kept > 1) return 'many';
      return withNone ? 'none' : null;
    }

    // The lines a delete dialog adds after its reach about the imports it takes
    // or leaves. One segment says only when one import made it.
    function importLines(segs, step) {
      const C = TRASH_COPY.imports;
      const erasing = step === 'erase';
      if (dialogImports === null) {
        if (!segs.some((seg) => isImportStream(seg.stream))) return [];
        const maybe = segs.length === 1 ? C.importMaybe : C.setMaybe;
        return [importLine(erasing ? maybe.erase : maybe.move)];
      }
      if (segs.length === 1) {
        const imp = dialogImports[0];
        if (!imp) return [];
        if (imp.takes) {
          const form = keptForm(imp);
          const table = erasing ? C.importErased : C.importGoes;
          const lines = [importLine(renderTranscriptCopy(table[form], { n: imp.kept, label: imp.label || '' }))];
          if (erasing && imp.waiting > 0) {
            lines.push(importLine(renderTranscriptCopy(imp.waiting === 1 ? C.waitingErased.one : C.waitingErased.many, { w: imp.waiting })));
          }
          return lines;
        }
        const form = keptForm(imp, false);
        if (!form) return [];
        return [importLine(renderTranscriptCopy(C.importStays[form], { label: imp.label || '' }), `/app/import/${encodeURIComponent(imp.id)}`)];
      }
      const lines = [];
      const taken = dialogImports.filter((imp) => imp.takes);
      const left = dialogImports.filter((imp) => !imp.takes && imp.kept > 0);
      if (taken.length) {
        const table = erasing ? C.setErases : C.setTakes;
        const anyKept = taken.some((imp) => imp.kept > 0);
        let key;
        if (taken.length === 1) key = taken[0].kept >= 1 && taken[0].label ? 'label' : (anyKept ? 'one' : 'oneNone');
        else key = anyKept ? 'many' : 'manyNone';
        lines.push(importLine(renderTranscriptCopy(table[key], { k: taken.length, label: taken[0].label || '' })));
        const waiting = taken.reduce((sum, imp) => sum + (imp.waiting || 0), 0);
        if (erasing && waiting > 0) {
          const key = `${taken.length === 1 ? 'one' : 'many'}${waiting === 1 ? 'One' : 'Many'}`;
          lines.push(importLine(renderTranscriptCopy(C.setWaiting[key], { w: waiting })));
        }
      }
      if (left.length === 1) {
        lines.push(importLine(renderTranscriptCopy(left[0].label ? C.setStays.label : C.setStays.one, { label: left[0].label || '' })));
      } else if (left.length > 1) {
        lines.push(importLine(renderTranscriptCopy(C.setStays.many, { j: left.length })));
      }
      return lines;
    }

    // One step of the delete dialog: 'move' (the trash, the default) or 'erase'
    // (its own confirm). The segment's names are journal data, so they go in as text.
    function renderDeleteSegmentStep(seg, step) {
      const copy = TRASH_COPY[step];
      const isLocRow = Boolean(seg.locationRow);
      // What the page knows of a segment's files is the open segment's alone.
      const ownData = isOpenSegment(seg) ? segmentData : null;
      const erasing = step === 'erase';

      const isGlowSeg = isGlowSegment(seg);
      deleteSegmentModalTitle.textContent = isGlowSeg
        ? (erasing ? GLOW_TRASH_COPY.eraseTitle : GLOW_TRASH_COPY.moveTitle)
        : copy.title;
      deleteSegmentModalHeader.classList.toggle('danger', erasing);
      deleteSegmentModalBody.className = erasing ? 'delete-warning' : 'trash-dlg-note';
      deleteSegmentModalBody.dataset.step = step;
      deleteSegmentModalMoveFoot.hidden = erasing;
      deleteSegmentModalEraseFoot.hidden = !erasing;

      const meta = deleteDialogElement('p', 'tr-delete-segment-meta trash-dlg-meta');
      const streamName = deleteDialogElement('strong', null, isGlowSeg ? glowHeaderTitle(seg) : (importItemLabel(seg) || humanizeStreamName(seg.stream)));
      streamName.setAttribute('title', seg.stream);
      const dayLabel = isDateOnlyImport(seg) ? window.JournalFormat.filedDay(day) : window.JournalI18n.dateInSentence(window.JournalFormat.day(day));
      const dayName = deleteDialogElement('strong', null, dayLabel);
      const timeName = deleteDialogElement('strong', null, transactionTime(seg) || (isLocRow || isScreenshotsStream(seg.stream) || isPhotoSegment(seg) ? readerClock(seg.start) : readerSpan(seg.start, seg.end)));
      meta.append(streamName, deleteDialogElement('span', null, ' · '), dayName);
      if (!isDateOnlyImport(seg)) meta.append(deleteDialogElement('span', null, ' · '), timeName);

      const parts = isLocRow ? ['location'] : segmentParts([seg], holdsLocation(seg));
      const list = deleteDialogElement('ul', 'tr-delete-segment-list');
      parts.forEach(part => list.append(deleteDialogElement('li', null, TRASH_COPY.parts[part] || part)));

      deleteSegmentModalBody.replaceChildren();
      deleteSegmentModalBody.append(
        meta,
        deleteDialogElement('p', 'tr-delete-reach', copy.reach),
        ...importLines([seg], step),
        ...(erasing && eraseOriginals ? [eraseOriginals.node] : []),
        deleteDialogElement('p', 'tr-delete-lead', copy.lead),
        list,
        ...glowDialogNodes([seg], step),
        deleteDialogElement('p', 'tr-delete-stays', copy.stays),
        deleteDialogElement('p', 'tr-delete-found', copy.found),
        ...(isPhotosLibraryStream(seg.stream)
          ? [deleteDialogElement('p', 'tr-delete-photo-library', TRASH_COPY.photoLibraryStays)]
          : []),
        ...(isFolderSegment(seg)
          ? [deleteDialogElement('p', 'tr-delete-folder-stays', TRASH_COPY.folderStays)]
          : []),
        ...(isBlueskyStream(seg.stream)
          ? [deleteDialogElement('p', 'tr-delete-social-stays', TRASH_COPY.socialStays)]
          : []),
      );
      const totalBytes = mediaBytes(ownData?.media_sizes);
      if (!erasing && !isLocRow && totalBytes > 0) {
        deleteSegmentModalBody.append(deleteDialogElement('p', 'tr-delete-segment-size trash-dlg-size', copy.size({ size: formatSize(totalBytes) })));
      }
    }

    // The segments the open dialog would delete: the open one, or what select
    // mode chose. One segment gets the single dialog; several, the set's.
    let deleteDialogSegs = null;

    // A stretch is one thing to the owner, however much it holds.
    const deleteDialogCount = () => (stretchDialog ? 1 : deleteDialogSegs.length);

    function renderDeleteStep(step) {
      const held = document.activeElement;
      const inBody = deleteSegmentModalBody.contains(held);
      if (stretchDialog) renderStretchStep(step);
      else if (deleteDialogSegs.length === 1) renderDeleteSegmentStep(deleteDialogSegs[0], step);
      else renderDeleteSetStep(deleteDialogSegs, step);
      // The erase step offers to also remove it from the backups, while backup
      // is set up. It starts as the setting says each time the step is opened,
      // and keeps the owner's choice while the step is drawn again under them.
      if (window.BackupErase) {
        if (step === 'erase') window.BackupErase.attach(deleteSegmentModalBody, deleteDialogCount());
        else window.BackupErase.detach(deleteSegmentModalBody);
      }
      syncDeleteButtons();
      // Drawing it again took focus from what the owner was on: back to it, or
      // to the button beside it when it's gone.
      if (!inBody || deleteSegmentModalBody.contains(document.activeElement)) return;
      if (deleteSegmentModalBody.contains(held)) held.focus();
      else (step === 'erase' ? deleteSegmentModalBack : deleteSegmentModalCancel).focus();
    }

    // What the owner chose about their backups, and the receipt's words for it,
    // read while the dialog still shows it.
    function eraseBackups(erase) {
      if (!erase || !window.BackupErase) return { chosen: false, clause: '' };
      return {
        chosen: window.BackupErase.chosenIn(deleteSegmentModalBody),
        clause: window.BackupErase.receiptIn(deleteSegmentModalBody, deleteDialogCount()),
      };
    }

    // Whether focus was left where the delete was asked for, or nowhere, and not
    // moved on by the owner.
    function focusLeft() {
      const at = document.activeElement;
      return !at || at === document.body || deleteSegmentModal.contains(at) || pickPanel.contains(at);
    }

    function showDeleteSegmentModal(segs = selectedSegment ? [selectedSegment] : null) {
      if (!segs || !segs.length) return;
      deleteDialogSegs = segs;
      askEraseOriginals('segments', { segments: segs.map((seg) => ({ day, stream: seg.stream, key: seg.key })) });
      readDialogImports(segs);
      readDialogGlowDetails(segs);
      renderDeleteStep('move');
      deleteModalReturnFocus = document.activeElement;
      deleteModalPrevOverflow = document.body.style.overflow;
      deleteSegmentModal.style.display = 'flex';
      document.body.style.overflow = 'hidden';
      // The reversible act takes the focus; when blocked pending glow detail,
      // focus Cancel so focus never lands on a disabled button.
      if (deleteSegmentModalConfirm.disabled) deleteSegmentModalCancel.focus();
      else deleteSegmentModalConfirm.focus();
    }

    function showEraseSegmentStep() {
      if ((!deleteDialogSegs && !stretchDialog) || deleteSegmentModal.style.display === 'none') return;
      if (isGlowDialogBlocked(deleteDialogSegs)) return;
      if (eraseOriginals?.failed) eraseOriginals.again();
      renderDeleteStep('erase');
      // Read from its top, however far down the step before was.
      deleteSegmentModalBody.parentElement.scrollTop = 0;
      deleteSegmentModalBack.focus();
    }

    function backFromEraseSegmentStep() {
      if ((!deleteDialogSegs && !stretchDialog) || deleteSegmentModal.style.display === 'none') return;
      renderDeleteStep('move');
      deleteSegmentModalErase.focus();
    }

    function closeDeleteSegmentModal(restoreFocus = true) {
      if (deleteSegmentModal.style.display === 'none') return;

      deleteSegmentModal.style.display = 'none';
      window.BackupErase?.detach(deleteSegmentModalBody);
      askEraseOriginals(null);
      deleteSegmentModalBody.replaceChildren();
      deleteDialogSegs = null;
      dialogGlowDetails = { status: 'idle', map: new Map() };
      if (stretchDialog) clearTimeout(stretchDialog.timer);
      stretchDialog = null;
      deleteSegmentModalConfirm.disabled = false;
      deleteSegmentModalErase.disabled = false;
      deleteSegmentModalEraseConfirm.disabled = false;
      document.body.style.overflow = deleteModalPrevOverflow;
      deleteModalPrevOverflow = '';
      if (restoreFocus && deleteModalReturnFocus && document.contains(deleteModalReturnFocus)) {
        deleteModalReturnFocus.focus();
      }
      deleteModalReturnFocus = null;
      settleDay();
    }

    async function confirmDeleteSegment(erase = false) {
      if (erase && !eraseOriginals?.ready) return;
      if (stretchDialog) {
        // Only what the dialog shows now is ever sent: the bounds its answer
        // was read for, and only while the fields still say them.
        const dialog = stretchDialog;
        const shownFor = dialog.planFor;
        if (dialog.state !== 'ready' || !dialog.plan || dialog.plan.empty || !shownFor
          || shownFor.from !== dialog.from || shownFor.to !== dialog.to) return;
        const asked = { from: shownFor.from, to: shownFor.to, shown: dialog.plan };
        const segDay = day;
        const backups = eraseBackups(erase);
        closeDeleteSegmentModal(false);
        await performStretchDelete(asked, erase, backups);
        if (!stillOn(segDay)) return;
        if (browser) {
          if (focusLeft()) browser.focusTime();
          return;
        }
        if (stretchButton) stretchButton.dataset.focusOnShow = '1';
        syncStretchButton();
        return;
      }
      const segs = deleteDialogSegs;
      if (!segs || isGlowDialogBlocked(segs)) return;

      const backups = eraseBackups(erase);
      closeDeleteSegmentModal(false);
      if (segPick.on || segs.length > 1) await performPickDelete(segs, erase, backups);
      else await performDeleteSegment(segs[0], erase, backups);
    }

    async function confirmEraseSegment() {
      await confirmDeleteSegment(true);
    }

    deleteSegmentModalClose.addEventListener('click', () => closeDeleteSegmentModal());
    deleteSegmentModalCancel.addEventListener('click', () => closeDeleteSegmentModal());
    deleteSegmentModalConfirm.addEventListener('click', () => confirmDeleteSegment(false));
    deleteSegmentModalErase.addEventListener('click', () => showEraseSegmentStep());
    deleteSegmentModalBack.addEventListener('click', () => backFromEraseSegmentStep());
    deleteSegmentModalEraseConfirm.addEventListener('click', () => confirmEraseSegment());

    // ── deleting a stretch of time ──────────────────────────────────────────
    // A from and a to, in the journal's wall time; everything in the journal
    // from then moves to the trash as one thing. The journal answers what it
    // would take, and the dialog shows only that answer's bounds and kinds,
    // never a count.
    const STRETCH_COPY = {
      button: window.JournalI18n.render('journal.window.transcripts.stretch.copy.button.delete.a.stretch.of.time'),
      from: window.JournalI18n.render('journal.window.transcripts.stretch.copy.from.from'),
      to: window.JournalI18n.render('journal.window.transcripts.stretch.copy.to.to'),
      zone: ({ zone }) => window.JournalI18n.render('journal.window.transcripts.consent.stretch.journal.zone', [['journal_zone', String(zone ?? '')]]),
      checking: window.JournalI18n.render('journal.window.transcripts.stretch.copy.checking.checking.what.s.in.your.journal'),
      move: {
        title: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.title.delete.a.stretch.of.time'),
        bounds: ({ from, to }) => window.JournalI18n.render('journal.window.transcripts.consent.stretch.move.range', [['start_time', String(from ?? '')], ['end_time', String(to ?? '')]]),
        reach: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now.variant2'),
        madeChanges: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.madechanges.activities.made.from.it.drop.it'),
        made: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and'),
        madeBody: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from'),
      },
      erase: {
        title: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.title.erase.this.stretch.of.time.now'),
        bounds: ({ from, to }) => window.JournalI18n.render('journal.window.transcripts.consent.stretch.erase.range', [['start_time', String(from ?? '')], ['end_time', String(to ?? '')]]),
        reach: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now'),
        madeChanges: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.madechanges.activities.made.from.it.drop.it'),
        made: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and.variant2'),
        madeBody: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from.variant2'),
      },
      kinds: ({ kinds }) => window.JournalI18n.render('journal.window.transcripts.consent.stretch.content.kinds', [['content_kinds', String(kinds ?? '')]]),
      kindWords: {
        audio: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.audio.audio'),
        screen: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.screen.screen'),
        location: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.location.location'),
        body: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.body.body.data'),
        imported: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.imported.things.you.imported'),
        other: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.other.other.things.in.your.journal'),
      },
      staysLead: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.stayslead.these.stay.in.your.journal'),
      stays: {
        arriving: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.arriving.anything.still.arriving.from.a.device'),
        processing: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.processing.anything.your.journal.is.still.working'),
        import_running: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.import.running.anything.from.an.import.that.s'),
        whole_day: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.whole.day.whole.day.body.data.like.a'),
        in_trash: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.in.trash.any.other.segments.from.then.that'),
        memories: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.memories.memories.your.agents.saved.about.that'),
      },
      inFlight: window.JournalI18n.render('journal.window.transcripts.consent.stretch.copy.inflight.to.move.those.delete.this.stretch'),
      emptyNone: window.JournalI18n.render('journal.window.transcripts.stretch.copy.emptynone.your.journal.has.nothing.from.that'),
      emptyLeft: window.JournalI18n.render('journal.window.transcripts.stretch.copy.emptyleft.nothing.from.that.time.can.go'),
      backwards: window.JournalI18n.render('journal.window.transcripts.stretch.copy.backwards.the.end.has.to.be.after'),
      tooLong: window.JournalI18n.render('journal.window.transcripts.stretch.copy.toolong.choose.days.or.less'),
      failed: window.JournalI18n.render('journal.window.transcripts.stretch.copy.failed.couldn.t.check.what.s.in'),
      retry: window.JournalI18n.render('journal.window.transcripts.stretch.copy.retry.try.again'),
      waits: window.JournalI18n.render('journal.window.transcripts.stretch.copy.waits.rest'),
      receipt: {
        moved: { title: ({ bounds }) => window.JournalI18n.render('journal.window.transcripts.stretch.receipt.move.range', [['date_range', String(bounds ?? '')]]), message: ({ date }) => window.JournalI18n.render('journal.window.transcripts.stretch.receipt.erase.when', window.JournalFormat.eraseArgs(date)) },
        partMoved: { title: ({ bounds }) => window.JournalI18n.render('journal.window.transcripts.stretch.receipt.move.range', [['date_range', String(bounds ?? '')]]), message: window.JournalI18n.render('journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be') },
        erased: { title: ({ bounds }) => window.JournalI18n.render('journal.window.transcripts.stretch.receipt.erase.range', [['date_range', String(bounds ?? '')]]) },
        partErased: { title: ({ bounds }) => window.JournalI18n.render('journal.window.transcripts.stretch.receipt.erase.range', [['date_range', String(bounds ?? '')]]), message: window.JournalI18n.render('journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be') },
        recovered: { title: ({ bounds }) => window.JournalI18n.render('journal.window.transcripts.stretch.receipt.recover.range', [['date_range', String(bounds ?? '')]]), message: window.JournalI18n.render('journal.window.transcripts.stretch.copy.message.it.s.back.in.your.journal') },
        recoverBlocked: { title: window.JournalI18n.render('journal.window.transcripts.stretch.copy.title.couldn.t.recover.that'), message: window.JournalI18n.render('journal.window.transcripts.stretch.copy.message.part.of.it.comes.from.an') },
        recoverFinishing: { title: window.JournalI18n.render('journal.window.transcripts.stretch.copy.title.couldn.t.recover.that.yet'), message: window.JournalI18n.render('journal.window.transcripts.stretch.copy.message.it.s.still.moving.into.the') },
        empty: { title: window.JournalI18n.render('journal.window.transcripts.stretch.copy.title.nothing.was.moved'), message: window.JournalI18n.render('journal.window.transcripts.stretch.copy.message.nothing.from.that.time.could.go') },
      },
      inTrash: {
        heading: window.JournalI18n.render('journal.window.transcripts.stretch.copy.heading.this.segment.is.in.the.trash'),
        stretch: ({ bounds, date }) => window.JournalI18n.render('journal.window.transcripts.stretch.removed.range.and.when', [['date_range', String(bounds ?? '')], ...window.JournalFormat.eraseArgs(date)]),
        alone: ({ date }) => window.JournalI18n.render('journal.window.transcripts.stretch.removed.erase.when', window.JournalFormat.eraseArgs(date)),
      },
    };
    const STRETCH_KIND_ORDER = ['audio', 'screen', 'location', 'body', 'imported', 'other'];
    const STRETCH_WHY_ORDER = ['arriving', 'processing', 'import_running', 'whole_day'];
    const STRETCH_MAX_DAYS = 31;

    let stretchDialog = null;
    const stretchButton = document.getElementById('trStretchBtn');

    // A wall time `YYYY-MM-DDTHH:MM[:SS]` as a Date on the browser's clock that
    // reads the same digits, for formatting only.
    function stretchWall(value) {
      const match = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})/.exec(value || '');
      if (!match) return null;
      const [, y, mo, d, h, mi] = match.map(Number);
      return { date: new Date(y, mo - 1, d, h, mi), day: `${match[1]}${match[2]}${match[3]}` };
    }

    const stretchTimeFormat = new Intl.DateTimeFormat(window.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' });

    function stretchTime(at) {
      return stretchTimeFormat.format(at.date);
    }

    function stretchDayWord(at, sourceEnglish = false) {
      return window.JournalI18n.dateInSentence(window.JournalFormat.day(at.day, undefined, { sourceEnglish }), { sourceEnglish });
    }

    // `sat nov 7, 2:05–3:35 PM`, or across days `sat nov 7, 11:00 PM – sun nov 8, 1:10 AM`.
    function stretchBounds(from, to) {
      const a = stretchWall(from);
      const b = stretchWall(to);
      if (!a || !b) return '';
      if (a.day === b.day) {
        return `${stretchDayWord(a)}, ${window.JournalFormat.clockSpan(stretchTime(a), stretchTime(b))}`;
      }
      return `${stretchDayWord(a)}, ${stretchTime(a)} – ${stretchDayWord(b)}, ${stretchTime(b)}`;
    }

    // The bounds sentence's halves: `{day}, {t1}` and `{t2}` on the same day.
    function stretchFromTo(from, to) {
      const a = stretchWall(from);
      const b = stretchWall(to);
      if (!a || !b) return { from: '', to: '' };
      return {
        from: `${stretchDayWord(a)}, ${stretchTime(a)}`,
        to: a.day === b.day ? stretchTime(b) : `${stretchDayWord(b)}, ${stretchTime(b)}`,
      };
    }

    function stretchKindsText(kinds) {
      const words = STRETCH_KIND_ORDER.filter((kind) => kinds.includes(kind)).map((kind) => STRETCH_COPY.kindWords[kind]);
      if (!words.length) return '';
      return renderTranscriptCopy(STRETCH_COPY.kinds, { kinds: listWithAnd(words) });
    }

    function dayAfter(dayKey) {
      const date = new Date(Date.UTC(+dayKey.slice(0, 4), +dayKey.slice(4, 6) - 1, +dayKey.slice(6, 8) + 1));
      return date.toISOString().slice(0, 10).replaceAll('-', '');
    }

    function minutesWall(dayKey, minutes) {
      const clamped = Math.max(0, Math.min(minutes, 24 * 60 - 1));
      const hh = String(Math.floor(clamped / 60)).padStart(2, '0');
      const mm = String(clamped % 60).padStart(2, '0');
      return `${dayKey.slice(0, 4)}-${dayKey.slice(4, 6)}-${dayKey.slice(6, 8)}T${hh}:${mm}`;
    }

    // What the fields say is wrong, before asking the journal.
    function stretchFieldError(from, to) {
      const a = stretchWall(from);
      const b = stretchWall(to);
      if (!a || !b) return null;
      if (b.date <= a.date) return STRETCH_COPY.backwards;
      if (b.date - a.date > STRETCH_MAX_DAYS * 86400000) return STRETCH_COPY.tooLong;
      return null;
    }

    function showStretchDialog(over = range) {
      stretchDialog = {
        from: minutesWall(day, over.start),
        to: browser && over.end === 1440 ? minutesWall(dayAfter(day), 0) : minutesWall(day, over.end),
        plan: null,
        planFor: null,
        state: 'checking',
        error: null,
        timer: null,
        asked: 0,
      };
      deleteDialogSegs = null;
      renderDeleteStep('move');
      deleteModalReturnFocus = browser ? document.activeElement : stretchButton || document.activeElement;
      deleteModalPrevOverflow = document.body.style.overflow;
      deleteSegmentModal.style.display = 'flex';
      document.body.style.overflow = 'hidden';
      deleteSegmentModalBody.querySelector('#trStretchFrom')?.focus();
      previewStretch();
    }

    // Ask the journal what the fields would take; an answer for fields that
    // have changed since is dropped.
    function previewStretch() {
      const dialog = stretchDialog;
      if (!dialog) return;
      const error = stretchFieldError(dialog.from, dialog.to);
      dialog.error = error;
      dialog.plan = null;
      askEraseOriginals(null);
      if (error || !stretchWall(dialog.from) || !stretchWall(dialog.to)) {
        dialog.state = error ? 'invalid' : 'checking';
        renderDeleteStep('move');
        return;
      }
      dialog.state = 'checking';
      const asked = ++dialog.asked;
      const bounds = { from: dialog.from, to: dialog.to };
      renderDeleteStep('move');
      fetch('/app/transcripts/api/stretch/preview', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', accept: 'application/json' },
        body: JSON.stringify({ from: dialog.from, to: dialog.to }),
      })
        .then(async (response) => {
          const answer = await response.json().catch(() => null);
          if (stretchDialog !== dialog || dialog.asked !== asked) return;
          if (!response.ok) {
            const code = answer?.reason_code;
            if (code === 'stretch_backwards') { dialog.error = STRETCH_COPY.backwards; dialog.state = 'invalid'; }
            else if (code === 'stretch_too_long') { dialog.error = STRETCH_COPY.tooLong; dialog.state = 'invalid'; }
            else dialog.state = 'failed';
          } else {
            dialog.plan = answer;
            dialog.planFor = bounds;
            dialog.state = 'ready';
            if (!answer.empty) askEraseOriginals('stretch', bounds);
          }
          renderDeleteStep(deleteSegmentModalBody.dataset.step || 'move');
        })
        .catch(() => {
          if (stretchDialog !== dialog || dialog.asked !== asked) return;
          dialog.state = 'failed';
          renderDeleteStep('move');
        });
    }

    function stretchField(id, label, value) {
      const wrap = deleteDialogElement('label', 'tr-stretch-field');
      wrap.htmlFor = id;
      wrap.append(deleteDialogElement('span', null, label));
      const input = document.createElement('input');
      input.type = 'datetime-local';
      input.step = '60';
      input.id = id;
      input.value = value;
      wrap.append(input);
      return { wrap, input };
    }

    // What was made from the stretch is made again only when it holds more
    // than body data: a briefing never reads body data, so nothing is asked.
    function stretchRemakes(plan) {
      return (plan?.kinds || []).some((kind) => kind !== 'body');
    }

    function stretchStaysList(plan, step) {
      const copy = STRETCH_COPY;
      const whys = new Set((plan?.left_out || []).map((left) => left.why));
      const items = STRETCH_WHY_ORDER.filter((why) => whys.has(why)).map((why) => copy.stays[why]);
      if (step === 'erase' ? plan?.in_trash_after_erase : plan?.in_trash) items.push(copy.stays.in_trash);
      // A stretch of body data alone remakes nothing: it keeps today's line.
      items.push(copy.stays.memories, stretchRemakes(plan) ? copy[step].made : copy[step].madeBody);
      const list = deleteDialogElement('ul', 'tr-delete-segment-list');
      items.forEach((text) => list.append(deleteDialogElement('li', null, text)));
      const nodes = [deleteDialogElement('p', 'tr-delete-lead', copy.staysLead), list];
      if (['arriving', 'processing', 'import_running'].some((why) => whys.has(why))) {
        nodes.push(deleteDialogElement('p', 'tr-delete-stays', copy.inFlight));
      }
      return nodes;
    }

    function renderStretchStep(step) {
      const dialog = stretchDialog;
      if (!dialog) return;
      const copy = STRETCH_COPY[step];
      const erasing = step === 'erase';
      const plan = dialog.state === 'ready' ? dialog.plan : null;
      deleteSegmentModalTitle.textContent = copy.title;
      deleteSegmentModalHeader.classList.toggle('danger', erasing);
      deleteSegmentModalBody.className = erasing ? 'delete-warning' : 'trash-dlg-note';
      deleteSegmentModalBody.dataset.step = step;
      deleteSegmentModalMoveFoot.hidden = erasing;
      deleteSegmentModalEraseFoot.hidden = !erasing;

      const nodes = [];
      if (!erasing) {
        // The fields keep what the owner typed, and focus, across a re-render.
        const focused = document.activeElement?.id;
        const fields = deleteDialogElement('div', 'tr-stretch-fields');
        const from = stretchField('trStretchFrom', STRETCH_COPY.from, dialog.from);
        const to = stretchField('trStretchTo', STRETCH_COPY.to, dialog.to);
        fields.append(from.wrap, to.wrap);
        nodes.push(fields);
        if (dialog.error) {
          const err = deleteDialogElement('p', 'tr-stretch-err', dialog.error);
          err.id = 'trStretchErr';
          to.input.setAttribute('aria-invalid', 'true');
          to.input.setAttribute('aria-describedby', 'trStretchErr');
          nodes.push(err);
        }
        const journalZone = window.JournalClock?.zone?.();
        const browserZone = Intl.DateTimeFormat().resolvedOptions().timeZone;
        if (journalZone && browserZone && journalZone !== browserZone) {
          nodes.push(deleteDialogElement('p', 'tr-delete-stays', renderTranscriptCopy(STRETCH_COPY.zone, { zone: journalZone })));
        }
        // A change makes what the dialog shows no longer what it would take:
        // the answer it showed, and any answer still on its way, are dropped,
        // and neither act is offered until the new bounds have been read.
        const onChange = () => {
          dialog.from = from.input.value;
          dialog.to = to.input.value;
          dialog.asked += 1;
          dialog.plan = null;
          dialog.planFor = null;
          dialog.state = 'checking';
          syncDeleteButtons();
          while (fields.nextSibling) fields.nextSibling.remove();
          deleteSegmentModalBody.append(deleteDialogElement('p', 'tr-stretch-checking', STRETCH_COPY.checking));
          clearTimeout(dialog.timer);
          dialog.timer = setTimeout(previewStretch, 400);
        };
        from.input.addEventListener('input', onChange);
        to.input.addEventListener('input', onChange);
        deleteSegmentModalBody.replaceChildren(...nodes);
        if (focused === 'trStretchFrom') from.input.focus();
        if (focused === 'trStretchTo') to.input.focus();
        nodes.length = 0;
      }
      if (dialog.state === 'checking') {
        nodes.push(deleteDialogElement('p', 'tr-stretch-checking', STRETCH_COPY.checking));
      } else if (dialog.state === 'failed') {
        const line = deleteDialogElement('p', 'tr-stretch-checking');
        const retry = deleteDialogElement('button', 'tr-stretch-retry', STRETCH_COPY.retry);
        retry.type = 'button';
        retry.addEventListener('click', previewStretch);
        line.append(deleteDialogElement('span', null, `${STRETCH_COPY.failed} `), retry);
        nodes.push(line);
      } else if (plan && plan.empty) {
        const left = (plan.left_out || []).length > 0;
        nodes.push(deleteDialogElement('p', 'tr-delete-reach', left ? STRETCH_COPY.emptyLeft : STRETCH_COPY.emptyNone));
        if (left) nodes.push(...stretchStaysList(plan, step));
      } else if (plan) {
        const halves = stretchFromTo(plan.from, plan.to);
        nodes.push(
          deleteDialogElement('p', 'tr-stretch-bounds', renderTranscriptCopy(copy.bounds, halves)),
          deleteDialogElement('p', 'tr-delete-reach', copy.reach),
        );
        const kinds = stretchKindsText(plan.kinds || []);
        if (kinds) nodes.push(deleteDialogElement('p', 'tr-delete-lead', kinds));
        if (erasing && eraseOriginals) nodes.push(eraseOriginals.node);
        dialogImports = Array.isArray(plan.imports) ? plan.imports : [];
        nodes.push(...importLines([{}, {}], step));
        if (stretchRemakes(plan)) {
          nodes.push(deleteDialogElement('p', 'tr-delete-stays tr-stretch-made', copy.madeChanges));
        }
        nodes.push(...stretchStaysList(plan, step));
      }
      if (erasing) deleteSegmentModalBody.replaceChildren(...nodes);
      else deleteSegmentModalBody.append(...nodes);
    }

    function stretchReceipt(kind, fill = {}, buttons = []) {
      const copy = STRETCH_COPY.receipt[kind];
      const settled = kind === 'moved' || kind === 'recovered' || kind === 'erased';
      const notice = {
        app: 'memories',
        icon: settled ? (kind === 'recovered' ? 'undo-2' : 'trash-2') : 'triangle-alert',
        title: renderTranscriptCopy(copy.title, fill),
        dismissible: true,
        buttons,
      };
      if (copy.message && (kind !== 'moved' || fill.date)) notice.message = renderTranscriptCopy(copy.message, fill);
      if (fill.message) notice.message = fill.message;
      if (settled) notice.autoDismiss = 10000;
      window.AppServices.notifications.show(notice);
    }

    // The receipt's recover is the trash page's recover of the stretch, whole.
    function stretchRecoverClick(stretch, bounds, segDay) {
      return async function () {
        const result = await recoverFromTrash([stretch.id], ctx.write);
        if (!result) return;
        if (result.kind !== 'recovered') {
          const why = (reason) => result.failed.some((row) => row.reason === reason);
          if (why('import_in_trash')) stretchReceipt('recoverBlocked', {}, [openTrashButton()]);
          else if (why('stretch_finishing')) stretchReceipt('recoverFinishing', {}, [openTrashButton()]);
          else if (result.failed.length && !(await waitsInTrash(stretch.id))) {
            // An earlier press brought it back, or it was erased since.
            stretchReceipt('recoverBlocked', { message: TRASH_COPY.receipt.noAnswerRecover.message });
          } else trashReceipt(result.kind, {}, result.kind === 'recoverFailed' ? [openTrashButton()] : []);
          return;
        }
        stretchReceipt('recovered', { bounds });
        reloadAfterStretch(segDay);
      };
    }

    // Whether the trash still lists a stretch. Without an answer, the refusal
    // that made the page ask stands.
    async function waitsInTrash(id) {
      try {
        const { items = [], stopped = [] } = await window.apiJson('/app/settings/api/trash', { fresh: true, scope: 'shell' });
        return [...items, ...stopped].some((row) => row.id === id);
      } catch {
        return true;
      }
    }

    // The day's lists read again: what the stretch took has left them.
    function reloadAfterStretch(segDay) {
      if (!stillOn(segDay)) return;
      if (browser) {
        // Only the day says what a stretch took, so what is open stays unless
        // it went, and a day that can't be read says so.
        readDayAgain(true, loadDayData);
        return;
      }
      if (selectedSegment) clearSegmentSelection();
      loadDayData();
      loadLocationData();
      refreshSegmentIndicators();
    }

    // Send what the owner typed: the journal plans again at confirm, and the
    // receipt shows what it took.
    async function performStretchDelete(asked, erase, backups) {
      const segDay = day;
      // A stretch has no one address to read back, and asking again could take
      // more than the owner saw. So only the answer says what became of it.
      const { state, value: data, error } = await changeTrash({
        write: ctx.write,
        subject: `stretch ${asked.from} ${asked.to}`,
        kind: 'delete-stretch',
        url: '/app/transcripts/api/stretch/delete',
        body: { from: asked.from, to: asked.to, erase, ...(erase ? { backups: backups.chosen } : {}) },
        refused: [400, 'stretch_empty'],
      });
      if (state === 'dropped') return;
      if (error?.reasonCode === 'stretch_empty') {
        stretchReceipt('empty');
        return;
      }
      if (state !== 'saved' || data?.success !== true || !data.stretch) {
        trashReceipt(unmovedKind(state, erase));
        return;
      }
      const bounds = stretchBounds(data.stretch.from, data.stretch.to);
      reloadAfterStretch(segDay);
      // `erased` is only about what could be moved, also when that is nothing.
      const refused = Array.isArray(data.refused) ? data.refused.length : 0;
      // An import or another delete held some of it: again now would meet it again.
      const waiting = refused > 0 && data.refused.some((entry) => entry.reason === 'source_importing');
      const rest = waiting ? { message: STRETCH_COPY.waits } : {};
      if (refused && data.moved === 0) {
        const waits = importingNote(waiting ? 'source_importing' : '', erase);
        if (erase) stretchReceipt('empty', { message: TRASH_COPY.receipt.eraseRefused.message, ...waits });
        else trashReceipt('moveRefused', waits);
        return;
      }
      if (erase && data.erased === true) {
        if (refused) stretchReceipt('partErased', { bounds, ...rest });
        else stretchReceipt('erased', { bounds, message: backups.clause });
        return;
      }
      if (erase) {
        trashReceipt('eraseFailed', {}, [openTrashButton()]);
        return;
      }
      stretchReceipt(refused ? 'partMoved' : 'moved', { bounds, date: trashEraseDate(data.erase_at), ...rest }, [
        { label: TRASH_COPY.buttons.recover, onClick: stretchRecoverClick(data.stretch, bounds, segDay) },
        openTrashButton(),
      ]);
    }

    // The day may still list an entry that disappeared before its detail arrived.
    function showSelectedTrash(seg, trash) {
      closeOpenImageModal?.();
      currentSegmentAbort?.abort();
      const keep = row => row.stream !== seg.stream || row.key !== seg.key;
      if (deleteDialogSegs?.some(row => !keep(row))) closeDeleteSegmentModal(false);
      if (stretchDialog) {
        clearTimeout(stretchDialog.timer);
        previewStretch();
      }
      resetSegmentSelection();
      allSegments = allSegments.filter(keep);
      locationSegments = locationSegments.filter(keep);
      trashLink = { stream: seg.stream, key: seg.key, trash };
      if (browser) {
        browser.sync('receipt');
      } else {
        buildZoomSegments();
        refreshSegmentIndicators();
        panel.innerHTML = segmentInTrashHtml(trash);
        panel.querySelector('[data-open-trash]')?.addEventListener('click', goToSettingsTrash);
      }
    }

    async function showSegmentInTrash(stream, key) {
      const link = { stream, key, pending: !!stream };
      trashLink = link;
      browser?.sync('receipt');
      if (!stream) return;
      try {
        const data = await dayRead(`/app/transcripts/api/segment/${day}/${encodeURIComponent(stream)}/${encodeURIComponent(key)}`);
        link.trash = data?.trash;
      } catch (error) {
        link.failed = error.status !== 404;
      }
      if (link !== trashLink || selectedSegment) return;
      link.pending = false;
      if (browser) {
        browser.sync('receipt');
      } else if (link.trash) {
        panel.innerHTML = segmentInTrashHtml(link.trash);
        panel.querySelector('[data-open-trash]')?.addEventListener('click', goToSettingsTrash);
      }
    }

    // A segment the page was opened at that waits in the trash.
    function segmentInTrashHtml(trash) {
      const date = trashEraseDate(trash.erase_at);
      const desc = trash.stretch
        ? renderTranscriptCopy(STRETCH_COPY.inTrash.stretch, { bounds: stretchBounds(trash.stretch.from, trash.stretch.to), date })
        : renderTranscriptCopy(STRETCH_COPY.inTrash.alone, { date });
      const label = document.createElement('span');
      label.textContent = TRASH_COPY.buttons.openTrash;
      return window.SurfaceState.empty({
        icon: window.ConveyIcons.svg('trash-2'),
        heading: STRETCH_COPY.inTrash.heading,
        desc,
        action: `<button type="button" class="btn-secondary" data-open-trash>${label.innerHTML}</button>`,
      });
    }

    if (stretchButton) {
      const label = stretchButton.querySelector('[data-stretch-label]');
      if (label) label.textContent = STRETCH_COPY.button;
      const icon = stretchButton.querySelector('[data-stretch-icon]');
      if (icon && window.ConveyIcons) icon.innerHTML = window.ConveyIcons.svg('trash-2');
      stretchButton.addEventListener('click', () => showStretchDialog());
      syncStretchButton();
    }

    // Shown once the day has loaded, on a day with anything listed.
    // Called from the day's load, which can run before this block does, so it
    // reads nothing declared here.
    function syncStretchButton() {
      const button = document.getElementById('trStretchBtn');
      if (!button) return;
      const shown = dayLoad === 'ready' && (allSegments.length > 0 || locationSegments.length > 0);
      button.hidden = !shown;
      // After a stretch delete, focus returns here once the reloaded day shows it.
      if (shown && button.dataset.focusOnShow) {
        delete button.dataset.focusOnShow;
        if (focusLeft()) button.focus();
      }
      if (day) {
        const label = window.JournalI18n.render('journal.window.transcripts.stretch.delete.start.label', [
          ['day', window.JournalI18n.dateInSentence(window.JournalFormat.day(day))],
        ]);
        button.setAttribute('aria-label', label);
      }
    }

    function sortSegmentsByKey() {
      allSegments.sort((a, b) => a.key.localeCompare(b.key));
    }

    function refreshSegmentIndicators() {
      return dayFetch(`/app/transcripts/api/ranges/${day}`)
        .then(r => r.ok ? r.json() : Promise.reject(window.JournalI18n.render('journal.window.transcripts.window.explanation.failed.to.fetch.ranges')))
        .then(data => {
          drawDayIndicators(data, allSegments);
          dimLeftOut();
          renderBodyEvents(dayBodyWindow);
          renderLegend();
          renderLatest();
        })
        .catch(() => {
          // Range indicators may be stale, but the main segment state is already updated.
        });
    }

    function trashReceipt(kind, fill = {}, buttons = []) {
      const copy = TRASH_COPY.receipt[kind];
      const settled = kind === 'moved' || kind === 'recovered' || kind === 'erased';
      const notice = {
        app: 'memories',
        icon: settled ? (kind === 'recovered' ? 'undo-2' : 'trash-2') : 'triangle-alert',
        title: renderTranscriptCopy(copy.title, fill),
        dismissible: true,
        buttons,
      };
      if (copy.message && (kind !== 'moved' || fill.date)) notice.message = renderTranscriptCopy(copy.message, fill);
      if (fill.message) notice.message = fill.message;
      // A refused or failed card stays until the owner dismisses it.
      if (settled) notice.autoDismiss = 10000;
      window.AppServices.notifications.show(notice);
    }

    function openTrashButton() {
      return { label: TRASH_COPY.buttons.openTrash, onClick: goToSettingsTrash };
    }

    // The day something erases, on the journal's own clock. `eraseArgs` words it.
    function trashEraseDate(eraseAt) {
      const instant = new Date(eraseAt);
      if (!eraseAt || Number.isNaN(instant.getTime())) return '';
      return window.JournalClock
        ? window.JournalClock.dayKey(instant)
        : `${instant.getFullYear()}${String(instant.getMonth() + 1).padStart(2, '0')}${String(instant.getDate()).padStart(2, '0')}`;
    }

    // What was deleted leaves Memories at once. The day is then read again for
    // its groups and previews, and for anything else that changed with it.
    function dropFromBrowser(segs) {
      const gone = new Set(segs.map(segmentChoiceId));
      const keep = seg => !gone.has(segmentChoiceId(seg));
      const wasOpen = Boolean(selectedSegment) && !keep(selectedSegment);
      allSegments = allSegments.filter(keep);
      locationSegments = locationSegments.filter(keep);
      dropPicks(segs);
      if (wasOpen) {
        closeOpenImageModal?.();
        currentSegmentAbort?.abort();
        resetSegmentSelection();
        browser.gone();
      } else browser.sync('refresh');
      readDayAgain(true);
    }

    function dropDeletedSegment(seg) {
      if (browser) {
        dropFromBrowser([seg]);
        return;
      }
      const wasOpen = isOpenSegment(seg);
      if (seg.locationRow) {
        locationSegments = locationSegments.filter(s => s.key !== seg.key || s.stream !== seg.stream);
        if (wasOpen) clearSegmentSelection();
        else refreshUnselectedLocation(null);
        return;
      }
      allSegments = allSegments.filter(s => s.key !== seg.key || s.stream !== seg.stream);
      dropPicks([seg]);
      if (wasOpen) clearSegmentSelection();
      else if (seg.item) refreshUnselectedLocation(null, true);
      buildZoomSegments();
      refreshSegmentIndicators();
    }

    function isOpenSegment(seg) {
      return Boolean(selectedSegment && seg && selectedSegment.key === seg.key && selectedSegment.stream === seg.stream
        && Boolean(selectedSegment.locationRow) === Boolean(seg.locationRow));
    }

    // The receipt for a delete that nothing shows was made.
    function unmovedKind(state, erase) {
      if (state === 'not_sent') return 'notSent';
      if (state === 'refused' || state === 'denied') return erase ? 'eraseRefused' : 'moveRefused';
      return erase ? 'noAnswerErase' : 'noAnswerMove';
    }

    // Moves the segment to the trash, or erases it now. Only an answer the
    // journal gives before it touches anything means nothing changed. After
    // any other, the segment's own page says whether it's in the trash.
    async function performDeleteSegment(seg, erase, backups) {
      const segDay = day;
      const url = `/app/transcripts/api/segment/${segDay}/${seg.stream}/${seg.key}`;
      let waiting = null;
      const readBack = async () => {
        const read = await window.apiJson(url, { fresh: true, scope: 'shell' });
        waiting = read?.trash || null;
        return read;
      };
      const { state, value, error } = await changeTrash({
        write: ctx.write,
        subject: url,
        kind: 'delete',
        url,
        method: 'DELETE',
        body: erase ? { erase: true, backups: backups.chosen } : null,
        refused: [400, 'segment_delete_held'],
        ...(erase ? {} : { check: readBack, shown: (read) => Boolean(read?.trash?.id) }),
      });
      if (state === 'dropped') return { kind: 'noAnswer' };
      const data = value || (waiting && { success: true, trash: waiting });
      if (state !== 'saved' || data?.success !== true) {
        const kind = unmovedKind(state, erase);
        const refused = kind === 'moveRefused' || kind === 'eraseRefused';
        trashReceipt(kind, refused ? importingNote(error?.payload?.key, erase) : {});
        return { kind: refused ? 'refused' : 'noAnswer', key: error?.payload?.key };
      }

      if (stillOn(segDay)) dropDeletedSegment(seg);
      if (data.erased === true) {
        trashReceipt('erased', { message: backups.clause });
        return { kind: 'erased' };
      }
      if (data.erase_failed === true) {
        trashReceipt('eraseFailed', {}, [openTrashButton()]);
        return { kind: 'eraseFailed' };
      }
      const trashId = data.trash?.id;
      const recoverCopy = { receipt: TRASH_COPY.receipt, buttons: TRASH_COPY.buttons };
      trashReceipt('moved', { date: trashEraseDate(data.trash?.erase_at) }, [
        { label: TRASH_COPY.buttons.recover, onClick: segmentRecoverClick(trashId, seg, segDay, recoverCopy) },
        openTrashButton(),
      ]);
      return { kind: 'moved' };
    }

    // The receipt's recover is the trash page's recover: the same files go back.
    async function recoverFromReceipt(trashId, seg, segDay) {
      const result = await recoverFromTrash([trashId], ctx.write, () => listedAgain([seg], segDay));
      if (!result) return;
      if (result.kind === 'recovered') restoreDeletedSegment(seg, segDay);
      trashReceipt(result.kind, {}, result.kind === 'recoverFailed' ? [openTrashButton()] : []);
    }

    // Put a segment back only on the day it was deleted from; the owner may have
    // moved on to another day, where the same key names a different segment.
    function restoreDeletedSegment(seg, segDay) {
      if (!seg || !stillOn(segDay)) return;
      if (browser) {
        readDayAgain();
        return;
      }
      if (seg.locationRow) {
        if (!locationSegments.some(existing => existing.key === seg.key && existing.stream === seg.stream)) {
          locationSegments.push(seg);
          locationSegments.sort((a, b) => a.start.localeCompare(b.start) || a.stream.localeCompare(b.stream) || a.key.localeCompare(b.key));
        }
        if (!selectedSegment) {
          refreshUnselectedLocation(null);
        }
        return;
      }
      if (!allSegments.some(existing => existing.key === seg.key && existing.stream === seg.stream)) {
        allSegments.push(seg);
        sortSegmentsByKey();
        if (seg.item) refreshUnselectedLocation(null, true);
      }
      buildZoomSegments();
      refreshSegmentIndicators();
    }

    ctx.global('closeDeleteSegmentModal', closeDeleteSegmentModal);
    ctx.global('confirmDeleteSegment', confirmDeleteSegment);
    ctx.global('selectLocationSegment', selectLocationSegment);

    // Clear selection and reset UI state without modifying browser history
    function resetSegmentSelection() {
      closeSpeakerPicker({ restoreFocus: false });
      stopAnalyzePoller();
      trashLink = null;
      selectedSegment = null;
      linkedMoment = null;
      left = null;
      segmentPicker.value = '';
      segmentData = null;
      currentVideoFiles = {};
      currentImageFiles = {};
      activeTab = null;
      inFlightSegmentRequest = null;
      tabPanes = {};
      tabEntryCounts = {};
      screenDecoded = false;
      frameCapture.clear();
      allScreenFrames = [];
      currentFrameIndex = -1;

      // Stop and clear audio player reference and transient retarget state
      stopAllAudioIn(panel);
      retargetUiState.clear();
      paneSpeechReceipt = null;

      // Hide delete button
      deleteBtn.classList.remove('visible');

      // Reset UI
      titleEl.textContent = window.JournalI18n.render('journal.window.transcripts.visible.text.transcripts');
      titleEl.removeAttribute('title');
      if (copyStreamBtn) copyStreamBtn.style.display = 'none';
      rangeText.textContent = '';
      tabsContainer.innerHTML = '';
      tabsContainer.classList.remove('visible');
      clearDamagedNotice();
      warningNotice.classList.remove('visible');
      refreshUnselectedLocation(window.SurfaceState.empty({
        icon: window.ConveyIcons.svg('clock'),
        heading: window.JournalI18n.render('journal.window.transcripts.owner.heading.your.day.at.a.glance'),
        desc: window.JournalI18n.render('journal.window.transcripts.owner.desc.pick.part.of.the.day.on')
      }));

      // Clear active state in zoom view
      zoomSegments.querySelectorAll('.tr-zoom-pill').forEach(pill => {
        pill.classList.remove('tr-active');
      });
      updateMomentBar();
    }

    function clearSegmentSelection() {
      resetSegmentSelection();
      if (browser) {
        browser.back();
        return;
      }
      ctx.history.replace(window.location.pathname + (showFilter === 'everything' ? '' : `?show=${showFilter}`));
    }

    // ----- Select mode: several segments of this range, deleted together -----
    function segPickRange(seg) {
      if (transactionTime(seg)) return transactionTime(seg);
      if (seg.item && !isDateOnlyImport(seg)) return importItemWhen(seg);
      // A screenshot is a moment, so its time alone. So is a location entry.
      if (seg.locationRow || isScreenshotsStream(seg.stream)) return readerClock(seg.start);
      return renderTranscriptCopy(TRASH_COPY.pickRange, { start: readerClock(seg.start), end: readerClock(seg.end) });
    }

    function segPickNoteKey(key, erase) {
      if (key === 'busy') return 'busy';
      if (key === 'importing') return erase ? 'eraseImporting' : 'importing';
      if (key === 'source_importing') return erase ? 'eraseSourceImporting' : 'sourceImporting';
      return erase ? 'eraseOther' : 'other';
    }

    // What a refused card says when an import is why: that it is, and to try again after.
    function importingNote(key, erase) {
      return ['importing', 'source_importing'].includes(key) ? { message: TRASH_COPY.notes[segPickNoteKey(key, erase)] } : {};
    }

    // One row per segment in this range, in the picker's order: its time and its
    // stream, and the note a refused one carries.
    function segPickRow(seg) {
      const id = segmentChoiceId(seg);
      const row = deleteDialogElement('label', 'trash-row');
      const box = document.createElement('input');
      box.type = 'checkbox';
      box.checked = segPick.chosen.has(id);
      box.dataset.pick = id;
      box.addEventListener('change', () => setSegPicked(seg, box.checked));
      const body = deleteDialogElement('span', 'trash-row-body');
      const line = deleteDialogElement('span', 'removal-line');
      line.append(
        deleteDialogElement('span', 'removal-what removal-time', segPickRange(seg)),
        deleteDialogElement('span', 'removal-qual', isGlowSegment(seg) ? glowHeaderTitle(seg) : (importItemLabel(seg) || humanizeStreamName(seg.stream))),
      );
      body.append(line);
      const note = segPick.notes.get(id);
      if (note) body.append(deleteDialogElement('span', 'tr-pick-note', TRASH_COPY.notes[note] || TRASH_COPY.notes.other));
      row.append(box, body);
      return row;
    }

    function paintSegPickBar() {
      const count = segPick.chosen.size;
      pickIdle.hidden = count > 0;
      pickSome.hidden = count === 0;
      pickAll.checked = false;
      pickAllLabel.textContent = TRASH_COPY.selectAll;
      pickCount.textContent = renderTranscriptCopy(TRASH_COPY.selected, { n: count });
      pickDelete.textContent = TRASH_COPY.delete;
      pickDoneIdle.textContent = TRASH_COPY.done;
      pickDoneSome.textContent = TRASH_COPY.done;
    }

    // Runs with every rebuild of the detail column. Moving the window keeps the
    // chosen segments still in the range and drops the rest.
    function renderSegPick(filtered) {
      if (browser) return;
      selectBtn.textContent = TRASH_COPY.select;
      selectBtn.hidden = filtered.length === 0;
      if (!segPick.on) return;
      const inRange = new Set(filtered.map(segmentChoiceId));
      [...segPick.chosen.keys()].forEach((id) => {
        if (!inRange.has(id)) {
          segPick.chosen.delete(id);
          segPick.notes.delete(id);
        }
      });
      pickList.replaceChildren(...filtered.map(segPickRow));
      paintSegPickBar();
    }

    function setSegsPicked(segs, picked) {
      const focused = railFocus();
      const targetPicked = Boolean(picked);
      for (const seg of segs) {
        const id = segmentChoiceId(seg);
        const wasPicked = segPick.chosen.has(id);
        if (targetPicked) segPick.chosen.set(id, seg);
        else segPick.chosen.delete(id);
        if (wasPicked !== targetPicked) {
          segPick.notes.delete(id);
        }
      }
      buildZoomSegments();
      restoreRailFocus(focused);
    }

    function setSegPicked(seg, picked) {
      setSegsPicked([seg], picked);
    }

    function toggleSegPick(seg) {
      setSegPicked(seg, !segPick.chosen.has(segmentChoiceId(seg)));
    }

    function setSegPickMode(on) {
      segPick.on = on;
      segPick.chosen.clear();
      segPick.notes.clear();
      if (browser) {
        browser.sync('pick');
        settleDay();
        return;
      }
      contentEl.classList.toggle('tr-picking', on);
      pickPanel.hidden = !on;
      if (!on) pickList.replaceChildren();
      buildZoomSegments();
    }

    function enterSegPick() {
      setSegPickMode(true);
      pickBar.focus();
    }

    function exitSegPick() {
      setSegPickMode(false);
      selectBtn.focus();
    }

    // What a delete took is no longer chosen, and select mode ends with the last
    // of it. Anything the owner chose meanwhile stays chosen.
    function dropPicks(segs) {
      const took = segs.map(segmentChoiceId).filter((id) => segPick.chosen.delete(id));
      took.forEach((id) => segPick.notes.delete(id));
      // A day read meanwhile may have taken the last of them already.
      if (segPick.chosen.size || !(took.length || (browser && segPick.on))) return;
      const left = focusLeft();
      setSegPickMode(false);
      if (!left) return;
      if (browser) browser.focusFoot();
      else selectBtn.focus();
    }

    // What a delete left says why, if it is still chosen.
    function notePicks(refused, erase) {
      refused.forEach(({ seg, key }) => {
        const id = segmentChoiceId(seg);
        if (segPick.chosen.has(id)) segPick.notes.set(id, segPickNoteKey(key, erase));
      });
      if (browser) browser.sync('pick');
      else buildZoomSegments();
    }

    function chosenSegments() {
      return filterSegmentsInRange().filter((seg) => segPick.chosen.has(segmentChoiceId(seg)));
    }

    // The size is the sum only when every chosen segment's size is known, and
    // the page knows only the open segment's.
    function knownSegmentBytes(seg) {
      if (!isOpenSegment(seg) || !segmentData?.media_sizes) return null;
      return mediaBytes(segmentData.media_sizes);
    }

    function mediaBytes(sizes) {
      return Object.values(sizes || {}).reduce((sum, size) => sum + (Number(size) || 0), 0);
    }

    // The set's own dialog: the day, up to five segments by time and stream, and
    // what moves, as the union of what each segment holds. Never a time span.
    function renderDeleteSetStep(segs, step) {
      const erasing = step === 'erase';
      const copy = TRASH_COPY.set;
      deleteSegmentModalTitle.textContent = renderTranscriptCopy(erasing ? copy.eraseTitle : copy.moveTitle, { n: segs.length });
      deleteSegmentModalHeader.classList.toggle('danger', erasing);
      deleteSegmentModalBody.className = erasing ? 'delete-warning' : 'trash-dlg-note';
      deleteSegmentModalBody.dataset.step = step;
      deleteSegmentModalMoveFoot.hidden = erasing;
      deleteSegmentModalEraseFoot.hidden = !erasing;

      const meta = deleteDialogElement('p', 'tr-delete-segment-meta trash-dlg-meta');
      meta.append(deleteDialogElement('strong', null, window.JournalI18n.dateInSentence(window.JournalFormat.day(day))));
      const shown = deleteDialogElement('ul', 'trash-set-list');
      segs.slice(0, 5).forEach((seg) => {
        const item = deleteDialogElement('li');
        item.append(deleteDialogElement('strong', null, segPickRange(seg)), deleteDialogElement('span', null, ` · ${isGlowSegment(seg) ? glowHeaderTitle(seg) : (importItemLabel(seg) || humanizeStreamName(seg.stream))}`));
        shown.append(item);
      });
      if (segs.length > 5) shown.append(deleteDialogElement('li', 'trash-set-more', renderTranscriptCopy(copy.more, { n: segs.length - 5 })));

      const parts = segmentParts(segs, segs.some(holdsLocation));
      const list = deleteDialogElement('ul', 'tr-delete-segment-list');
      parts.forEach((part) => list.append(deleteDialogElement('li', null, TRASH_COPY.parts[part] || part)));

      deleteSegmentModalBody.replaceChildren(
        meta,
        shown,
        deleteDialogElement('p', 'tr-delete-reach', erasing ? copy.eraseReach : copy.moveReach),
        ...importLines(segs, step),
        ...(erasing && eraseOriginals ? [eraseOriginals.node] : []),
        deleteDialogElement('p', 'tr-delete-lead', erasing ? copy.eraseLead : copy.moveLead),
        list,
        ...glowDialogNodes(segs, step),
        deleteDialogElement('p', 'tr-delete-stays', erasing ? copy.eraseStays : copy.moveStays),
        deleteDialogElement('p', 'tr-delete-found', erasing ? copy.eraseFound : copy.moveFound),
        ...(segs.some((seg) => isPhotosLibraryStream(seg.stream))
          ? [deleteDialogElement('p', 'tr-delete-photo-library', TRASH_COPY.photoLibraryStays)]
          : []),
        ...(segs.some((seg) => isFolderSegment(seg))
          ? [deleteDialogElement('p', 'tr-delete-folder-stays', TRASH_COPY.folderStays)]
          : []),
        ...(segs.some((seg) => isBlueskyStream(seg.stream))
          ? [deleteDialogElement('p', 'tr-delete-social-stays', TRASH_COPY.socialStays)]
          : []),
      );
      const sizes = segs.map(knownSegmentBytes);
      const total = sizes.every((bytes) => bytes !== null) ? sizes.reduce((sum, bytes) => sum + bytes, 0) : 0;
      if (!erasing && total > 0) {
        deleteSegmentModalBody.append(deleteDialogElement('p', 'tr-delete-segment-size trash-dlg-size', renderTranscriptCopy(copy.size, { size: formatSize(total) })));
      }
    }

    function setTrashReceipt(copy, fill = {}, buttons = [], options = {}) {
      const notice = {
        app: 'memories',
        icon: options.icon || (options.settled ? 'trash-2' : 'triangle-alert'),
        title: renderTranscriptCopy(copy.title, fill),
        dismissible: true,
        buttons,
      };
      const message = options.message !== undefined ? options.message : copy.message && renderTranscriptCopy(copy.message, fill);
      if (message) notice.message = message;
      if (options.settled) notice.autoDismiss = 10000;
      window.AppServices.notifications.show(notice);
    }

    // One chosen uses the single delete; several, the set's. All done leaves
    // select mode; what was refused stays chosen, with its note.
    async function performPickDelete(segs, erase, backups) {
      if (segs.length === 1) {
        const segDay = day;
        const outcome = await performDeleteSegment(segs[0], erase, backups);
        if (outcome.kind === 'refused' && stillOn(segDay)) notePicks([{ seg: segs[0], key: outcome.key }], erase);
        return;
      }
      await performDeleteSegmentSet(segs, erase, backups);
    }

    async function performDeleteSegmentSet(segs, erase, backups) {
      const segDay = day;
      const R = TRASH_COPY.setReceipt;
      const n = segs.length;
      const segments = segs.map((seg) => ({ day: segDay, stream: seg.stream, key: seg.key }));
      const { state, value: answer } = await changeTrash({
        write: ctx.write,
        subject: `segments ${JSON.stringify(segments)}`,
        kind: 'delete-segments',
        url: '/app/transcripts/api/segments/delete',
        body: { segments, ...(erase ? { erase: true, backups: backups.chosen } : {}) },
        refused: [400],
      });
      if (state === 'dropped') return;
      if (state === 'refused' || state === 'denied') {
        setTrashReceipt(erase ? R.noneErased : R.noneMoved, {}, [], { message: erase ? '' : R.noneStill(n) });
        return;
      }
      if (!Array.isArray(answer?.done) || !Array.isArray(answer.failed)) {
        setTrashReceipt(R[unmovedKind(state, erase)]);
        return;
      }
      const find = (ref) => segs.find((seg) => ref && seg.stream === ref.stream && seg.key === ref.key);
      const done = answer.done.map((entry) => ({ seg: find(entry.segment), entry })).filter((item) => item.seg);
      const failed = answer.failed.map((entry) => ({ seg: find(entry.segment), key: entry.key })).filter((item) => item.seg);

      // What moved leaves the timeline, the detail column and the list at once.
      if (stillOn(segDay)) {
        if (browser) {
          if (done.length) dropFromBrowser(done.map(({ seg }) => seg));
          notePicks(failed, erase);
        } else {
          const gone = new Set(done.map(({ seg }) => segmentChoiceId(seg)));
          allSegments = allSegments.filter((seg) => !gone.has(segmentChoiceId(seg)));
          dropPicks(done.map(({ seg }) => seg));
          if (done.some(({ seg }) => isOpenSegment(seg))) clearSegmentSelection();
          else if (done.some(({ seg }) => seg.item)) refreshUnselectedLocation(null, true);
          notePicks(failed, erase);
          refreshSegmentIndicators();
        }
      }

      const k = failed.length;
      const openTrash = openTrashButton();
      if (erase) {
        const erased = done.filter(({ entry }) => entry.erased === true).length;
        if (erased === n) {
          setTrashReceipt(R.erased, { n }, [], backups.clause ? { settled: true, message: backups.clause } : { settled: true });
        } else if (erased) {
          setTrashReceipt(R.partErased, { done: erased, n }, [openTrash], { message: R.partErasedMessage(n - erased) });
        } else {
          setTrashReceipt(R.noneErased, {}, [openTrash], { message: R.noneErasedMessage(n) });
        }
        return;
      }
      const moved = done.filter(({ entry }) => entry.trash?.id);
      const recoverCopy = {
        receipt: TRASH_COPY.receipt,
        buttons: TRASH_COPY.buttons,
        setReceipt: TRASH_COPY.setReceipt,
      };
      const recover = { label: TRASH_COPY.buttons.recover, onClick: setRecoverClick(moved, segDay, recoverCopy) };
      if (!k) {
        const earliest = moved.map(({ entry }) => entry.trash.erase_at).filter(Boolean).sort((a, b) => new Date(a) - new Date(b))[0];
        const date = trashEraseDate(earliest);
        setTrashReceipt(R.moved, { n, date }, [recover, openTrash], { settled: true, message: date ? undefined : '' });
      } else if (done.length) {
        setTrashReceipt(R.partMoved, { done: done.length, n }, [recover, openTrash], { message: R.still(k) });
      } else {
        setTrashReceipt(R.noneMoved, {}, [], { message: R.noneStill(k) });
      }
    }

    // Recover on a set's card brings back only what moved, each to its place.
    async function recoverSetFromReceipt(moved, segDay) {
      const R = TRASH_COPY.setReceipt;
      const ids = moved.map(({ entry }) => entry.trash.id);
      const one = ids.length === 1;
      const result = await recoverFromTrash(ids, ctx.write, () => listedAgain(moved.map(({ seg }) => seg), segDay));
      if (!result) return;
      if (result.kind === 'notSent' || result.kind === 'noAnswerRecover') {
        if (one) trashReceipt(result.kind);
        else setTrashReceipt(R[result.kind]);
        return;
      }
      const back = moved.filter(({ entry }) => result.back.includes(entry.trash.id));
      if (!browser) back.forEach(({ seg }) => restoreDeletedSegment(seg, segDay));
      else if (back.length && stillOn(segDay)) readDayAgain();
      if (back.length && back.length === ids.length) {
        if (one) trashReceipt('recovered');
        else setTrashReceipt(R.recovered, { n: ids.length }, [], { settled: true, icon: 'undo-2' });
      } else if (back.length) {
        const others = ids.length - back.length;
        setTrashReceipt(R.partRecovered, { done: back.length, n: ids.length }, [openTrashButton()], { message: R.partRecoveredMessage(others) });
      } else if (one) {
        trashReceipt('recoverFailed', {}, [openTrashButton()]);
      } else {
        setTrashReceipt(R.recoverFailed, {}, [openTrashButton()]);
      }
    }

    selectBtn.addEventListener('click', enterSegPick);
    pickDoneIdle.addEventListener('click', exitSegPick);
    pickDoneSome.addEventListener('click', exitSegPick);
    pickAll.addEventListener('change', () => {
      filterSegmentsInRange().forEach((seg) => segPick.chosen.set(segmentChoiceId(seg), seg));
      buildZoomSegments();
      // The strip just swapped away the control that had focus.
      pickDelete.focus();
    });
    pickDelete.addEventListener('click', () => {
      const segs = chosenSegments();
      if (segs.length) showDeleteSegmentModal(segs);
    });

    // Delete segment handler
    deleteBtn.addEventListener('click', () => {
      showDeleteSegmentModal();
    });

    noticeHooks = {
      recoverSegment: recoverFromReceipt,
      recoverSet: recoverSetFromReceipt,
      shown: () => day,
    };
    transcriptHooks = noticeHooks;

    return {
      // The day on the page stays until the next one is read.
      async update(params, move) {
        const next = params && params.day;
        const data = next && next !== day ? await move.read(dayURL(next)) : null;
        if (!move.commit() || !data) return;
        reportTranscriptsReady = ctx.ready;
        changeDay(next, data);
      }
    };
  }
})();
