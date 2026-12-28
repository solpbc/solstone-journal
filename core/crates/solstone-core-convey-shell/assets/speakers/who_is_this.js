// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';

  const COPY = {
    SHEET_TITLE: 'SPK_SHEET_TITLE',
    SHELF_CANDIDATES: 'SPK_SHELF_CANDIDATES',
    SHELF_NO_EVIDENCE: 'SPK_SHELF_NO_EVIDENCE',
    SHELF_MENTIONS: 'SPK_SHELF_MENTIONS',
    ANCHOR: 'SPK_ANCHOR',
    ANCHOR_HAS_VOICE: 'SPK_ANCHOR_HAS_VOICE',
    SEARCH_LABEL: 'SPK_SEARCH_LABEL',
    SEARCH_PLACEHOLDER: 'SPK_SEARCH_PLACEHOLDER',
    THIS_IS_ME: 'SPK_THIS_IS_ME',
    THIS_IS_ME_GUIDANCE: 'SPK_THIS_IS_ME_GUIDANCE',
    NEAR_MATCH_BAND: 'SPK_NEAR_MATCH_BAND',
    KEEP_SEPARATE_CONFIRM: 'SPK_KEEP_SEPARATE_CONFIRM',
    PREVIEW_BODY_FRESH: 'SPK_PREVIEW_BODY_FRESH',
    PREVIEW_BACK: 'SPK_PREVIEW_BACK',
    RECEIPT_UNDO: 'SPK_RECEIPT_UNDO',
    UNDO_DONE: 'SPK_UNDO_DONE',
    EXIT_NOT_PERSON: 'SPK_EXIT_NOT_PERSON',
    EXIT_OFF_LIST: 'SPK_EXIT_OFF_LIST',
    CLOSE: 'SPK_WHO_CLOSE',
    NOT_PERSON_DONE: 'SPK_NOT_PERSON_DONE',
    OFF_LIST_DONE: 'SPK_OFF_LIST_DONE',
    ACTION_WHO_IS_THIS: 'SPK_ACTION_WHO_IS_THIS',
    LOAD_ERROR: 'SPK_LOAD_ERROR',
    SEARCH_ERROR: 'SPK_SEARCH_ERROR',
    CHECK_NAME_ERROR: 'SPK_CHECK_NAME_ERROR',
    SAMPLE_UNAVAILABLE: 'SPK_SAMPLE_UNAVAILABLE',
    ACTION_RETRY: 'SPK_ACTION_RETRY',
  };
  const DISMISS_NOT_PERSON = 'not_a_person';
  const DISMISS_QUIET = 'quiet';
  const OPERATIONS_URL = '/app/speakers/api/discovery/identify/operations';
  const LIST_URL = '/app/speakers/api/discovery/cache';
  // What the journal answers before it changes anything. A name or an undo it
  // calls recoverable or in need of repair is partly made, so neither is here,
  // nor is a busy lock, which it tells only by the words of an error. A voice or
  // an undo it doesn't find isn't either: the browser can send one press twice
  // by itself, and the second finds it gone.
  const REQUEST_REFUSALS = ['missing_required_field', 'invalid_json_request', 'missing_request_body', 'invalid_request_value'];
  const VOICE_REFUSALS = [...REQUEST_REFUSALS, 'speaker_voice_changed'];
  const NAME_REFUSALS = [...VOICE_REFUSALS, 'speaker_identify_conflict'];
  const UNDO_REFUSALS = [...REQUEST_REFUSALS, 'speaker_identify_one_way'];
  // Naming writes a voice's every line, which can take minutes.
  const NAME_LIMIT_MS = 300000;
  const FOCUSABLE_SELECTOR = 'button:not([disabled]), input:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])';
  // Not 'sentinel', the journal's own mark on a number: the next voice with that
  // number takes it, and nothing of this one is missing then.
  const UNDO_CATEGORIES = ['labels', 'corrections', 'voiceprints', 'tracker', 'entity'];

  function speakerCountArgs(name, count, display = String(count)) {
    return [[name + '_quantity', window.JournalI18n.cardinalQuantity(count)], [name, display]];
  }

  function copyText(copy, key) {
    return String(copy?.[key] || '');
  }

  function clear(node) {
    if (!node) return;
    if (typeof node.replaceChildren === 'function') {
      node.replaceChildren();
      return;
    }
    while (node.firstChild) node.removeChild(node.firstChild);
  }

  function el(doc, tag, className) {
    const node = doc.createElement(tag);
    if (className) node.className = className;
    return node;
  }

  function textEl(doc, tag, className, text) {
    const node = el(doc, tag, className);
    node.textContent = String(text ?? '');
    return node;
  }

  function append(parent, child) {
    parent.appendChild(child);
    return child;
  }

  function buttonEl(doc, className, text, handler) {
    const node = textEl(doc, 'button', className, text);
    node.type = 'button';
    if (handler) node.addEventListener('click', handler);
    return node;
  }

  // Which control a button is, for the ones a sheet has several of: two of them
  // can read the same, and one person can be in two of its lists.
  function markControl(node, list, id) {
    node.spkControl = { list, id };
    return node;
  }

  function controlOf(node) {
    return node.spkControl || { list: 'sheet', id: node.className };
  }

  function positiveCount(value) {
    const count = Math.trunc(Number(value));
    return Number.isFinite(count) && count > 0 ? count : 0;
  }

  function firstName(name) {
    return String(name || '').trim().split(/\s+/)[0] || String(name || '').trim();
  }

  const PLAY_ICON = '<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><polygon points="7,4 20,12 7,20"/></svg>';
  const STOP_ICON = '<svg width="16" height="16" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true"><rect x="6" y="6" width="12" height="12" rx="2"/></svg>';

  function drawPlay(button, playing) {
    button.classList.toggle('is-playing', playing);
    button.setAttribute('aria-label', window.JournalI18n.render(playing ? 'journal.window.entities.voice.stop' : 'journal.window.entities.voice.play'));
    button.innerHTML = playing ? STOP_ICON : PLAY_ICON;
  }

  function normalizePerson(row) {
    return {
      entity_id: String(row?.entity_id ?? row?.id ?? ''),
      name: String(row?.name ?? row?.entity_name ?? row?.entity_id ?? row?.id ?? ''),
      has_voice: Boolean(row?.has_voice),
    };
  }

  function targetSignature(target) {
    if (!target) return '';
    const reviewed = Array.isArray(target.reviewed_near_match_entity_ids)
      ? target.reviewed_near_match_entity_ids.map((item) => String(item)).sort().join(',')
      : '';
    return [
      target.mode || '',
      target.entity_id || '',
      target.name || '',
      reviewed,
    ].join('|');
  }

  function summarizeUndoReport(result) {
    const undoReport = result?.undo_report || {};
    let restored = 0;
    let skipped = 0;
    for (const category of UNDO_CATEGORIES) {
      const data = undoReport[category] || {};
      restored += positiveCount(data.restored_count);
      skipped += positiveCount(data.skipped_count);
    }
    const entity = undoReport.entity || {};
    const blockedCategories = Array.isArray(entity.blocked_categories)
      ? entity.blocked_categories
      : [];
    return {
      restored,
      skipped,
      blocked_categories: blockedCategories,
      fully_restored: (
        (result?.status === 'undone' || result?.status === 'already_undone') &&
        skipped === 0 &&
        blockedCategories.length === 0
      ),
    };
  }

  // A voice's number is only good until the journal next looks for voices. What
  // tells it is its own lines: a line is in one voice at a time.
  function linesOf(samples) {
    return (Array.isArray(samples) ? samples : []).map((one) => JSON.stringify([
      one.day, one.stream_layout, one.stream, one.segment_key, one.source, one.sentence_id,
    ]));
  }

  // Whether every line the owner was shown is still in what a read shows.
  function sameVoice({ lines }, samples) {
    const now = linesOf(samples);
    return lines.length ? lines.every((line) => now.includes(line)) : !now.length;
  }

  // The voice's card in a list. A look's own answer can show other lines of a
  // voice than a read does, but both begin with the same one.
  function isVoice({ clusterId, lines }, cluster) {
    const now = linesOf(cluster.samples);
    return lines.length ? now.includes(lines[0]) : !now.length && String(cluster.cluster_id) === clusterId;
  }

  // By voice, also for a sheet made since: the change that is out, one at a time,
  // and the names sent for it.
  const changing = new Map();
  const sentNames = new Map();
  // The sheet that is open. Each day has its own.
  let openSheet = null;

  function jsonPost(payload) {
    return {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload),
    };
  }

  function defaultRequestId() {
    const time = Date.now().toString(36);
    const random = Math.random().toString(36).slice(2, 10);
    return `spkwit_${time}_${random}`;
  }

  class WhoIsThisController {
    constructor(options) {
      this.options = options || {};
      this.mount = this.options.mount;
      if (!this.mount) {
        throw new Error('mount is required');
      }
      this.doc = this.options.document || this.mount.ownerDocument;
      if (!this.doc) {
        throw new Error('document is required');
      }
      this.copy = this.options.copy || {};
      this.context = this.options.context || {};
      this.apiJson = this.options.apiJson;
      if (typeof this.apiJson !== 'function') {
        throw new Error('apiJson is required');
      }
      // The page's side of a change: `read` sends it and reads what is saved,
      // `settle` says what became of it, `notSavedText` puts an ending that
      // isn't saved in words, and `notify` tells one the sheet can't show.
      // `began` hears of each read of what the sheet shows, and `first` reads what
      // is there right before a change.
      this.read = this.options.read;
      this.first = this.options.first;
      this.settle = this.options.settle;
      this.began = this.options.began;
      this.notSavedText = this.options.notSavedText;
      this.notify = this.options.notify;
      this.logError = typeof this.options.logError === 'function'
        ? this.options.logError
        : function noop() {};
      this.formatDateShort = typeof this.options.formatDateShort === 'function'
        ? this.options.formatDateShort
        : (value) => String(value || '');
      this.onThisIsMe = typeof this.options.onThisIsMe === 'function'
        ? this.options.onThisIsMe
        : function noop() {};
      this.onIdentified = typeof this.options.onIdentified === 'function'
        ? this.options.onIdentified
        : function noop() {};
      this.onDismissed = typeof this.options.onDismissed === 'function'
        ? this.options.onDismissed
        : function noop() {};
      // A change of a voice that isn't known to be made: the list of voices can
      // have changed all the same.
      this.onDoubt = typeof this.options.onDoubt === 'function'
        ? this.options.onDoubt
        : function noop() {};
      this.onFullyRestoredUndo = typeof this.options.onFullyRestoredUndo === 'function'
        ? this.options.onFullyRestoredUndo
        : async function noop() {};
      // Fires once per close of an open sheet, whatever ended it: named,
      // dismissed, "this is me", its close button, Escape, or the backdrop. A
      // caller that put the page into a mode to open this sheet has no other
      // place to leave it.
      this.onClosed = typeof this.options.onClosed === 'function'
        ? this.options.onClosed
        : function noop() {};
      const debounceMs = Number(this.options.debounceMs);
      this.debounceMs = Number.isFinite(debounceMs) ? Math.max(0, debounceMs) : 150;
      this.requestIdFactory = typeof this.options.requestIdFactory === 'function'
        ? this.options.requestIdFactory
        : defaultRequestId;
      this.opened = false;
      this.visit = 0;
      this.cluster = null;
      this.clusterId = null;
      this.lines = [];
      this.linesDigest = undefined;
      this.trigger = null;
      this.presence = null;
      this.presenceSeq = 0;
      this.notice = '';
      this.searchSeq = 0;
      this.searchTimer = null;
      this.playback = null;
      this.requestSignature = '';
      this.requestId = '';
      // The name typed for a voice whose sheet was closed, by voice.
      this.names = new Map();
      this.mainState = this.emptyMainState();
      this.end = new Promise((resolve) => { this.ending = resolve; });
      this.buildShell();
    }

    emptyMainState() {
      return {
        query: '',
        people: [],
        searchComplete: false,
        searchError: false,
        scrollTop: 0,
        control: null,
      };
    }

    buildShell() {
      this.backdrop = el(this.doc, 'div', 'spk-who-backdrop');
      this.backdrop.hidden = true;
      this.dialog = el(this.doc, 'section', 'spk-who-dialog');
      this.dialog.setAttribute('role', 'dialog');
      this.dialog.setAttribute('aria-modal', 'true');
      this.dialog.setAttribute('aria-labelledby', 'spkWhoTitle');
      this.dialog.setAttribute('tabindex', '-1');
      append(this.backdrop, this.dialog);
      append(this.mount, this.backdrop);
      this.backdrop.addEventListener('click', (event) => {
        if (event.target === this.backdrop) this.close();
      });
      this.dialog.addEventListener('keydown', (event) => this.handleDialogKeydown(event));
    }

    destroy() {
      this.ending();
      this.close({ restoreFocus: false });
      this.backdrop.remove();
      // The lists it told have gone with it.
      this.onIdentified = this.onDismissed = this.onDoubt = function noop() {};
    }

    setCopy(copy) {
      this.copy = copy || {};
    }

    open(args) {
      const options = args || {};
      this.cluster = options.cluster || {};
      this.clusterId = String(options.clusterId ?? this.cluster.cluster_id ?? '').trim();
      this.lines = linesOf(this.cluster.samples);
      this.trigger = options.trigger || null;
      this.voices = this.voicesFrom(this.trigger);
      // Its own place in the list. With no line there it is a number, which can be
      // another voice's by the time the sheet closes.
      this.place = this.lines.length ? this.voices[0] : undefined;
      this.mainState = this.emptyMainState();
      this.presence = null;
      this.notice = '';
      this.requestSignature = '';
      this.requestId = '';
      this.opened = true;
      openSheet = this;
      this.visit += 1;
      if (this.trigger) {
        this.trigger.setAttribute('aria-haspopup', 'dialog');
        this.trigger.setAttribute('aria-expanded', 'true');
      }
      this.backdrop.hidden = false;
      // Closing the sheet isn't an answer, so the name typed for a voice is there again.
      this.mainState.query = String(options.typed || this.names.get(this.voice().key) || '');
      this.holdBack();
      this.loading = this.loadPresence();
      return this.loading;
    }

    // Back closes the sheet and leaves the view as it is. What is open over it
    // takes the step first.
    holdBack() {
      this.releaseBack?.();
      this.releaseBack = global.solRouter?.holdBack?.(() => {
        this.releaseBack = null;
        const over = this.doc.querySelector('[data-convey-active-dialog]');
        if (!over || over === this.dialog) this.close();
        else this.holdBack();
      }) || null;
    }

    // The voice that is open, by its lines, the name typed for it, and whether an
    // answer about it is out. An answered one has nothing to come back to.
    kept() {
      if (!this.opened || this.answered() || !this.lines.length) return null;
      return { lines: this.lines, typed: this.mainState.query.trim(), sent: changing.has(this.voice().key) };
    }

    close(options) {
      const restoreFocus = !options || options.restoreFocus !== false;
      const wasOpen = this.opened;
      const answered = this.answered();
      if (wasOpen) this.names.set(this.voice().key, this.kept()?.typed || '');
      this.releaseBack?.();
      this.releaseBack = null;
      this.opened = false;
      if (openSheet === this) openSheet = null;
      this.visit += 1;
      this.presence = null;
      this.cluster = null;
      this.clusterId = null;
      this.notice = '';
      this.mainState = this.emptyMainState();
      this.searchSeq += 1;
      if (this.searchTimer) {
        clearTimeout(this.searchTimer);
        this.searchTimer = null;
      }
      this.stopSample();
      this.backdrop.hidden = true;
      clear(this.dialog);
      if (this.trigger) {
        this.trigger.setAttribute('aria-expanded', 'false');
        if (restoreFocus) {
          // The page can take the focus as soon as the sheet has let go of it.
          global.ConveyModalLayer?.reconcile?.({ restore: false });
          (this.trigger.isConnected !== false ? this.trigger : this.nextTrigger(answered))?.focus();
        }
      }
      this.trigger = null;
      if (wasOpen) this.onClosed();
    }

    // The voices in the list as the sheet opens: the one it is about, those after
    // it, then those before it, nearest first. By their places: a number can be
    // another voice's once the list is read again.
    voicesFrom(trigger) {
      const cards = this.cards();
      const places = cards.map((card) => card.getAttribute('data-place'));
      const at = cards.findIndex((card) => card.contains(trigger));
      return at < 0 ? [] : [...places.slice(at), ...places.slice(0, at).reverse()];
    }

    cards() {
      return Array.from(this.doc.querySelectorAll('[data-cluster-id]'));
    }

    // The button that opened the sheet went with its list: the same voice's again. Once
    // that voice has been answered, the next one's. With it gone unanswered, or none
    // left, the view: another voice isn't the one the owner had open.
    nextTrigger(answered) {
      const cards = new Map(this.cards().map((card) => [card.getAttribute('data-place'), card]));
      const place = (answered ? this.voices : [this.place]).find((voice) => cards.has(voice));
      return cards.get(place)?.querySelector('.spk-who-trigger') || this.doc.getElementById('main-content');
    }

    // A voice that was named or dismissed here.
    answered() {
      return Boolean(this.presence) && ['receipt', 'dismissed'].some((state) => this.dialog.classList.contains(`spk-who-${state}-state`));
    }

    // Whether the sheet is still open for the voice it shows now: an answer can
    // come after the owner has closed it, or opened it for another voice.
    here() {
      const { visit } = this;
      return () => this.opened && visit === this.visit;
    }

    voice() {
      const { clusterId, cluster, lines } = this;
      return { clusterId, cluster, lines, key: lines.join(' ') || clusterId };
    }

    // The sheet a change is told in: this one while it is still open, and for a
    // change that belongs to `voice` any that shows it. The owner can have closed
    // this one and opened that voice again, also on another day.
    sheetFor(voice) {
      const here = this.here();
      return () => {
        if (here()) return this;
        return voice && openSheet?.presence && openSheet.voice().key === voice.key ? openSheet : null;
      };
    }

    // While a change of the voice is out, no other one can start.
    renderChanging() {
      const out = changing.has(this.voice().key);
      this.dialog.querySelectorAll('.spk-who-confirm, .spk-who-preview-return, .spk-who-exit-not-person, .spk-who-exit-off-list')
        .forEach((button) => { button.disabled = out; });
    }

    changedText() {
      return window.JournalI18n.render('journal.window.speakers.who.voice.changed');
    }

    // Says that the voice's number is another voice's by now, under what is typed
    // here. What the sheet says already stays, as does what is done.
    tellChanged() {
      const open = ['main', 'preview', 'near', 'keep'].some((state) => this.dialog.classList.contains(`spk-who-${state}-state`));
      if (open && !this.dialog.querySelector('.spk-who-status')) this.renderStatus(this.changedText());
    }

    // The page has read its list of voices again.
    listed(clusters) {
      if (!this.opened || !this.presence) return;
      const now = clusters.find((cluster) => String(cluster.cluster_id) === this.clusterId);
      if (now && !sameVoice(this, now.samples)) this.tellChanged();
    }

    // The way out, there in every state, and the part under it that scrolls, with
    // the title at its top.
    renderTitle() {
      // Leaves the voice as it was: nothing is saved, and it stays in the list.
      const close = buttonEl(this.doc, 'close spk-who-close', '\u00d7', () => this.close());
      close.setAttribute('aria-label', copyText(this.copy, COPY.CLOSE));
      append(this.dialog, close);
      this.scroller = el(this.doc, 'div', 'spk-who-scroll');
      append(this.dialog, this.scroller);
      const title = textEl(this.doc, 'h2', 'spk-who-title', copyText(this.copy, COPY.SHEET_TITLE));
      title.setAttribute('id', 'spkWhoTitle');
      append(this.scroller, title);
    }

    renderLoading() {
      const body = this.renderFrame();
      const loading = textEl(this.doc, 'p', 'spk-who-lede', window.JournalI18n.render('journal.window.speakers.known.samples.loading'));
      loading.setAttribute('role', 'status');
      append(body, loading);
      this.dialog.focus();
    }

    // The page is back: what the sheet shows is read again, under what is typed
    // in it. A voice named or dismissed here stays as it was told.
    again() {
      if (!this.opened) return undefined;
      const is = (state) => this.dialog.classList.contains(`spk-who-${state}-state`);
      if (is('main') && this.mainState.searchError) this.runSearch(this.mainState.query);
      return this.presence && (is('receipt') || is('dismissed')) ? undefined : this.loadPresence({ again: true });
    }

    async loadPresence(options) {
      if (!this.clusterId) {
        this.renderLoadError(() => this.loadPresence());
        return null;
      }
      this.began('sheet');
      const visiting = this.here();
      this.presenceSeq += 1;
      const seq = this.presenceSeq;
      const here = () => visiting() && seq === this.presenceSeq;
      const drawn = options?.again ? this.presence : null;
      if (!drawn) this.renderLoading();
      try {
        const payload = await this.apiJson(`/app/speakers/api/discovery/cluster/${encodeURIComponent(this.clusterId)}/presence`);
        if (!here()) return null;
        if (payload?.evidence_complete === false) {
          if (drawn) return null;
          this.presence = null;
          this.renderLoadError(() => this.loadPresence());
          return null;
        }
        const samples = payload?.facts?.samples;
        const lines = linesOf(samples);
        const digest = payload?.lines_digest;
        const other = this.linesDigest && digest && digest !== this.linesDigest;
        if (drawn ? other || !sameVoice({ lines: linesOf(drawn.facts?.samples) }, samples) : lines.length && this.lines.length && !this.lines.includes(lines[0])) {
          if (drawn) this.tellChanged();
          else {
            this.renderLoadError(null, this.changedText());
            this.onDoubt();
          }
          return payload;
        }
        this.presence = payload || {};
        if (!drawn) {
          // The voice as the owner is shown it, and as a change is meant for.
          this.linesDigest = digest;
          if (lines.length) this.lines = lines;
          const out = changing.get(this.voice().key);
          if (out?.target) {
            // Closed while its name was out, and opened again.
            this.requestSignature = targetSignature(out.target);
            this.requestId = out.requestId;
            this.previewTarget = out.target;
            this.renderPreview();
          } else {
            this.renderMain();
            this.runSearch(this.mainState.query);
          }
        } else if (JSON.stringify(drawn) !== JSON.stringify(this.presence)) this.redrawMain();
        return this.presence;
      } catch (error) {
        this.logError(error, { context: 'speakers-who-is-this:presence' });
        if (here() && !drawn) this.renderLoadError(() => this.loadPresence());
        return null;
      }
    }

    // Newer facts, where nothing is typed, said or playing that they would take
    // away. The focus stays on the control it was on.
    redrawMain() {
      if (!this.dialog.classList.contains('spk-who-main-state') || this.mainState.query
        || this.dialog.querySelector('.spk-who-status, .spk-who-notice')
        || this.playback) return;
      this.captureMain();
      this.renderMain();
    }

    renderFrame(stateClass) {
      this.stopSample();
      clear(this.dialog);
      this.dialog.className = `spk-who-dialog ${stateClass || ''}`.trim();
      this.renderTitle();
      this.body = el(this.doc, 'div', 'spk-who-body');
      append(this.scroller, this.body);
      return this.body;
    }

    focusInitial(kind) {
      const focusTargets = {
        candidates: '.spk-who-person-action',
        preview: '.spk-who-confirm',
        keep: '.spk-who-keep-confirm',
        receipt: '.spk-who-undo',
        error: '.spk-who-retry',
        dismissed: '.spk-who-dialog',
      };
      const selector = focusTargets[kind];
      const target = selector === '.spk-who-dialog'
        ? this.dialog
        : this.dialog.querySelector(selector);
      if (target && !target.disabled && typeof target.focus === 'function') {
        target.focus();
      } else {
        this.dialog.focus();
      }
    }

    // The choices are where the owner left them, and so is the focus. With no
    // control to go back to, the sheet itself has it, so it is read from its top.
    // The first name can be further down than the sheet shows.
    renderMain() {
      const body = this.renderFrame('spk-who-main-state');
      if (this.notice) {
        append(body, textEl(this.doc, 'p', 'spk-status spk-status-info spk-who-notice', this.notice));
        this.notice = '';
      }
      const facts = this.presence?.facts || {};
      const conversationCount = positiveCount(facts.conversation_count);
      append(body, textEl(this.doc, 'p', 'spk-who-lede', window.JournalI18n.render('journal.window.speakers.who.conversations', speakerCountArgs('count', conversationCount))));
      this.renderSamples(body, facts.samples || []);
      const candidates = this.presence?.candidates || {};
      const coPresence = Array.isArray(candidates.co_presence) ? candidates.co_presence : [];
      const mentions = Array.isArray(candidates.mention) ? candidates.mention : [];
      if (coPresence.length) {
        append(body, textEl(this.doc, 'h3', 'spk-who-shelf-title', copyText(this.copy, COPY.SHELF_CANDIDATES)));
        const list = el(this.doc, 'div', 'spk-who-people');
        coPresence.forEach((candidate) => append(list, this.personRow(normalizePerson(candidate), {
          list: 'near',
          evidence: this.evidenceLine(candidate),
        })));
        append(body, list);
      }
      if (mentions.length) {
        append(body, textEl(this.doc, 'h3', 'spk-who-shelf-title spk-who-shelf-muted', copyText(this.copy, COPY.SHELF_MENTIONS)));
        const list = el(this.doc, 'div', 'spk-who-mentions');
        mentions.forEach((candidate) => append(list, this.personRow(normalizePerson(candidate), {
          list: 'mentioned',
          quiet: true,
        })));
        append(body, list);
      }
      if (!coPresence.length && !mentions.length) {
        append(body, textEl(this.doc, 'p', 'spk-who-no-evidence', copyText(this.copy, COPY.SHELF_NO_EVIDENCE)));
      }
      this.renderSearch(body);
      this.renderExitActions(body);
      const { scrollTop, control } = this.mainState;
      this.scroller.scrollTop = scrollTop;
      this.renderChanging();
      const back = control && this.sameControl(control);
      (back || this.dialog).focus({ preventScroll: true });
      // What is above it can be taller by now, or shorter.
      if (back && control.top !== null) this.scroller.scrollTop += this.topOf(back) - control.top;
    }

    // The control itself, or the same person where newer facts list them now.
    sameControl({ list, id }) {
      const alike = Array.from(this.dialog.querySelectorAll('button, input'))
        .filter((node) => !node.disabled && controlOf(node).id === id);
      return alike.find((node) => controlOf(node).list === list) || alike[0];
    }

    topOf(node) {
      return node.getBoundingClientRect().top - this.scroller.getBoundingClientRect().top;
    }

    // Whether any of it is in the part of the sheet that shows.
    inView(node) {
      const [it, pane] = [node, this.scroller].map((one) => one.getBoundingClientRect());
      return this.scroller.contains(node) && it.bottom > pane.top && it.top < pane.bottom;
    }

    // Firefox leaves a control that already shows in part where it is.
    showWhole(node) {
      if (this.opened && this.scroller.contains(node)) node.scrollIntoView({ block: 'nearest' });
    }

    renderSamples(body, samples) {
      const visible = Array.isArray(samples) ? samples.slice(0, 3) : [];
      if (!visible.length) return;
      const shelf = el(this.doc, 'div', 'spk-who-samples');
      visible.forEach((sample) => append(shelf, this.sampleRow(sample)));
      append(body, shelf);
    }

    sampleLabel(sample) {
      const day = String(sample?.day || '');
      const dateLabel = this.formatDateShort(day);
      const setting = String(sample?.setting || '').trim();
      const stream = String(sample?.stream || '').trim();
      const place = setting
        ? setting
        : (stream ? window.JournalFormat.stream(stream) : '');
      return [dateLabel, place].filter(Boolean).join(' · ');
    }

    sampleRow(sample) {
      const row = el(this.doc, 'div', 'spk-who-sample');
      const labelSpan = textEl(this.doc, 'span', 'spk-who-sample-label', this.sampleLabel(sample));
      const setting = String(sample?.setting || '').trim();
      const stream = String(sample?.stream || '').trim();
      if (!setting && stream) {
        labelSpan.setAttribute('title', stream);
      }
      const words = String(sample?.text || '').trim();
      const said = el(this.doc, 'div', 'spk-who-sample-said');
      if (words) append(said, textEl(this.doc, 'span', 'spk-who-sample-text', words));
      append(said, labelSpan);
      if (sample?.audio_url) {
        const play = buttonEl(this.doc, 'spk-who-sample-play', '', () => this.playSample(sample, play, row));
        markControl(play, 'samples', linesOf([sample])[0]);
        drawPlay(play, false);
        append(row, play);
      }
      append(row, said);
      if (!sample?.audio_url) this.markSampleUnavailable(row);
      return row;
    }

    // Plays the sample's own line: a recording can hold others before and after
    // it. One plays at a time.
    playSample(sample, button, row) {
      const again = this.playback?.button === button;
      this.stopSample();
      if (again) return;
      row.querySelector('.spk-who-sample-unavailable')?.remove();
      const audio = new Audio(String(sample.audio_url));
      const playback = { audio, button };
      this.playback = playback;
      drawPlay(button, true);
      const live = () => this.playback === playback;
      const failed = () => {
        if (!live()) return;
        this.stopSample();
        this.markSampleUnavailable(row);
      };
      const start = Number.isFinite(sample.offset_s) ? sample.offset_s : 0;
      const end = Number.isFinite(sample.end_s) && sample.end_s > start ? sample.end_s + 0.25 : null;
      audio.onerror = failed;
      audio.onended = () => { if (live()) this.stopSample(); };
      audio.ontimeupdate = () => { if (live() && end !== null && audio.currentTime >= end) this.stopSample(); };
      if (start > 0) audio.onloadedmetadata = () => { if (live()) audio.currentTime = start; };
      audio.play()?.catch?.(failed);
    }

    stopSample() {
      const { playback } = this;
      this.playback = null;
      if (!playback) return;
      playback.audio.pause();
      playback.audio.src = '';
      drawPlay(playback.button, false);
    }

    markSampleUnavailable(row) {
      if (row.querySelector('.spk-who-sample-unavailable')) return;
      const status = textEl(this.doc, 'span', 'spk-who-sample-unavailable', copyText(this.copy, COPY.SAMPLE_UNAVAILABLE));
      status.setAttribute('role', 'status');
      append(row.querySelector('.spk-who-sample-said'), status);
    }

    evidenceLine(candidate) {
      const screen = positiveCount(candidate?.screen_conversations);
      if (screen > 0) {
        return window.JournalI18n.render('journal.window.speakers.who.evidence.on.screen', speakerCountArgs('count', screen));
      }
      const meetings = positiveCount(candidate?.meeting_days);
      if (meetings > 0) {
        return window.JournalI18n.render('journal.window.speakers.who.evidence.meeting.notes', speakerCountArgs('count', meetings));
      }
      return '';
    }

    personRow(person, options) {
      const row = el(this.doc, 'div', options?.quiet ? 'spk-who-person spk-who-person-quiet' : 'spk-who-person');
      const action = buttonEl(this.doc, 'spk-overview-btn spk-who-person-action', person.name, () => {
        this.enterPreview({
          mode: 'attach',
          entity_id: person.entity_id,
          name: person.name,
          has_voice: Boolean(person.has_voice),
        });
      });
      append(row, markControl(action, options?.list, person.entity_id));
      if (options?.evidence) {
        append(row, textEl(this.doc, 'p', 'spk-card-line spk-who-evidence', options.evidence));
      }
      append(row, textEl(this.doc, 'p', 'spk-card-line spk-who-anchor', copyText(this.copy, person.has_voice ? COPY.ANCHOR_HAS_VOICE : COPY.ANCHOR)));
      return row;
    }

    renderSearch(body) {
      const section = el(this.doc, 'div', 'spk-who-search');
      const label = textEl(this.doc, 'label', 'spk-who-search-label', copyText(this.copy, COPY.SEARCH_LABEL));
      label.setAttribute('for', 'spkWhoSearch');
      append(section, label);
      const input = el(this.doc, 'input', 'spk-who-search-input');
      input.id = 'spkWhoSearch';
      input.type = 'search';
      input.value = this.mainState.query;
      input.placeholder = copyText(this.copy, COPY.SEARCH_PLACEHOLDER);
      input.addEventListener('input', () => {
        this.mainState.query = input.value;
        this.scheduleSearch(input.value);
      });
      append(section, input);
      this.searchResults = el(this.doc, 'div', 'spk-who-search-results');
      append(section, this.searchResults);
      append(body, section);
      this.renderSearchResults();
    }

    scheduleSearch(query) {
      this.mainState.query = String(query || '');
      // An answer still out is for an earlier part of what is typed now.
      this.searchSeq += 1;
      if (this.searchTimer) {
        clearTimeout(this.searchTimer);
        this.searchTimer = null;
      }
      if (!this.mainState.query.trim()) {
        this.mainState.people = [];
        this.mainState.searchComplete = false;
        this.mainState.searchError = false;
        this.renderSearchResults();
        return Promise.resolve(null);
      }
      if (this.debounceMs === 0) {
        return this.runSearch(this.mainState.query);
      }
      this.searchTimer = setTimeout(() => {
        this.searchTimer = null;
        this.runSearch(this.mainState.query);
      }, this.debounceMs);
      return Promise.resolve(null);
    }

    async runSearch(query) {
      const currentSeq = this.searchSeq + 1;
      this.searchSeq = currentSeq;
      const q = String(query || '').trim();
      if (!q) return null;
      try {
        const payload = await this.apiJson(`/app/speakers/api/people/search?q=${encodeURIComponent(q)}`);
        if (currentSeq !== this.searchSeq || !this.opened) return null;
        this.mainState.people = Array.isArray(payload?.people) ? payload.people.map(normalizePerson) : [];
        this.mainState.searchComplete = true;
        this.mainState.searchError = false;
        this.renderSearchResults();
        return payload;
      } catch (error) {
        this.logError(error, { context: 'speakers-who-is-this:people-search' });
        if (currentSeq !== this.searchSeq || !this.opened) return null;
        this.mainState.people = [];
        this.mainState.searchComplete = true;
        this.mainState.searchError = true;
        this.renderSearchResults();
        return null;
      }
    }

    renderSearchResults() {
      if (!this.searchResults) return;
      clear(this.searchResults);
      if (this.mainState.searchError) {
        append(this.searchResults, textEl(this.doc, 'p', 'spk-status spk-status-error', copyText(this.copy, COPY.SEARCH_ERROR)));
        append(this.searchResults, buttonEl(this.doc, 'spk-overview-btn spk-who-search-retry', copyText(this.copy, COPY.ACTION_RETRY), () => {
          this.runSearch(this.mainState.query);
        }));
        return;
      }
      if (!this.mainState.searchComplete) return;
      this.mainState.people.forEach((person) => append(this.searchResults, this.personRow(person, {
        list: 'found',
        quiet: true,
      })));
      if (!this.mainState.people.length) {
        append(this.searchResults, textEl(this.doc, 'p', 'spk-card-line spk-who-no-results', window.JournalI18n.render('journal.window.speakers.who.search.no.person', [['query', this.mainState.query]])));
      }
      append(this.searchResults, buttonEl(this.doc, 'spk-overview-btn spk-who-create-row', window.JournalI18n.render('journal.window.speakers.who.create.named.person', [['person_name', this.mainState.query]]), () => this.resolveCreateName(this.mainState.query)));
    }

    renderExitActions(body) {
      const actions = el(this.doc, 'div', 'spk-who-actions');
      append(actions, buttonEl(this.doc, 'spk-overview-btn spk-who-this-is-me', copyText(this.copy, COPY.THIS_IS_ME), () => {
        const cluster = this.cluster;
        const clusterId = this.clusterId;
        const trigger = this.trigger;
        this.close({ restoreFocus: false });
        this.onThisIsMe({ cluster, clusterId, trigger });
      }));
      append(actions, buttonEl(this.doc, 'spk-overview-btn spk-who-exit-not-person', copyText(this.copy, COPY.EXIT_NOT_PERSON), () => {
        this.dismissCluster(DISMISS_NOT_PERSON);
      }));
      append(actions, buttonEl(this.doc, 'spk-overview-btn spk-who-exit-off-list', copyText(this.copy, COPY.EXIT_OFF_LIST), () => {
        this.dismissCluster(DISMISS_QUIET);
      }));
      append(body, actions);
    }

    // How far down the choices are, and the control the owner is on.
    captureMain() {
      if (!this.dialog.classList.contains('spk-who-main-state')) return;
      this.mainState.scrollTop = positiveCount(this.scroller.scrollTop);
      const on = this.doc.activeElement;
      this.mainState.control = on !== this.dialog && this.dialog.contains(on)
        ? { ...controlOf(on), top: this.inView(on) ? this.topOf(on) : null } : null;
    }

    enterPreview(target) {
      this.captureMain();
      const normalized = {
        mode: target.mode,
        entity_id: target.entity_id || '',
        name: target.name || '',
        has_voice: Boolean(target.has_voice),
        reviewed_near_match_entity_ids: Array.isArray(target.reviewed_near_match_entity_ids)
          ? target.reviewed_near_match_entity_ids.slice()
          : [],
      };
      const signature = targetSignature(normalized);
      if (signature !== this.requestSignature) {
        this.requestSignature = signature;
        this.requestId = this.requestIdFactory();
      }
      this.previewTarget = normalized;
      this.renderPreview();
    }

    renderPreview() {
      const target = this.previewTarget;
      const body = this.renderFrame('spk-who-preview-state');
      this.dialog.querySelector('.spk-who-title').textContent = window.JournalI18n.render('journal.window.speakers.who.identify.preview.heading', [['person_name', target.name]]);
      append(body, textEl(this.doc, 'p', 'spk-who-preview-body', target.has_voice ? window.JournalI18n.render('journal.window.speakers.who.identify.preview.existing.voice', [['person_name', target.name]]) : copyText(this.copy, COPY.PREVIEW_BODY_FRESH)));
      const facts = this.presence?.facts || {};
      append(body, textEl(this.doc, 'p', 'spk-card-line spk-who-preview-facts', window.JournalI18n.render('journal.window.speakers.who.preview.fact.count', [...speakerCountArgs('statements', positiveCount(facts.statement_count)), ...speakerCountArgs('conversations', positiveCount(facts.conversation_count))])));
      const actions = el(this.doc, 'div', 'spk-who-actions');
      append(actions, buttonEl(this.doc, 'spk-overview-btn spk-overview-btn-primary spk-who-confirm', window.JournalI18n.render('journal.window.speakers.who.identify.confirm.first.name', [['first_name', firstName(target.name)]]), () => this.commitPreview()));
      append(actions, buttonEl(this.doc, 'spk-overview-btn spk-who-preview-return', copyText(this.copy, COPY.PREVIEW_BACK), () => this.renderMain()));
      append(body, actions);
      this.renderChanging();
      this.focusInitial('preview');
    }

    async resolveCreateName(query) {
      const name = String(query || '').trim();
      if (!name) return;
      const { body } = this;
      const visiting = this.here();
      // The owner can have gone on to something else in the sheet, too.
      const here = () => visiting() && this.body === body;
      try {
        const result = await this.apiJson('/app/speakers/api/discovery/identify', jsonPost({
          cluster_id: this.clusterId,
          name,
          create_new: true,
          resolve_only: true,
          entity_type: 'Person',
        }));
        if (here()) this.handleResolveResult(name, result);
      } catch (error) {
        this.logError(error, { context: 'speakers-who-is-this:resolve-name' });
        if (here()) this.renderCheckNameError();
      }
    }

    handleResolveResult(name, result) {
      const status = result?.status;
      if (status === 'resolved') {
        const person = normalizePerson(result);
        this.renderNearMatches([person], {
          createName: name,
          allowCreate: false,
        });
        return;
      }
      if (status === 'ambiguous') {
        this.renderNearMatches((result.candidates || []).map(normalizePerson), {
          createName: name,
          allowCreate: true,
        });
        return;
      }
      if (status === 'no_match') {
        const matches = (result.candidates || []).map(normalizePerson);
        if (!matches.length) {
          this.enterPreview({
            mode: 'create',
            name,
            reviewed_near_match_entity_ids: [],
          });
          return;
        }
        this.renderNearMatches(matches, {
          createName: name,
          allowCreate: true,
        });
        return;
      }
      this.renderCheckNameError();
    }

    renderCheckNameError() {
      const body = this.renderFrame('spk-who-load-error-state');
      append(body, textEl(this.doc, 'p', 'spk-status spk-status-error', copyText(this.copy, COPY.CHECK_NAME_ERROR)));
      append(body, buttonEl(this.doc, 'spk-overview-btn spk-who-retry', copyText(this.copy, COPY.ACTION_RETRY), () => this.renderMain()));
      this.focusInitial('error');
    }

    renderNearMatches(matches, options) {
      this.captureMain();
      const shown = Array.isArray(matches) ? matches.filter((match) => match.entity_id && match.name) : [];
      if (!shown.length && options.allowCreate) {
        this.enterPreview({
          mode: 'create',
          name: options.createName,
          reviewed_near_match_entity_ids: [],
        });
        return;
      }
      const body = this.renderFrame('spk-who-near-state');
      append(body, textEl(this.doc, 'h3', 'spk-who-shelf-title', copyText(this.copy, COPY.NEAR_MATCH_BAND)));
      shown.forEach((person) => append(body, this.personRow(person, {
        quiet: true,
      })));
      if (options.allowCreate) {
        append(body, buttonEl(this.doc, 'spk-overview-btn spk-who-create-row', window.JournalI18n.render('journal.window.speakers.who.create.named.person', [['person_name', options.createName]]), () => this.renderKeepSeparate(options.createName, shown)));
      }
      append(body, buttonEl(this.doc, 'spk-overview-btn spk-who-preview-return', copyText(this.copy, COPY.PREVIEW_BACK), () => this.renderMain()));
      this.focusInitial('candidates');
    }

    renderKeepSeparate(name, matches) {
      const top = matches[0];
      const body = this.renderFrame('spk-who-keep-state');
      this.dialog.querySelector('.spk-who-title').textContent = window.JournalI18n.render('journal.window.speakers.who.keep.separate.heading', [['person_name', top.name]]);
      append(body, textEl(this.doc, 'p', 'spk-who-keep-body', window.JournalI18n.render('journal.window.speakers.who.keep.separate.reason', [['person_name', top.name]])));
      const actions = el(this.doc, 'div', 'spk-who-actions');
      append(actions, buttonEl(this.doc, 'spk-overview-btn spk-overview-btn-primary spk-who-keep-confirm', copyText(this.copy, COPY.KEEP_SEPARATE_CONFIRM), () => {
        this.enterPreview({
          mode: 'create',
          name,
          reviewed_near_match_entity_ids: matches.map((match) => match.entity_id),
        });
      }));
      append(actions, buttonEl(this.doc, 'spk-overview-btn spk-who-keep-decline', window.JournalI18n.render('journal.window.speakers.who.keep.separate.decline', [['person_name', top.name]]), () => {
        this.enterPreview({
          mode: 'attach',
          entity_id: top.entity_id,
          name: top.name,
          has_voice: Boolean(top.has_voice),
        });
      }));
      append(body, actions);
      this.focusInitial('keep');
    }

    // Sends one change of the open voice, from `pressed`, and says what became
    // of it. `record` finds it in what `check` reads, where a read can tell.
    // `done` gets the reply, or that record when the reply was lost, whatever
    // the sheet shows by then: its last argument tells whether that is still
    // this voice, and in which `sheet`. Any other ending is told where it was
    // pressed, or in a notice that names `item`. `out` is there for a change of
    // the voice's number: one at a time, and none once the number is another
    // voice's. `other` finds an earlier one that was made after all, and tells it
    // instead: `standsText` says what that one made of the voice, where nobody
    // sees its receipt.
    async change(pressed, item, { url, payload, check, record, done, declined, refused, out, other, standsText, ...what }) {
      const held = this.voice();
      if (out && changing.has(held.key)) return undefined;
      const at = this.sheetFor(out && held);
      const here = () => Boolean(at());
      const buttons = () => Array.from((at() || this).dialog.querySelectorAll(pressed));
      const where = window.location.pathname;
      let read = null;
      const look = async () => {
        read = await check();
        return read;
      };
      const failed = (result) => {
        const text = result.error?.voiceChanged ? result.error.serverMessage : this.notSavedText(result);
        if (here()) at().renderStatus(text, buttons()[0]);
        else this.notify(text, item, where);
      };
      const free = () => {
        if (out && changing.get(held.key) === out) changing.delete(held.key);
        if (!here()) return;
        if (out) at().renderChanging();
        else buttons().forEach((button) => { button.disabled = false; });
      };
      const draw = async (result) => {
        // Opened again and still loading, the sheet shows the change as out once
        // it has loaded, and is then told how it ended. What it reads has no end
        // once its page has gone.
        if (out && openSheet && !openSheet.presence) await Promise.race([openSheet.loading, openSheet.end]);
        const found = result.state === 'saved' ? result.value || record?.(read) || {} : await other?.();
        free();
        const sheet = at() || this;
        if (here() && this.doc.activeElement === sheet.dialog) buttons()[0]?.focus();
        if (found && result.state !== 'saved' && !here()) this.notify(this.notSavedText({ state: 'not_sent' }), [item, standsText(found)].join(' · '), where);
        if (found) return done(found, { held, sheet, here, failed });
        if (here() && declined?.(result, sheet)) return undefined;
        sheet.onDoubt();
        this.logError(result.error, { context: 'speakers-who-is-this:change' });
        if (!here() && !result.error?.voiceChanged) return false;
        return failed(result);
      };
      this.renderStatus('');
      if (out) {
        changing.set(held.key, out);
        this.renderChanging();
      } else buttons().forEach((button) => { button.disabled = true; });
      // A disabled button holds no focus, and the sheet's keys need it inside.
      this.dialog.focus();
      try {
        return await this.settle({
          ...what,
          intent: JSON.stringify(payload),
          // The journal takes the same one twice as once.
          repeatable: true,
          refused,
          // Until this has answered nothing has gone, and a lock ends it there.
          first: out ? () => this.stillListed(held) : null,
          send: () => this.read(url, { ...jsonPost(payload), noAuthRedirect: true }),
          ...(check ? { check: look, shown: (saved) => Boolean(record(saved)) } : {}),
          draw,
          outlasts: Boolean(out),
        }, item);
      } finally {
        free();
      }
    }

    // The last look before a change goes: nothing is sent once the voice's number
    // is another voice's. The journal looks again as it writes, but an older one
    // goes by the number only.
    async stillListed(held) {
      const list = await this.first(LIST_URL);
      const clusters = Array.isArray(list?.clusters) ? list.clusters : [];
      const now = clusters.find((cluster) => String(cluster.cluster_id) === held.clusterId);
      if (now && sameVoice(held, now.samples)) return;
      const listed = clusters.some((cluster) => isVoice(held, cluster));
      const serverMessage = listed ? this.changedText() : window.JournalI18n.render('journal.window.speakers.discovery.voice.not.found');
      throw Object.assign(new window.ApiError({
        status: 0, statusText: '', serverMessage, url: LIST_URL, timestamp: Date.now(),
      }), { unsent: true, voiceChanged: true });
    }

    // Added to what the sheet shows, which isn't drawn again: the owner can be
    // typing in it.
    renderStatus(text, pressed) {
      this.dialog.querySelector('.spk-who-status')?.remove();
      if (!text || !this.body) return;
      const line = textEl(this.doc, 'p', 'spk-status spk-status-error spk-who-status', text);
      line.setAttribute('role', 'alert');
      const at = pressed && this.body.contains(pressed) ? pressed.closest('.spk-who-actions') || pressed : this.body.firstChild;
      this.body.insertBefore(line, at);
    }

    async commitPreview() {
      const target = this.previewTarget;
      if (!target) return;
      const { requestId } = this;
      const payload = {
        cluster_id: this.clusterId,
        lines_digest: this.linesDigest,
        request_id: requestId,
        entity_type: 'Person',
      };
      if (target.mode === 'attach') {
        payload.entity_id = target.entity_id;
      } else {
        payload.name = target.name;
        payload.create_new = true;
        payload.reviewed_near_match_entity_ids = target.reviewed_near_match_entity_ids || [];
      }
      const { key } = this.voice();
      const check = () => this.read(OPERATIONS_URL, { fresh: true });
      const made = (saved, id) => saved?.operations?.find((one) => one.request_id === id && one.status === 'committed')?.result;
      const names = sentNames.get(key) || new Map();
      sentNames.set(key, names.set(requestId, target.name));
      await this.change('.spk-who-confirm', window.JournalI18n.render('journal.window.speakers.who.identify.preview.heading', [['person_name', target.name]]), {
        subject: `name:${key}`,
        limitMs: NAME_LIMIT_MS,
        url: '/app/speakers/api/discovery/identify',
        payload,
        refused: NAME_REFUSALS,
        out: { target, requestId },
        check,
        record: (saved) => made(saved, requestId),
        // The voice can be another person's by a name sent before this one.
        other: async () => {
          const before = Array.from(names).filter(([id]) => id !== requestId);
          // Read also when speakers has gone meanwhile, so the voice is let go.
          const saved = before.length
            ? await window.SolWrites.page().read(OPERATIONS_URL, { fresh: true, scope: 'shell' }).catch(() => null) : null;
          return before.map(([id, name]) => {
            const result = made(saved, id);
            return result && { ...result, entity_name: result.entity_name || result.target_entity_name || name };
          }).find(Boolean);
        },
        standsText: (result) => this.namedText(result.entity_name),
        declined: ({ error }, sheet) => {
          if (!this.shouldRefreshReviewedSet(error, target)) return false;
          this.logError(error, { context: 'speakers-who-is-this:stale-reviewed-set' });
          sheet.refreshCreateNameGate(target.name);
          return true;
        },
        done: (result, { held, sheet, here, failed }) => {
          if (result.status !== 'identified') {
            if (here() && this.shouldRefreshReviewedSet(result, target)) {
              sheet.refreshCreateNameGate(target.name);
              return;
            }
            failed({ state: 'refused' });
            return;
          }
          if (here()) sheet.renderReceipt({ ...result, entity_name: result.entity_name || result.target_entity_name || target.name });
          sheet.onIdentified({ ...held, result });
        },
      });
    }

    shouldRefreshReviewedSet(result, target) {
      if (!target || target.mode !== 'create' || !target.name) return false;
      const code = String(
        result?.invalid_request_code
        || result?.payload?.invalid_request_code
        || ''
      );
      return code === 'reviewed_near_match_set_mismatch';
    }

    async refreshCreateNameGate(name) {
      this.requestSignature = '';
      this.requestId = '';
      this.previewTarget = null;
      await this.resolveCreateName(name);
    }

    namedText(name) {
      return window.JournalI18n.render('journal.window.speakers.who.identify.receipt.conversations', [['person_name', name]]);
    }

    renderReceipt(result, partialMessage) {
      this.receiptResult = result;
      const body = this.renderFrame('spk-who-receipt-state');
      this.dialog.querySelector('.spk-who-title').textContent = window.JournalI18n.render('journal.window.speakers.who.identify.receipt.heading', [['person_name', result.entity_name]]);
      append(body, textEl(this.doc, 'p', 'spk-who-receipt-body', this.namedText(result.entity_name)));
      if (partialMessage) {
        append(body, textEl(this.doc, 'p', 'spk-status spk-status-error spk-who-undo-partial', partialMessage));
      }
      append(body, buttonEl(this.doc, 'spk-overview-btn spk-who-undo', copyText(this.copy, COPY.RECEIPT_UNDO), () => this.undoReceipt()));
      this.focusInitial('receipt');
    }

    async undoReceipt() {
      const receipt = this.receiptResult;
      const operationId = receipt.operation_id;
      await this.change('.spk-who-undo', window.JournalI18n.render('journal.window.speakers.who.identify.receipt.heading', [['person_name', receipt.entity_name]]), {
        subject: `undo-name:${operationId}`,
        limitMs: NAME_LIMIT_MS,
        url: '/app/speakers/api/discovery/identify/undo',
        payload: { operation_id: operationId },
        refused: UNDO_REFUSALS,
        check: () => this.read(`${OPERATIONS_URL}/${encodeURIComponent(operationId)}`, { fresh: true }),
        record: (saved) => (saved?.operation?.status === 'undone' ? saved.operation.undo_report : null),
        done: async (result, { held, here, failed }) => {
          if (!result.undo_report || typeof result.undo_report !== 'object') {
            failed({ state: 'refused' });
            return;
          }
          const summary = summarizeUndoReport(result);
          if (!summary.fully_restored) {
            const partial = window.JournalI18n.render('journal.window.speakers.who.undo.partial.count', [...speakerCountArgs('restored', summary.restored), ...speakerCountArgs('skipped', summary.skipped)]);
            if (here()) this.renderReceipt(receipt, partial);
            else this.notify(partial, receipt.entity_name);
            return;
          }
          if (here()) {
            this.requestSignature = '';
            this.requestId = '';
            this.notice = copyText(this.copy, COPY.UNDO_DONE);
          }
          await this.refreshFullyRestoredUndo(result, held, here);
        },
      });
    }

    async refreshFullyRestoredUndo(result, held, here) {
      try {
        await this.onFullyRestoredUndo({ ...held, result });
        if (!here()) return;
        this.presence = null;
        this.mainState = this.emptyMainState();
        const refreshed = await this.loadPresence();
        if (!refreshed && here()) {
          throw new Error('presence refresh failed');
        }
      } catch (error) {
        this.logError(error, { context: 'speakers-who-is-this:full-undo-refresh' });
        if (here()) {
          this.renderLoadError(() => this.refreshFullyRestoredUndo(result, held, here));
        }
      }
    }

    async dismissCluster(disposition) {
      const { clusterId, key } = this.voice();
      await this.change('.spk-who-exit-not-person, .spk-who-exit-off-list', copyText(this.copy, disposition === DISMISS_NOT_PERSON ? COPY.EXIT_NOT_PERSON : COPY.EXIT_OFF_LIST), {
        subject: `dismiss:${key}`,
        url: '/app/speakers/api/discovery/dismiss',
        payload: { cluster_id: clusterId, lines_digest: this.linesDigest, disposition },
        refused: VOICE_REFUSALS,
        out: {},
        // Only the reply can say so: a voice also leaves the list when it is
        // named, and when the journal looks for voices again.
        done: (result, { held, sheet, here }) => {
          if (here()) sheet.renderDismissed(disposition);
          sheet.onDismissed({ ...held, result });
        },
      });
    }

    renderDismissed(disposition) {
      const body = this.renderFrame('spk-who-dismissed-state');
      const key = disposition === DISMISS_NOT_PERSON ? COPY.NOT_PERSON_DONE : COPY.OFF_LIST_DONE;
      append(body, textEl(this.doc, 'p', 'spk-status spk-status-info spk-who-dismissed', copyText(this.copy, key)));
      this.focusInitial('dismissed');
    }

    renderLoadError(retry, text = copyText(this.copy, COPY.LOAD_ERROR)) {
      const body = this.renderFrame('spk-who-load-error-state');
      // What was done before this read still stands.
      if (this.notice) append(body, textEl(this.doc, 'p', 'spk-status spk-status-info spk-who-notice', this.notice));
      append(body, textEl(this.doc, 'p', 'spk-status spk-status-error', text));
      if (retry) append(body, buttonEl(this.doc, 'spk-overview-btn spk-who-retry', copyText(this.copy, COPY.ACTION_RETRY), retry));
      this.focusInitial('error');
    }

    focusableElements() {
      return Array.from(this.dialog.querySelectorAll(FOCUSABLE_SELECTOR))
        .filter((node) => !node.disabled && !node.hidden);
    }

    handleDialogKeydown(event) {
      if (event.key === 'Escape') {
        event.preventDefault();
        this.close();
        return;
      }
      if (event.key !== 'Tab') return;
      setTimeout(() => this.showWhole(this.doc.activeElement), 0);
      const focusable = this.focusableElements();
      if (!focusable.length) {
        event.preventDefault();
        this.dialog.focus();
        return;
      }
      const first = focusable[0];
      const last = focusable[focusable.length - 1];
      if (event.shiftKey && event.target === first) {
        event.preventDefault();
        last.focus();
      } else if (!event.shiftKey && event.target === last) {
        event.preventDefault();
        first.focus();
      }
    }
  }

  function init(options) {
    return new WhoIsThisController(options);
  }

  const SpeakersWhoIsThis = {
    init,
    isVoice,
    linesOf,
    summarizeUndoReport,
  };
  global.SpeakersWhoIsThis = SpeakersWhoIsThis;
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = SpeakersWhoIsThis;
  }
})(typeof window !== 'undefined' ? window : globalThis);
