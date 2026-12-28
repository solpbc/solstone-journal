// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Browse documents, notes, transcripts, photos, and screenshots by kind across
// the journal, optionally narrowed to a watched folder or manual import.

(function (global) {
  'use strict';

  const PATH = '/app/items/';
  const LIST_API = '/app/items/api/list';
  const ITEM_API = '/app/items/api/item';
  const SOURCES_PATH = '/app/sources/';
  const IMPORT_PATH = '/app/import/';
  const SLOW_MS = 1000;
  const PAGE_LIMIT = 200;
  const PHONE_PAGE_LIMIT = 50;
  const GALLERY_PAGE_LIMIT = 48;
  // The most rows the journal gives in one answer.
  const MOST_ROWS = 500;

  const KINDS = ['documents', 'notes', 'transcripts', 'photos', 'screenshots'];
  const SUBS = {
    documents: ['all', 'pdf', 'word-other', 'text'],
    notes: ['all', 'folders', 'obsidian', 'imported'],
    transcripts: ['all', 'audio', 'text'],
    photos: ['all', 'devices', 'folders', 'imported'],
    screenshots: ['all', 'devices', 'folders', 'imported'],
  };

  function t(id, args) {
    return global.JournalI18n.render(id, args);
  }

  function kindLabel(kind) {
    return t('journal.window.items.kind.' + kind);
  }

  function subLabel(kind, sub) {
    if (sub === 'all') return t('journal.window.items.sub.all');
    if (sub === 'pdf') return t('journal.window.items.sub.pdf');
    if (sub === 'word-other') return t('journal.window.items.sub.word.other');
    if (sub === 'text') {
      return kind === 'transcripts'
        ? t('journal.window.items.sub.text.transcripts')
        : t('journal.window.items.sub.text');
    }
    if (sub === 'folders') return t('journal.window.items.sub.folders');
    if (sub === 'obsidian') return t('journal.window.items.sub.obsidian');
    if (sub === 'imported') return t('journal.window.items.sub.imported');
    if (sub === 'audio') return t('journal.window.items.sub.audio');
    if (sub === 'devices') return t('journal.window.items.sub.devices');
    return sub;
  }

  // What a file is, said in the reader's language. A format's own name, such
  // as PDF or Markdown, is the same in every language.
  const FORMAT_WORDS = {
    text: 'journal.window.items.sub.text',
    audio: 'journal.window.items.sub.audio',
    transcript: 'journal.window.shared.import.item.kind.transcript',
  };
  function formatLabel(label) {
    return Object.hasOwn(FORMAT_WORDS, label) ? t(FORMAT_WORDS[label]) : label;
  }

  function stateFromSearch(search) {
    const params = new URLSearchParams(search || '');
    const rawKind = params.get('kind');
    const kind = KINDS.includes(rawKind) ? rawKind : null;
    const rawSub = params.get('sub');
    const sub = rawSub && kind && (SUBS[kind] || []).includes(rawSub) ? rawSub : 'all';
    const rawScope = (params.get('scope') || '').trim();
    const scope = rawScope && rawScope !== 'all' ? rawScope : 'all';
    const q = (params.get('q') || '').trim();
    const item = (params.get('item') || '').trim() || null;
    const day = (name) => (/^\d{4}-\d{2}-\d{2}$/.test(params.get(name) || '') ? params.get(name) : '');
    const from = day('from');
    const to = day('to');
    return { scope, kind, sub, q, from, to: datesCross(from, to) ? '' : to, item };
  }

  function datesCross(from, to) {
    return Boolean(from && to && from > to);
  }

  function urlFor(state) {
    const params = new URLSearchParams();
    if (state.scope && state.scope !== 'all') params.set('scope', state.scope);
    if (state.kind) params.set('kind', state.kind);
    if (state.sub && state.sub !== 'all') params.set('sub', state.sub);
    if (state.q) params.set('q', state.q);
    if (state.from) params.set('from', state.from);
    if (state.to) params.set('to', state.to);
    if (state.item) params.set('item', state.item);
    const query = params.toString();
    return query ? `${PATH}?${query}` : PATH;
  }

  function isNarrowListViewport() {
    return typeof global.matchMedia === 'function'
      && global.matchMedia('(max-width: 820px)').matches;
  }

  function pageLimit(kind) {
    if (kind === 'photos' || kind === 'screenshots') return GALLERY_PAGE_LIMIT;
    const narrowViewport = typeof global.matchMedia === 'function'
      && global.matchMedia('(max-width: 640px)').matches;
    return narrowViewport ? PHONE_PAGE_LIMIT : PAGE_LIMIT;
  }

  // `holding` is an item the answer must have in it, however far down it is.
  function listApiUrl(state, offset, { limit = pageLimit(state.kind), holding = null } = {}) {
    const params = new URLSearchParams();
    if (state.scope && state.scope !== 'all') params.set('scope', state.scope);
    if (state.kind) params.set('kind', state.kind);
    if (state.sub && state.sub !== 'all') params.set('sub', state.sub);
    if (state.q) params.set('q', state.q);
    if (state.from) params.set('day_from', state.from.replaceAll('-', ''));
    if (state.to) params.set('day_to', state.to.replaceAll('-', ''));
    params.set('limit', String(limit));
    if (offset > 0) params.set('offset', String(offset));
    if (holding) params.set('item', holding);
    return `${LIST_API}?${params.toString()}`;
  }

  // The first read of a list: the page with the item the address names, or as
  // much as was loaded where the owner left it.
  function firstListUrl(state, place) {
    if (!place) return listApiUrl(state, 0, { holding: state.item });
    const limit = Math.min(MOST_ROWS, Math.max(pageLimit(state.kind), Number(place.loaded) || 0));
    return listApiUrl(state, Number(place.start) || 0, { limit, holding: state.item || place.row || null });
  }

  function itemApiUrl(id) {
    return `${ITEM_API}?id=${encodeURIComponent(id)}`;
  }

  function formatDay(day) {
    if (!day || !/^\d{8}$/.test(day)) return day || '';
    if (global.JournalFormat && typeof global.JournalFormat.day === 'function') {
      return global.JournalFormat.day(day);
    }
    return `${day.slice(0, 4)}-${day.slice(4, 6)}-${day.slice(6, 8)}`;
  }

  function formatTime(clock, seconds) {
    const raw = String(clock || '').trim();
    if (!raw) return '';
    const match = /^(\d{2}):(\d{2})(?::(\d{2}))?$/.exec(raw);
    if (!match) return raw;
    const h = Number(match[1]);
    const m = Number(match[2]);
    const s = Number(match[3] || 0);
    if (h > 23 || m > 59 || s > 59) return raw;
    let formatted;
    if (global.JournalFormat && typeof global.JournalFormat.segmentTimeOfDay === 'function') {
      formatted = global.JournalFormat.segmentTimeOfDay(`${match[1]}${match[2]}${match[3] || '00'}_0`, { seconds: Boolean(seconds) });
    } else {
      const locale = global.JournalI18n && global.JournalI18n.formatLocale;
      formatted = new Date(2000, 0, 1, h, m, s)
        .toLocaleString(locale, { hour: 'numeric', minute: '2-digit', second: seconds ? '2-digit' : undefined });
    }
    return String(formatted).replace(/\s+([APap]\.?[Mm]\.?)/g, '\u00a0$1');
  }

  // The first line of a minute says the minute. A later line in the same minute
  // adds its seconds, unless it carries the very same time. A line that only
  // knows its place in a recording keeps the time it was written with.
  function turnTimes(turns) {
    const firstInMinute = new Map();
    return turns.map((turn) => {
      if (!turn.clock) return turn.time || '';
      const minute = turn.clock.slice(0, 5);
      if (!firstInMinute.has(minute)) firstInMinute.set(minute, turn.clock);
      return formatTime(turn.clock, firstInMinute.get(minute) !== turn.clock);
    });
  }

  // A photo or screenshot with nothing to name it by says what it is and when.
  function itemTitle(item) {
    if (item.title) return item.title;
    const untitled = {
      photos: 'journal.window.items.photo.untitled',
      screenshots: 'journal.window.items.screenshot.untitled',
    }[item.kind];
    return untitled ? [t(untitled), formatTime(item.time)].filter(Boolean).join(' \u00b7 ') : '';
  }

  // The folder of each note whose title another folder's note on the list
  // shares: its own name, or the whole path when the names are the same too.
  function sharedTitleFolders(items) {
    const folderOf = (item) => String(item.filename || '').split('/').slice(0, -1).join('/');
    const nameOf = (folder) => folder.slice(folder.lastIndexOf('/') + 1);
    const titleOf = (item) => String(item.title || '').trim().toLowerCase();
    const byTitle = new Map();
    items.filter((item) => item.kind === 'notes').forEach((item) => {
      if (!byTitle.has(titleOf(item))) byTitle.set(titleOf(item), new Set());
      byTitle.get(titleOf(item)).add(folderOf(item));
    });
    return (item) => {
      const folders = byTitle.get(titleOf(item));
      if (item.kind !== 'notes' || !folders || folders.size < 2) return '';
      const names = new Set(Array.from(folders, nameOf));
      return names.size === folders.size ? nameOf(folderOf(item)) : folderOf(item);
    };
  }

  function sameLabel(a, b) {
    const left = String(a || '').trim().toLowerCase();
    const right = String(b || '').trim().toLowerCase();
    return Boolean(left && right && left === right);
  }

  // Each import by id: `label` for the source menu, which tells imports of the
  // same kind apart by their date, `source` for an item's own line, where the
  // only date is the item's, and `day` for the opened item.
  function buildImportMap(imports) {
    const map = new Map();
    const list = Array.isArray(imports) ? imports : [];
    const entries = list.map((imp) => {
      const id = String((imp && imp.id) || '');
      const dateMatch = /^(\d{8})(?:_(\d{2})(\d{2}))?/.exec(id);
      const day = dateMatch ? formatDay(dateMatch[1]) : '';
      if (!imp || imp.has_filename !== false || !dateMatch) {
        const label = String((imp && imp.label) || id);
        return { id, label, source: label, day, hhmm: null, synthetic: false };
      }
      const source = imp.source_title ? String(imp.source_title).trim() : '';
      const hhmm = (dateMatch[2] && dateMatch[3]) ? `${dateMatch[2]}:${dateMatch[3]}` : null;
      return { id, label: [source, day].filter(Boolean).join(' \u00b7 '), source, day, hhmm, synthetic: true };
    });
    const labelCounts = new Map();
    entries.forEach((e) => {
      if (e.synthetic) labelCounts.set(e.label, (labelCounts.get(e.label) || 0) + 1);
    });
    entries.forEach((e) => {
      const clock = e.synthetic && labelCounts.get(e.label) > 1 ? formatTime(e.hhmm) : '';
      map.set(e.id, { label: clock ? `${e.label}, ${clock}` : e.label, source: e.source, day: e.day });
    });
    return map;
  }

  function importOf(record, imports) {
    return record && record.source_kind === 'import' && imports ? imports.get(record.source_id) : undefined;
  }

  function resolveSourceLabel(record, imports) {
    const imported = importOf(record, imports);
    if (imported) return imported.source;
    return (record && record.source_label) || '';
  }

  function formatSize(bytes) {
    if (typeof bytes !== 'number' || !Number.isFinite(bytes) || bytes < 0) return '';
    if (bytes >= 1e6) return `${global.JournalI18n.decimal(bytes / 1e6, 1)} MB`;
    if (bytes >= 1000) return `${Math.round(bytes / 1000)} KB`;
    return `${bytes} B`;
  }

  function el(doc, tag, className, text) {
    const node = doc.createElement(tag);
    if (className) node.className = className;
    if (text != null) node.textContent = text;
    return node;
  }

  function facetChip(doc, facet) {
    if (!facet || !facet.title) return null;
    const chip = el(doc, 'span', 'items-fchip');
    if (global.ConveyFacetMark && typeof global.ConveyFacetMark.node === 'function') {
      const mark = global.ConveyFacetMark.node(facet, 'sm');
      if (mark) chip.appendChild(mark);
    }
    chip.appendChild(el(doc, 'span', '', String(facet.title)));
    return chip;
  }

  function buildHeadingOutline(doc, proseEl) {
    const headings = Array.from(proseEl.querySelectorAll ? proseEl.querySelectorAll('h2, h3') : [])
      .filter((h) => (h.textContent || '').trim().length > 0);
    if (headings.length < 2) return null;
    const nav = el(doc, 'nav', 'items-outline');
    nav.appendChild(el(doc, 'span', 'items-outline-label', t('journal.window.items.reader.jump.to')));
    headings.slice(0, 14).forEach((heading, idx) => {
      const id = `items-sec-${idx}`;
      heading.setAttribute('id', id);
      const btn = el(doc, 'button', 'items-outline-btn', heading.textContent.trim());
      btn.setAttribute('type', 'button');
      btn.addEventListener('click', () => {
        if (typeof heading.scrollIntoView === 'function') {
          heading.scrollIntoView({ behavior: 'smooth', block: 'start' });
        }
      });
      nav.appendChild(btn);
    });
    return nav;
  }

  function renderMarkdownInto(doc, target, markdown) {
    if (global.AppServices && typeof global.AppServices.renderMarkdown === 'function') {
      target.innerHTML = global.AppServices.renderMarkdown(markdown || '');
    } else {
      target.textContent = String(markdown || '');
    }
  }

  function renderReaderBody(doc, container, detailState, opts) {
    container.textContent = '';
    container.setAttribute('data-asked-from', 'item');
    function makeCloseBtn() {
      if (!opts.onClose) return null;
      const closeBtn = el(doc, 'button', opts.closeClass || 'items-btn', t('journal.window.items.reader.close'));
      closeBtn.setAttribute('type', 'button');
      closeBtn.addEventListener('click', opts.onClose);
      return closeBtn;
    }
    if (detailState.status === 'idle') {
      container.appendChild(el(doc, 'p', 'items-lede', t('journal.window.items.reader.choose')));
      return;
    }
    if (detailState.status === 'loading') {
      const closeBtn = makeCloseBtn();
      if (closeBtn) {
        const actions = el(doc, 'div', 'items-reader-actions');
        actions.appendChild(closeBtn);
        container.appendChild(actions);
      }
      const loadingBody = el(doc, 'div', '');
      if (global.SurfaceState && typeof global.SurfaceState.loading === 'function') {
        loadingBody.innerHTML = global.SurfaceState.loading({
          text: t('journal.window.items.loading.detail'),
          busy: false,
        });
      } else {
        loadingBody.appendChild(el(doc, 'p', 'items-lede', t('journal.window.items.loading.detail')));
      }
      container.appendChild(loadingBody);
      return;
    }
    if (detailState.status === 'error' || !detailState.data) {
      const box = el(doc, 'div', 'items-state');
      box.setAttribute('role', 'alert');
      box.appendChild(el(doc, 'p', '', t(detailState.gone
        ? 'journal.window.items.response.error.item.not.found'
        : 'journal.window.items.error.item')));
      const actions = el(doc, 'div', 'items-state-actions');
      if (!detailState.gone) {
        const retry = el(doc, 'button', 'items-btn', t('journal.window.items.retry'));
        retry.setAttribute('type', 'button');
        retry.addEventListener('click', () => opts.retryItem());
        actions.appendChild(retry);
      }
      const closeBtn = makeCloseBtn();
      if (closeBtn) actions.appendChild(closeBtn);
      box.appendChild(actions);
      container.appendChild(box);
      return;
    }

    const d = detailState.data;
    const head = el(doc, 'header', 'items-reader-head');
    const titleWrap = el(doc, 'div', 'items-reader-heading');
    titleWrap.appendChild(el(doc, 'h2', 'items-reader-title', itemTitle(d)));
    const meta = el(doc, 'div', 'items-reader-meta');
    const sourceLabel = resolveSourceLabel(d, opts.importMap);
    const parts = [sourceLabel, formatDay(d.day), formatTime(d.time)].filter(Boolean);
    // A small copy has a name of the journal's own, which says nothing.
    if (!d.small_copy) {
      if (d.filename && !sameLabel(d.filename, d.title) && !sameLabel(d.filename, sourceLabel)) parts.push(d.filename);
      if (d.format_label) parts.push(formatLabel(d.format_label));
    }
    if (typeof d.pages === 'number' && d.pages > 0) {
      parts.push(t('journal.window.items.count.pages', [
        ['quantity', global.JournalI18n.cardinalQuantity(d.pages)],
        ['count', String(d.pages)],
      ]));
    }
    if (d.small_copy) parts.push(t('journal.window.items.reader.small.copy'));
    const sizeText = formatSize(d.size_bytes);
    if (sizeText) parts.push(sizeText);
    const imported = importOf(d, opts.importMap);
    if (imported && imported.day && imported.day !== formatDay(d.day)) parts.push(t('journal.window.items.reader.imported', [['day', imported.day]]));
    meta.appendChild(el(doc, 'span', '', parts.join('\u00a0\u00b7 ')));
    const chip = facetChip(doc, d.facet);
    if (chip) meta.appendChild(chip);
    titleWrap.appendChild(meta);
    head.appendChild(titleWrap);

    const actions = el(doc, 'div', 'items-reader-actions');
    if (d.day_href) {
      const openKey = (d.kind === 'transcripts')
        ? 'journal.window.items.reader.open.day'
        : 'journal.window.items.reader.open.photo.day';
      const dayLink = el(doc, 'a', 'items-day-link', t(openKey));
      dayLink.setAttribute('href', d.day_href);
      dayLink.setAttribute('data-place-part', 'day');
      actions.appendChild(dayLink);
    }
    const closeBtn = makeCloseBtn();
    if (closeBtn) actions.appendChild(closeBtn);
    head.appendChild(actions);
    container.appendChild(head);

    if (d.merged_fallback) {
      const notice = el(doc, 'div', 'items-notice');
      notice.appendChild(el(doc, 'p', '', t('journal.window.items.reader.merged.fallback')));
      container.appendChild(notice);
    }
    if (d.truncated) {
      const notice = el(doc, 'div', 'items-notice');
      notice.appendChild(el(doc, 'p', '', t('journal.window.items.reader.truncated')));
      container.appendChild(notice);
    }

    if (d.kind === 'photos' || d.kind === 'screenshots') {
      if (d.media_url) {
        const mediaWrap = el(doc, 'div', 'items-inspector-media');
        const img = el(doc, 'img', 'items-inspector-img');
        img.setAttribute('src', d.media_url);
        img.setAttribute('alt', itemTitle(d));
        mediaWrap.appendChild(img);
        container.appendChild(mediaWrap);
      }
      const described = (label, text) => {
        container.appendChild(el(doc, 'p', 'items-caption-label', t(label)));
        container.appendChild(el(doc, 'p', 'items-caption-text', text));
      };
      if (d.description) described('journal.window.items.reader.ai.description', d.description);
      if (d.caption_markdown) {
        const prose = el(doc, 'div', 'items-prose');
        renderMarkdownInto(doc, prose, d.caption_markdown);
        const screenText = d.caption_source === 'screen_text';
        if (screenText && d.media_url) {
          // Every word on the screen, for finding it more than for reading. It
          // stays as the owner left it when the item is drawn again.
          const fold = el(doc, 'details', 'items-screen-text');
          fold.appendChild(el(doc, 'summary', '', t('journal.window.items.reader.screen.text')));
          fold.appendChild(prose);
          fold.open = Boolean(detailState.textOpen);
          fold.addEventListener('toggle', () => { detailState.textOpen = fold.open; });
          container.appendChild(fold);
        } else {
          if (d.caption_source === 'ai_description') {
            container.appendChild(el(doc, 'p', 'items-caption-label', t('journal.window.items.reader.ai.description')));
          } else if (screenText) {
            container.appendChild(el(doc, 'p', 'items-caption-label', t('journal.window.items.reader.screen.text')));
          }
          container.appendChild(prose);
        }
      } else if (!d.description && !d.photo_text) {
        container.appendChild(el(doc, 'p', 'items-lede', t('journal.window.items.reader.no.description')));
      }
      if (d.photo_text) {
        container.appendChild(el(doc, 'p', 'items-caption-label', t('journal.window.items.reader.photo.text')));
        const words = el(doc, 'div', 'items-prose');
        renderMarkdownInto(doc, words, d.photo_text);
        container.appendChild(words);
      }
      return;
    }

    if (d.audio_url) {
      const audio = el(doc, 'audio', 'items-audio');
      audio.setAttribute('controls', '');
      audio.setAttribute('preload', 'metadata');
      audio.setAttribute('aria-label', t('journal.window.items.audio.player.label'));
      audio.setAttribute('src', d.audio_url);
      container.appendChild(audio);
    }

    if (Array.isArray(d.turns) && d.turns.length > 0) {
      const list = el(doc, 'ol', 'items-turns');
      const times = turnTimes(d.turns);
      d.turns.forEach((turn, idx) => {
        const li = el(doc, 'li', 'items-turn');
        if (turn.speaker || times[idx]) {
          const th = el(doc, 'div', 'items-turn-head');
          if (turn.speaker) th.appendChild(el(doc, 'span', 'items-turn-speaker', turn.speaker));
          if (times[idx]) th.appendChild(el(doc, 'span', '', times[idx]));
          li.appendChild(th);
        }
        li.appendChild(el(doc, 'p', 'items-turn-text', turn.text || ''));
        list.appendChild(li);
      });
      container.appendChild(list);
      return;
    }

    if (d.markdown) {
      const prose = el(doc, 'div', 'items-prose');
      renderMarkdownInto(doc, prose, d.markdown);
      const outline = buildHeadingOutline(doc, prose);
      if (outline) container.appendChild(outline);
      container.appendChild(prose);
    }
  }

  function renderEmptyState(doc, payload, state, opts) {
    const box = el(doc, 'div', 'items-state items-empty');
    if (state.q || state.from || state.to) {
      box.appendChild(el(doc, 'p', 'items-empty-heading', t('journal.window.items.empty.filter')));
      const clearBtn = el(doc, 'button', 'items-btn', t('journal.window.items.action.clear.filter'));
      clearBtn.setAttribute('type', 'button');
      clearBtn.setAttribute('data-focus-key', 'clear');
      clearBtn.addEventListener('click', () => opts.clearFilter({ dates: true }));
      box.appendChild(clearBtn);
      return box;
    }

    const scopeInfo = payload.scope || { kind: 'all' };
    const activeKind = payload.kind || 'documents';
    if (scopeInfo.kind === 'all' && Number(payload.total_all || 0) === 0) {
      box.appendChild(el(doc, 'p', 'items-empty-heading', t('journal.window.items.empty.journal.heading')));
      box.appendChild(el(doc, 'p', '', t('journal.window.items.empty.journal.body')));
      const actions = el(doc, 'div', 'items-state-actions');
      const sourcesLink = el(doc, 'a', 'items-action-link', t('journal.window.items.empty.action.sources'));
      sourcesLink.setAttribute('href', SOURCES_PATH);
      const importLink = el(doc, 'a', 'items-action-link', t('journal.window.items.empty.action.import'));
      importLink.setAttribute('href', IMPORT_PATH);
      actions.appendChild(sourcesLink);
      actions.appendChild(importLink);
      box.appendChild(actions);
      return box;
    }

    if (
      scopeInfo.kind === 'folder'
      && Array.isArray(scopeInfo.enabled_kinds)
      && !scopeInfo.enabled_kinds.includes(activeKind)
    ) {
      box.setAttribute('data-empty-reason', 'folder-kind-off');
      box.appendChild(el(doc, 'p', '', t('journal.window.items.empty.folder.kind.off', [
        ['kind', kindLabel(activeKind)],
        ['folder', String(scopeInfo.label || '')],
      ])));
      return box;
    }

    const activeSub = payload.sub || 'all';
    if (activeSub !== 'all') {
      box.setAttribute('data-empty-reason', 'sub-empty');
      box.appendChild(el(doc, 'p', '', t('journal.window.items.empty.sub', [
        ['sub', subLabel(activeKind, activeSub)],
      ])));
      return box;
    }

    if (scopeInfo.kind !== 'all') {
      box.setAttribute('data-empty-reason', 'scope-kind-empty');
      box.appendChild(el(doc, 'p', '', t('journal.window.items.empty.scope.kind', [
        ['kind', kindLabel(activeKind)],
        ['scope', String(scopeInfo.label || '')],
      ])));
      return box;
    }

    box.setAttribute('data-empty-reason', 'kind-empty');
    box.appendChild(el(doc, 'p', '', t('journal.window.items.empty.kind', [
      ['kind', kindLabel(activeKind)],
    ])));
    return box;
  }

  function formatCount(value) {
    const n = Number(value || 0);
    if (!Number.isFinite(n)) return '0';
    return n.toLocaleString(global.JournalI18n && global.JournalI18n.formatLocale);
  }

  function renderLoadingBox(doc, inline) {
    const box = el(doc, 'div', inline ? 'items-state items-state--inline' : 'items-state');
    if (global.SurfaceState && typeof global.SurfaceState.loading === 'function') {
      box.innerHTML = global.SurfaceState.loading({
        text: t('journal.window.items.loading'),
        busy: false,
      });
    } else {
      box.appendChild(el(doc, 'p', '', t('journal.window.items.loading')));
    }
    return box;
  }

  // The kind tabs are one row that slides. A new drawing keeps the row where it
  // was, moved only as far as the selected tab needs to stand clear of the fades
  // at either end. This runs once the whole view is in place: measuring part way
  // through would also lose how far down the page the owner was.
  const KIND_BAR_FADE = 32;

  function settleKindBar(bar) {
    if (!bar || typeof bar.clientWidth !== 'number' || typeof bar.getBoundingClientRect !== 'function') return;
    const tab = bar.querySelector('[aria-selected="true"]');
    if (tab) {
      const frame = bar.getBoundingClientRect();
      const box = tab.getBoundingClientRect();
      if (box.left < frame.left + KIND_BAR_FADE) {
        bar.scrollLeft -= frame.left + KIND_BAR_FADE - box.left;
      } else if (box.right > frame.right - KIND_BAR_FADE) {
        bar.scrollLeft += box.right - (frame.right - KIND_BAR_FADE);
      }
    }
    markKindBarEnds(bar);
  }

  function markKindBarEnds(bar) {
    const left = bar.scrollLeft || 0;
    bar.setAttribute('data-at-start', left <= 2 ? 'true' : 'false');
    bar.setAttribute('data-at-end', left + bar.clientWidth >= bar.scrollWidth - 2 ? 'true' : 'false');
  }

  function renderListError(doc, model, opts) {
    const box = el(doc, 'div', 'items-state items-error');
    box.setAttribute('role', 'alert');
    box.appendChild(el(doc, 'p', '', t('journal.window.items.error.list')));
    const actions = el(doc, 'div', 'items-state-actions');
    const act = (key, text, run) => {
      const button = el(doc, 'button', 'items-btn', text);
      button.setAttribute('type', 'button');
      button.setAttribute('data-focus-key', key);
      button.addEventListener('click', run);
      actions.appendChild(button);
    };
    act('retry', t('journal.window.items.retry'), () => opts.reload());
    // With a list on the page the field above it does this.
    if (model.state.q && !model.payload) act('clear', t('journal.window.items.action.clear.filter'), () => opts.clearFilter());
    box.appendChild(actions);
    const said = global.SurfaceState?.errorDetail?.(model.listError);
    if (said) {
      const detail = el(doc, 'div', 'items-error-detail');
      detail.innerHTML = said;
      box.appendChild(detail);
    }
    return box;
  }

  // Rows before the first one loaded, when the list was opened further down.
  function addNewer(doc, parent, model, opts) {
    if (!model.start || model.listStatus === 'error') return;
    const button = el(doc, 'button', 'items-more-btn', t('journal.window.items.show.newer', [['remaining', formatCount(model.start)]]));
    button.setAttribute('type', 'button');
    button.setAttribute('data-focus-key', 'newer');
    button.addEventListener('click', () => opts.loadNewer());
    parent.appendChild(button);
    if (model.loadMoreError === 'newer') parent.appendChild(moreError(doc));
  }

  function moreError(doc) {
    const note = el(doc, 'p', 'items-more-error', t('journal.window.items.error.more'));
    note.setAttribute('role', 'alert');
    return note;
  }

  function render(doc, root, model, opts) {
    const before = root.querySelector('.items-kind-bar');
    const slid = (before && before.scrollLeft) || 0;
    const readiness = renderView(doc, root, model, opts);
    const bar = root.querySelector('.items-kind-bar');
    if (bar) {
      bar.scrollLeft = slid;
      settleKindBar(bar);
      if (typeof global.ResizeObserver === 'function') {
        new global.ResizeObserver(() => settleKindBar(bar)).observe(bar);
      }
    }
    return readiness;
  }

  // Names the days, while they are few enough to look at.
  function degradedNotice(days) {
    if (!days.length || days.length > 3) return t('journal.window.items.notice.degraded');
    const named = days.map((day) => global.JournalI18n.dateInSentence(formatDay(day)));
    return t('journal.window.items.notice.degraded.days', [['days', typeof Intl.ListFormat === 'function'
      ? new Intl.ListFormat(global.JournalI18n.formatLocale, { type: 'conjunction' }).format(named)
      : named.join(', ')]]);
  }

  function filterField(doc, state, opts) {
    const filterGroup = el(doc, 'div', 'items-control-group items-control-group--filter');
    const filterLabel = el(doc, 'label', 'items-visually-hidden', t('journal.window.items.filter.label'));
    filterLabel.setAttribute('for', 'items-filter');
    const filterInput = el(doc, 'input', 'items-filter');
    filterInput.setAttribute('id', 'items-filter');
    filterInput.setAttribute('data-focus-key', 'query');
    filterInput.setAttribute('type', 'search');
    filterInput.setAttribute('autocomplete', 'off');
    filterInput.setAttribute('placeholder', t('journal.window.items.filter.placeholder'));
    filterInput.value = state.q || '';
    filterInput.addEventListener('input', () => opts.setQuery(filterInput.value));
    filterInput.addEventListener('keydown', (event) => {
      if (event && event.key === 'Escape' && filterInput.value) {
        filterInput.value = '';
        opts.clearFilter();
      }
    });
    // On a phone the hint stands above the field, where a long one can wrap.
    const filterHint = el(doc, 'span', 'items-filter-hint', t('journal.window.items.filter.placeholder'));
    filterHint.setAttribute('aria-hidden', 'true');
    filterGroup.appendChild(filterLabel);
    filterGroup.appendChild(filterHint);
    filterGroup.appendChild(filterInput);
    return filterGroup;
  }

  // The first and last day of the list, both in it.
  function dateFields(doc, opts) {
    const group = el(doc, 'div', 'items-dates');
    const field = (name, label) => {
      const pair = el(doc, 'div', 'items-control-group items-control-group--date');
      const said = el(doc, 'label', 'items-control-label', t(label));
      said.setAttribute('for', `items-${name}`);
      const input = el(doc, 'input', 'items-filter');
      input.setAttribute('id', `items-${name}`);
      input.setAttribute('data-focus-key', name);
      input.setAttribute('type', 'date');
      pair.appendChild(said);
      pair.appendChild(input);
      group.appendChild(pair);
      return input;
    };
    const from = field('from', 'journal.window.search.date.from');
    const to = field('to', 'journal.window.search.date.through');
    // While a year is typed it reads 0002, then 0020: not a day to look for yet.
    const typing = (input) => input.value.startsWith('0');
    [from, to].forEach((input) => input.addEventListener('change', () => {
      if (typing(from) || typing(to)) return;
      // The list goes to these days next, so they aren't written over what is typed by then.
      [from, to].forEach((each) => each.setAttribute('data-shown', each.value));
      opts.setDates(from.value, to.value);
    }));
    return group;
  }

  function showDates(doc, group, state) {
    ['from', 'to'].forEach((name) => {
      const input = group.querySelector(`#items-${name}`);
      // A date half typed stays, until the list is on other days than it was.
      const moved = input.getAttribute('data-shown') !== state[name];
      if ((moved || input !== doc.activeElement) && input.value !== state[name]) input.value = state[name];
      input.setAttribute('data-shown', state[name]);
    });
  }

  function clearExcept(parent, kept) {
    Array.from(parent.children).forEach((child) => { if (child !== kept) child.remove(); });
  }

  function renderView(doc, root, model, opts) {
    // The date fields stay where they are from one drawing to the next: taking
    // one out of the page closes the calendar that is open on it.
    const dates = model.payload ? root.querySelector('.items-dates') : null;
    const held = dates && root.querySelector('#items-controls');
    if (held) {
      clearExcept(root, held);
      clearExcept(held, dates);
    } else {
      root.textContent = '';
    }
    const above = (node) => (held ? root.insertBefore(node, held) : root.appendChild(node));

    const head = el(doc, 'header', 'items-head');
    const copy = el(doc, 'div', 'items-head-copy');
    copy.appendChild(el(doc, 'h1', 'page-title', t('journal.window.items.title')));
    if (model.payload) {
      // Shown only where the view is narrow; the stylesheet decides.
      const on = model.state.scope !== 'all' || Boolean(model.state.q || model.state.from || model.state.to);
      const toggle = el(doc, 'button', 'items-btn items-filters-toggle', t(on
        ? 'journal.window.items.filters.toggle.on'
        : 'journal.window.items.filters.toggle'));
      toggle.setAttribute('type', 'button');
      toggle.setAttribute('data-focus-key', 'filters');
      toggle.setAttribute('data-on', on ? 'true' : 'false');
      toggle.setAttribute('aria-expanded', model.filtersOpen ? 'true' : 'false');
      toggle.setAttribute('aria-controls', 'items-controls');
      toggle.addEventListener('click', () => opts.toggleFilters());
      copy.appendChild(toggle);
    }
    copy.appendChild(el(doc, 'p', 'items-lede', t('journal.window.items.subtitle')));
    head.appendChild(copy);
    above(head);

    const pinHost = el(doc, 'div', 'items-pin-offer');
    pinHost.setAttribute('id', 'items-pin-offer');
    pinHost.setAttribute('hidden', '');
    above(pinHost);

    if (!model.payload) {
      // After a first read that failed, the filter stays in reach, also while the
      // next one is on its way.
      if (model.listError) {
        const controls = el(doc, 'div', 'items-controls');
        controls.appendChild(filterField(doc, model.state, opts));
        root.appendChild(controls);
      }
      const loading = model.listStatus === 'loading';
      root.appendChild(loading ? renderLoadingBox(doc, false) : renderListError(doc, model, opts));
      return loading ? 'loading' : 'error';
    }

    const payload = model.payload;
    const state = model.state;
    const activeKind = payload.kind || 'documents';
    const activeSub = payload.sub || 'all';
    const counts = payload.counts || {};
    const subCounts = payload.sub_counts || {};
    const items = model.items || [];

    if (
      Number(payload.total_all || 0) > 0
      && global.solShellChrome
      && typeof global.solShellChrome.mountPinOffer === 'function'
    ) {
      global.solShellChrome.mountPinOffer(pinHost, {
        view: 'items',
        message: t('journal.window.pin.offer.items.text'),
      });
    }

    // Controls: scope selector + filter input + dates.
    const controls = held || el(doc, 'div', 'items-controls');
    const beforeDates = (node) => (held ? controls.insertBefore(node, dates) : controls.appendChild(node));
    controls.setAttribute('id', 'items-controls');
    controls.setAttribute('data-open', model.filtersOpen ? 'true' : 'false');

    const scopeGroup = el(doc, 'div', 'items-control-group');
    const scopeLabel = el(doc, 'label', 'items-control-label', t('journal.window.items.scope.label'));
    scopeLabel.setAttribute('for', 'items-scope');
    const select = el(doc, 'select', 'items-select');
    select.setAttribute('id', 'items-scope');
    select.setAttribute('data-focus-key', 'scope');

    const allOpt = el(doc, 'option', '', t('journal.window.items.scope.all'));
    allOpt.setAttribute('value', 'all');
    if (state.scope === 'all') allOpt.setAttribute('selected', '');
    select.appendChild(allOpt);

    const folders = (payload.scopes && payload.scopes.folders) || [];
    if (folders.length > 0) {
      const fg = el(doc, 'optgroup', '');
      fg.setAttribute('label', t('journal.window.items.scope.group.folders'));
      folders.forEach((f) => {
        const val = 'folder:' + f.id;
        const opt = el(doc, 'option', '', `${f.name} (${formatCount(f.count)})`);
        opt.setAttribute('value', val);
        if (state.scope === val) opt.setAttribute('selected', '');
        fg.appendChild(opt);
      });
      select.appendChild(fg);
    }

    const imports = (payload.scopes && payload.scopes.imports) || [];
    const importMap = buildImportMap(imports);
    if (imports.length > 0) {
      const ig = el(doc, 'optgroup', '');
      ig.setAttribute('label', t('journal.window.items.scope.group.imports'));
      imports.forEach((imp) => {
        const val = 'import:' + imp.id;
        const label = (importMap.get(imp.id) || imp).label;
        const opt = el(doc, 'option', '', `${label} (${formatCount(imp.count)})`);
        opt.setAttribute('value', val);
        if (state.scope === val) opt.setAttribute('selected', '');
        ig.appendChild(opt);
      });
      select.appendChild(ig);
    }

    select.value = state.scope;
    select.addEventListener('change', () => opts.setScope(select.value || 'all'));
    scopeGroup.appendChild(scopeLabel);
    scopeGroup.appendChild(select);
    beforeDates(scopeGroup);

    beforeDates(filterField(doc, state, opts));
    if (!held) {
      controls.appendChild(dateFields(doc, opts));
      root.appendChild(controls);
    }
    if (model.datesCross) {
      const notice = el(doc, 'p', 'items-dates-error', t('journal.window.search.date.invalid'));
      notice.setAttribute('role', 'alert');
      root.appendChild(notice);
    } else {
      showDates(doc, controls.querySelector('.items-dates'), state);
    }

    if (payload.scope && payload.scope.missing) {
      const notice = el(doc, 'div', 'items-notice');
      notice.setAttribute('data-notice', 'scope-missing');
      notice.appendChild(el(doc, 'p', '', t('journal.window.items.notice.scope.missing')));
      const resetBtn = el(doc, 'button', 'items-btn', t('journal.window.items.action.show.all'));
      resetBtn.setAttribute('type', 'button');
      resetBtn.setAttribute('data-focus-key', 'reset');
      resetBtn.addEventListener('click', () => opts.setScope('all'));
      notice.appendChild(resetBtn);
      root.appendChild(notice);
    }

    if (payload.degraded) {
      const notice = el(doc, 'div', 'items-notice');
      notice.setAttribute('data-notice', 'degraded');
      notice.appendChild(el(doc, 'p', '', degradedNotice(payload.degraded_days || [])));
      root.appendChild(notice);
    }

    // Row 1: Primary kind tabs.
    const kindBar = el(doc, 'div', 'items-kind-bar');
    kindBar.setAttribute('role', 'tablist');
    kindBar.setAttribute('aria-label', t('journal.window.items.tabs.kind.label'));
    KINDS.forEach((k) => {
      const btn = el(doc, 'button', 'items-kind-tab');
      btn.setAttribute('type', 'button');
      btn.setAttribute('role', 'tab');
      btn.setAttribute('data-kind', k);
      btn.setAttribute('data-focus-key', `kind:${k}`);
      btn.setAttribute('aria-selected', k === activeKind ? 'true' : 'false');
      btn.appendChild(el(doc, 'span', '', kindLabel(k)));
      btn.appendChild(el(doc, 'span', 'items-tab-count', formatCount(counts[k])));
      btn.addEventListener('click', () => opts.setKind(k));
      kindBar.appendChild(btn);
    });
    kindBar.addEventListener('scroll', () => markKindBarEnds(kindBar));
    root.appendChild(kindBar);

    // Row 2: Sub-tabs for the active kind. One with nothing in it is left out
    // unless it's the one selected, and so is the row when it offers no choice.
    const filled = (SUBS[activeKind] || []).filter((s) => s !== 'all' && Number(subCounts[s] || 0) > 0);
    if (filled.length > 1 || (activeSub !== 'all' && !filled.includes(activeSub))) {
      const subBar = el(doc, 'div', 'items-sub-bar');
      subBar.setAttribute('role', 'tablist');
      subBar.setAttribute('aria-label', t('journal.window.items.tabs.sub.label'));
      SUBS[activeKind].filter((s) => s === 'all' || s === activeSub || filled.includes(s)).forEach((s) => {
        const btn = el(doc, 'button', 'items-sub-tab');
        btn.setAttribute('type', 'button');
        btn.setAttribute('role', 'tab');
        btn.setAttribute('data-sub', s);
        btn.setAttribute('data-focus-key', `sub:${s}`);
        btn.setAttribute('aria-selected', s === activeSub ? 'true' : 'false');
        btn.appendChild(el(doc, 'span', '', subLabel(activeKind, s)));
        btn.appendChild(el(doc, 'span', 'items-sub-count', formatCount(subCounts[s])));
        btn.addEventListener('click', () => opts.setSub(s));
        subBar.appendChild(btn);
      });
      root.appendChild(subBar);
    }

    // The list under these is still the last one read.
    if (model.listStatus === 'loading' && model.slow) root.appendChild(renderLoadingBox(doc, true));
    if (model.listStatus === 'error') root.appendChild(renderListError(doc, model, opts));

    if (items.length === 0) {
      root.appendChild(renderEmptyState(doc, payload, state, opts));
      return Number(payload.total_all || 0) === 0 ? 'empty' : 'content';
    }

    if (activeKind === 'photos' || activeKind === 'screenshots') {
      const wrap = el(doc, 'section', 'items-gallery-wrap');
      const inspectorSlot = el(doc, 'div', 'items-inspector-slot');
      if (model.selectedId) {
        const inspector = el(doc, 'article', 'items-inspector');
        renderReaderBody(doc, inspector, model.detail, {
          retryItem: opts.retryItem,
          onClose: () => opts.closeItem(),
          importMap,
        });
        inspectorSlot.appendChild(inspector);
      }
      wrap.appendChild(inspectorSlot);
      addNewer(doc, wrap, model, opts);
      const grid = el(doc, 'div', 'items-gallery');
      grid.setAttribute('role', 'listbox');
      grid.setAttribute('aria-label', t('journal.window.items.list.label'));
      // Where they all come from the same place, saying so on each says nothing.
      const mixed = new Set(items.map((item) => resolveSourceLabel(item, importMap))).size > 1;
      items.forEach((item) => {
        const tile = el(doc, 'button', 'items-tile');
        tile.setAttribute('type', 'button');
        tile.setAttribute('role', 'option');
        tile.setAttribute('data-item-id', item.id);
        tile.setAttribute('data-place', item.id);
        tile.setAttribute('aria-selected', item.id === model.selectedId ? 'true' : 'false');
        const media = el(doc, 'div', 'items-tile-media');
        if (item.media_url) {
          const img = el(doc, 'img', 'items-tile-img');
          img.setAttribute('src', item.media_url);
          img.setAttribute('alt', itemTitle(item));
          img.setAttribute('loading', 'lazy');
          media.appendChild(img);
        } else {
          media.appendChild(el(doc, 'span', 'items-tile-placeholder', item.snippet || itemTitle(item)));
        }
        tile.appendChild(media);
        const cap = el(doc, 'div', 'items-tile-caption');
        cap.appendChild(el(doc, 'span', 'items-tile-title', itemTitle(item)));
        cap.appendChild(el(doc, 'span', 'items-tile-meta', [
          mixed ? resolveSourceLabel(item, importMap) : '',
          formatDay(item.day),
          // One with no title of its own already has its time for one.
          item.title ? formatTime(item.time) : '',
        ].filter(Boolean).join(' \u00b7 ')));
        tile.appendChild(cap);
        tile.addEventListener('click', () => opts.selectItem(item.id));
        grid.appendChild(tile);
      });
      wrap.appendChild(grid);
      if (payload.has_more && model.listStatus !== 'error') {
        const remaining = Math.max(0, Number(payload.total_matching || 0) - (model.start || 0) - items.length);
        const moreBtn = el(doc, 'button', 'items-more-btn', t('journal.window.items.show.more', [['remaining', formatCount(remaining)]]));
        moreBtn.setAttribute('type', 'button');
        moreBtn.setAttribute('data-focus-key', 'more');
        moreBtn.addEventListener('click', () => opts.loadMore());
        wrap.appendChild(moreBtn);
        if (model.loadMoreError === 'more') wrap.appendChild(moreError(doc));
      }
      root.appendChild(wrap);
      return 'content';
    }

    // Two-pane master-detail for documents, notes, transcripts.
    const split = el(doc, 'section', 'items-split');
    split.setAttribute('data-has-selection', model.selectedId ? 'true' : 'false');
    const listCol = el(doc, 'div', 'items-list-col');
    listCol.setAttribute('role', 'listbox');
    listCol.setAttribute('aria-label', t('journal.window.items.list.label'));
    listCol.setAttribute('data-place-scroll', 'list');
    addNewer(doc, listCol, model, opts);
    const folderFor = sharedTitleFolders(items);
    items.forEach((item) => {
      const row = el(doc, 'button', 'items-row');
      row.setAttribute('type', 'button');
      row.setAttribute('role', 'option');
      row.setAttribute('data-item-id', item.id);
      row.setAttribute('data-place', item.id);
      row.setAttribute('aria-selected', item.id === model.selectedId ? 'true' : 'false');

      const top = el(doc, 'div', 'items-row-top');
      top.appendChild(el(doc, 'span', 'items-row-title', item.title || ''));
      if (item.format_label) {
        top.appendChild(el(doc, 'span', 'items-row-badge', formatLabel(item.format_label)));
      }
      row.appendChild(top);

      const meta = el(doc, 'div', 'items-row-meta');
      meta.appendChild(el(doc, 'span', '', [
        resolveSourceLabel(item, importMap),
        folderFor(item),
        formatDay(item.day),
        formatTime(item.time),
      ].filter(Boolean).join(' \u00b7 ')));
      const chip = facetChip(doc, item.facet);
      if (chip) meta.appendChild(chip);
      row.appendChild(meta);

      if (item.snippet && !sameLabel(item.snippet, item.title)) {
        row.appendChild(el(doc, 'span', 'items-row-snippet', item.snippet));
      }
      row.addEventListener('click', () => opts.selectItem(item.id));
      listCol.appendChild(row);
    });

    if (payload.has_more && model.listStatus !== 'error') {
      const remaining = Math.max(0, Number(payload.total_matching || 0) - (model.start || 0) - items.length);
      const moreBtn = el(doc, 'button', 'items-more-btn', t('journal.window.items.show.more', [['remaining', formatCount(remaining)]]));
      moreBtn.setAttribute('type', 'button');
      moreBtn.setAttribute('data-focus-key', 'more');
      moreBtn.addEventListener('click', () => opts.loadMore());
      listCol.appendChild(moreBtn);
      if (model.loadMoreError === 'more') listCol.appendChild(moreError(doc));
    }

    const reader = el(doc, 'article', 'items-reader');
    renderReaderBody(doc, reader, model.detail, {
      retryItem: opts.retryItem,
      closeClass: 'items-btn items-reader-close',
      onClose: () => opts.closeItem(),
      importMap,
    });

    split.appendChild(listCol);
    split.appendChild(reader);
    root.appendChild(split);
    return 'content';
  }

  const needs = (route, read) => read(firstListUrl(stateFromSearch(route.search), route.place));

  function mount(ctx) {
    const doc = global.document;
    const root = doc.getElementById('items-root');
    if (!root) throw new Error('items has no root');

    let state = stateFromSearch(global.location.search);
    let listStatus = 'loading';
    // What the last read of the list failed with, until one is answered.
    let listError = null;
    // Which end of the list couldn't be read, if one couldn't.
    let loadMoreError = null;
    let payload = null;
    let items = [];
    // How many rows of the list come before the first one loaded.
    let start = 0;
    // The list the rows are of, and the one the address asks for.
    let drawnList = null;
    // The dates in the fields are the wrong way round, so the list keeps the ones before.
    let datesCrossed = false;
    const listNow = () => listApiUrl(state, 0, { limit: 0 });
    // Where the owner left this view, until its list is read.
    let place = ctx.place || null;
    let selectedId = state.item;
    let detail = { status: 'idle', id: null, data: null };
    let filtersOpen = Boolean(place && place.filters);
    let listSerial = 0;
    let itemSerial = 0;
    let debounceTimer = 0;
    let slowTimer = 0;
    let slow = false;
    // The list read that is out, so the next one can cut it off.
    let listRead = null;
    let reported = null;
    // The kind the journal chose for an address that names none.
    let defaultKind = null;
    // The item opened from the list as it is drawn, and how far down the page
    // the owner was. `step` is while its history entry follows the list's own,
    // so that closing it is a step back.
    let opened = null;

    // Every paint draws the controls again. Put focus back on the one that had
    // it, or on the nearest one still there.
    function restoreFocus(key) {
      const nearest = {
        clear: ['query', 'filters'],
        query: ['filters'],
        scope: ['filters'],
        reset: ['scope', 'filters'],
      }[key] || [];
      const named = (name) => root.querySelector(`[data-focus-key="${name}"]`);
      const candidates = [key, ...nearest].map(named);
      if (key === 'more') candidates.push(root.querySelectorAll('[data-item-id]')[items.length - 1]);
      if (key === 'newer') candidates.push(root.querySelector('[data-item-id]'));
      candidates.push(named(`kind:${state.kind || (payload && payload.kind)}`), root);
      candidates.some((node) => {
        if (!node || typeof node.focus !== 'function') return false;
        node.focus({ preventScroll: true });
        return doc.activeElement === node;
      });
    }

    const rowOf = (id) => Array.from(root.querySelectorAll('[data-item-id]'))
      .find((node) => node.getAttribute('data-item-id') === id);

    // The list beside its reader scrolls by itself on a wide screen. Elsewhere
    // the page does.
    function ownScroller() {
      const list = root.querySelector('.items-list-col');
      return list && list.scrollHeight > list.clientHeight + 1 ? list : null;
    }

    function firstRowInView() {
      if (typeof global.innerHeight !== 'number') return null;
      const top = ownScroller() ? ownScroller().getBoundingClientRect().top : topEdge();
      return Array.from(root.querySelectorAll('[data-item-id]'))
        .find((node) => node.getBoundingClientRect().bottom > top) || null;
    }

    // The first row in view keeps its place when the same list is drawn anew. At
    // the top there is nothing to keep, unless rows go in above it.
    function holdRows(above) {
      const row = drawnList === listNow() ? firstRowInView() : null;
      const own = Boolean(ownScroller());
      if (!row || !(above || (own ? ownScroller().scrollTop : global.scrollY))) return () => {};
      const id = row.getAttribute('data-item-id');
      const from = row.getBoundingClientRect().top;
      return () => {
        const now = rowOf(id);
        const by = now ? now.getBoundingClientRect().top - from : 0;
        if (!by) return;
        if (ownScroller()) ownScroller().scrollTop += by;
        else if (!own) global.scrollBy(0, by);
      };
    }

    function paint({ above = false } = {}) {
      if (ctx.disposed) return;
      const letGo = holdRows(above);
      const activeEl = doc.activeElement;
      const focusKey = activeEl && activeEl.getAttribute ? activeEl.getAttribute('data-focus-key') : null;
      const selStart = focusKey === 'query' ? activeEl.selectionStart : null;
      const selEnd = focusKey === 'query' ? activeEl.selectionEnd : null;
      const typed = focusKey === 'query' ? activeEl.value : '';

      const readiness = render(doc, root, {
        state,
        listStatus,
        listError,
        slow,
        loadMoreError,
        payload,
        items,
        start,
        selectedId,
        detail,
        filtersOpen,
        datesCross: datesCrossed,
      }, opts);
      letGo();

      markStale();
      if (focusKey) restoreFocus(focusKey);
      if (selStart != null && selEnd != null) {
        const nextInput = root.querySelector('[data-focus-key="query"]');
        // A space at the end of what is being typed isn't part of the filter.
        if (nextInput && typed.trim() === nextInput.value) nextInput.value = typed;
        if (nextInput && nextInput === doc.activeElement && typeof nextInput.setSelectionRange === 'function') {
          nextInput.setSelectionRange(selStart, selEnd);
        }
      }
      if (readiness !== 'loading' && readiness !== reported) {
        reported = readiness;
        ctx.ready(readiness);
      }
    }

    function paintDetailOnly() {
      if (ctx.disposed) return false;
      const importMap = buildImportMap(payload && payload.scopes && payload.scopes.imports);
      const inspectorSlot = root.querySelector('.items-inspector-slot');
      if (inspectorSlot) {
        inspectorSlot.textContent = '';
        if (selectedId) {
          const inspector = el(doc, 'article', 'items-inspector');
          renderReaderBody(doc, inspector, detail, {
            retryItem: opts.retryItem,
            onClose: () => opts.closeItem(),
            importMap,
          });
          inspectorSlot.appendChild(inspector);
        }
        root.querySelectorAll('.items-tile[data-item-id]').forEach((tile) => {
          tile.setAttribute('aria-selected', tile.getAttribute('data-item-id') === selectedId ? 'true' : 'false');
        });
        return true;
      }
      const reader = root.querySelector('.items-reader');
      if (reader) {
        const split = root.querySelector('.items-split');
        if (split) split.setAttribute('data-has-selection', selectedId ? 'true' : 'false');
        renderReaderBody(doc, reader, detail, {
          retryItem: opts.retryItem,
          closeClass: 'items-btn items-reader-close',
          onClose: () => opts.closeItem(),
          importMap,
        });
        root.querySelectorAll('.items-row[data-item-id]').forEach((row) => {
          row.setAttribute('aria-selected', row.getAttribute('data-item-id') === selectedId ? 'true' : 'false');
        });
        return true;
      }
      return false;
    }

    // What is said of a link that failed goes with the item it was pressed in.
    function forgetLink() {
      if (global.solMoves) global.solMoves.forgetFailed('item');
    }

    // After a back another journal may answer at this address by now, so the page
    // hears that it is still this one before the item is asked for.
    async function fetchDetail(id, { nameFirst = false } = {}) {
      if (detail.id !== id) forgetLink();
      if (!id) {
        itemSerial += 1;
        detail = { status: 'idle', id: null, data: null };
        if (!paintDetailOnly()) paint();
        return;
      }
      if (detail.status === 'ready' && detail.id === id && detail.data) {
        if (!paintDetailOnly()) paint();
        return;
      }
      itemSerial += 1;
      const ask = itemSerial;
      detail = { status: 'loading', id, data: null, nameFirst };
      if (!paintDetailOnly()) paint();
      try {
        if (nameFirst) {
          const same = await ctx.sameJournal();
          if (ctx.disposed || ask !== itemSerial) return;
          if (!same) throw new TypeError('the journal has not said its name');
          nameFirst = false;
        }
        const body = await ctx.read(itemApiUrl(id));
        if (ctx.disposed || ask !== itemSerial) return;
        detail = { status: 'ready', id, data: body };
      } catch (error) {
        if (ctx.disposed || ask !== itemSerial) return;
        detail = { status: 'error', id, data: null, nameFirst, gone: ['item_not_found', 'invalid_item'].includes(error?.reasonCode) };
      }
      if (!paintDetailOnly()) paint();
    }

    function setListStatus(next) {
      listStatus = next;
      slow = false;
      if (slowTimer) ctx.clearTimeout(slowTimer);
      slowTimer = 0;
      markStale();
    }

    // Dims the list while it still answers the words before these, and says it
    // is busy.
    function markStale() {
      const stale = Boolean(payload && (debounceTimer || listStatus === 'loading'));
      if (stale) root.setAttribute('data-stale', '');
      else root.removeAttribute('data-stale');
      const shown = ['.items-list-col', '.items-gallery', '.items-empty'].map((sel) => root.querySelector(sel)).find(Boolean);
      if (stale && shown) shown.setAttribute('aria-busy', 'true');
      else if (shown) shown.removeAttribute('aria-busy');
    }

    // Cuts off the list read that is out. The journal stops looking too.
    function cutListRead() {
      if (!listRead) return;
      listRead.abort();
      listRead = null;
    }

    function isGallery() {
      return Boolean(payload) && (payload.kind === 'photos' || payload.kind === 'screenshots');
    }

    // What shows beside the list while the owner has opened nothing.
    function unopened() {
      return !isGallery() && !isNarrowListViewport() && items.length > 0 ? items[0].id : null;
    }

    // Draws a first page of the list, and what it leaves selected.
    function takeList(body) {
      listSerial += 1;
      cutListRead();
      payload = body;
      listError = null;
      setListStatus('ready');
      loadMoreError = null;
      if (!state.kind && body.kind) {
        defaultKind = body.kind;
        state = Object.assign({}, state, { kind: body.kind });
      }
      items = (body.items || []).slice();
      start = Number(body.offset) || 0;
      place = null;
      // What the address names opens, in this list or not.
      if (state.item) selectedId = state.item;
      else if (!selectedId || !items.some((row) => row.id === selectedId)) selectedId = unopened();
      paint();
      drawnList = listNow();
      if (state.item) showRow(state.item);
      if (selectedId) fetchDetail(selectedId);
      else {
        itemSerial += 1;
        detail = { status: 'idle', id: null, data: null };
      }
    }

    // Brings a row into the list beside its reader. The page itself stays.
    function showRow(id) {
      const list = root.querySelector('.items-list-col');
      const row = list && rowOf(id);
      if (!row || typeof row.getBoundingClientRect !== 'function' || list.scrollHeight <= list.clientHeight) return;
      const box = list.getBoundingClientRect();
      const { top, bottom, height } = row.getBoundingClientRect();
      if (top < box.top || bottom > box.bottom) list.scrollTop += top - box.top - (box.height - height) / 2;
    }

    // Reads the list for the state as it is. What is drawn stays until the
    // answer is here, and stays under a note when none comes.
    async function readList() {
      listSerial += 1;
      const ask = listSerial;
      cutListRead();
      const reading = global.SolStore.createAbort();
      listRead = reading;
      loadMoreError = null;
      const noted = listStatus === 'error';
      setListStatus('loading');
      if (!payload || noted) paint();
      if (payload) {
        slowTimer = ctx.setTimeout(() => {
          slowTimer = 0;
          slow = true;
          paint();
        }, SLOW_MS);
      }
      try {
        // A read that was cut off can still be on its way out for these words,
        // so this one never shares another's answer.
        const body = await ctx.read(firstListUrl(state, place), { signal: reading.signal, fresh: true });
        if (ctx.disposed || ask !== listSerial) return;
        listRead = null;
        // The list no longer reaches as far as the owner had read.
        if (place && !body.items?.length && body.total_matching > 0) {
          place = null;
          return void readList();
        }
        takeList(body);
      } catch (error) {
        if (ctx.disposed || ask !== listSerial) return;
        listRead = null;
        listError = error;
        setListStatus('error');
        if (global.readOutcome(error) === 'denied') {
          payload = null;
          items = [];
          itemSerial += 1;
          detail = { status: 'idle', id: null, data: null };
        }
        paint();
      }
    }

    async function readMore() {
      if (listStatus !== 'ready') return;
      listSerial += 1;
      const ask = listSerial;
      loadMoreError = null;
      const size = pageLimit(state.kind);
      const last = items.length - 1;
      const anchor = items[last]?.id;
      const had = new Set(items.map((row) => row.id));
      const late = () => ctx.disposed || ask !== listSerial;
      try {
        // Goes on from the last row here, wherever the list has it by now. What has
        // arrived above it waits under "show newer".
        let from = Math.max(0, start + last);
        let body;
        let at;
        for (let tries = 0; ; tries += 1) {
          body = await ctx.read(listApiUrl(state, from, { limit: size + 1, holding: anchor }));
          if (late()) return;
          from = Number(body.offset ?? from);
          at = (body.items || []).findIndex((row) => row.id === anchor);
          // With that row at the end of the answer, what follows is in the next one.
          if (at < 0 || at < body.items.length - 1 || !body.has_more || tries) break;
          from += at;
        }
        const now = at < 0 ? -1 : from + at;
        let first = start;
        if (now > start + last) {
          // What has arrived is above the first row here, or between two of these.
          const top = await ctx.read(listApiUrl(state, start, { limit: 1, holding: items[0].id }), { fresh: true });
          if (late()) return;
          if (top.items?.[0]?.id === items[0].id) first = Number(top.offset ?? start);
        }
        if (now >= 0 && now === first + last) {
          start = first;
          items = items.concat(body.items.slice(at + 1).filter((row) => !had.has(row.id)));
        } else {
          // Rows have gone from here, or come in between. Reads what is loaded
          // again, and a page more.
          const end = Math.max(start + items.length, now + 1) + size;
          const limit = Math.min(MOST_ROWS, end - first);
          from = end - limit;
          body = await ctx.read(listApiUrl(state, from, { limit }), { fresh: true });
          if (late()) return;
          if (!body.items?.length) return void readList();
          start = Number(body.offset ?? from);
          items = body.items.slice();
        }
        payload = body;
      } catch (_) {
        if (ctx.disposed || ask !== listSerial) return;
        loadMoreError = 'more';
      }
      const pressed = doc.activeElement?.getAttribute?.('data-focus-key') === 'more';
      paint();
      if (pressed && !loadMoreError) goOnFrom(items[items.map((row) => had.has(row.id)).lastIndexOf(true) + 1]);
    }

    // The new rows start where the button was, and so does the focus. The button is
    // now past all of them.
    function goOnFrom(row) {
      const node = row && rowOf(row.id);
      if (!node) return;
      node.focus({ preventScroll: true });
      if (node.matches?.(':focus-visible')) node.scrollIntoView?.({ block: 'nearest' });
    }

    async function readNewer() {
      if (listStatus !== 'ready' || !start) return;
      listSerial += 1;
      const ask = listSerial;
      loadMoreError = null;
      const first = items[0]?.id;
      const place = (rows) => (rows || []).findIndex((row) => row.id === first);
      try {
        // Read down to the first row here, so what has arrived or gone since
        // leaves no gap between them.
        for (let at = start, tries = 0; ; tries += 1) {
          const from = Math.max(0, at - pageLimit(state.kind));
          let body = await ctx.read(listApiUrl(state, from, { limit: at - from + 1 }), { fresh: true });
          if (ctx.disposed || ask !== listSerial) return;
          let held = place(body.items);
          if (held > 0 || (held === 0 && !from) || tries) {
            if (held < 0) return void readList();
            items = body.items.slice(0, held).concat(items);
            start = from;
            payload = Object.assign({}, payload, { total_matching: body.total_matching });
            break;
          }
          body = await ctx.read(listApiUrl(state, 0, { holding: first }), { fresh: true });
          if (ctx.disposed || ask !== listSerial) return;
          held = place(body.items);
          if (held < 0) return void readList();
          at = (Number(body.offset) || 0) + held;
        }
      } catch (_) {
        if (ctx.disposed || ask !== listSerial) return;
        loadMoreError = 'newer';
      }
      paint({ above: true });
    }

    function stopTyping() {
      const typing = Boolean(debounceTimer);
      if (typing) ctx.clearTimeout(debounceTimer);
      debounceTimer = 0;
      markStale();
      return typing;
    }

    // Filtering as the owner types is a read of its own, not a move: it must
    // never put anything over the text being typed.
    function filterNow() {
      stopTyping();
      place = null;
      selectedId = null;
      opened = null;
      ctx.history.replace(urlFor(state));
      readList();
    }

    // Another tab, source or entry. The one shown stays until the next is read.
    async function go(next, mode) {
      const typing = stopTyping();
      const asked = state;
      let label = null;
      if (next.kind) label = next.sub === 'all' ? kindLabel(next.kind) : subLabel(next.kind, next.sub);
      const result = await ctx.move(urlFor(next), { mode, label }, async (move) => {
        const body = await move.read(firstListUrl(next, null));
        if (!move.commit()) return;
        stopTyping();
        // Words and days given while this waited are looked for in what it opens.
        const given = ['q', 'from', 'to'].filter((key) => state[key] !== asked[key])
          .map((key) => [key, state[key]]);
        state = given.length ? Object.assign({}, next, Object.fromEntries(given), { item: null }) : next;
        if (datesCross(state.from, state.to)) state = Object.assign({}, state, { to: '' });
        datesCrossed = false;
        selectedId = state.item;
        opened = null;
        takeList(body);
        if (given.length) filterNow();
      });
      if (typing && !debounceTimer && !ctx.disposed && (result === 'cancelled' || result === 'failed')) filterNow();
    }

    // Where the page starts to show, under a desktop app's window buttons.
    const topEdge = () => parseFloat(global.getComputedStyle?.(document.documentElement).scrollPaddingTop) || 0;

    // An opened photo is drawn above the grid, which can be far up the page.
    function showReader() {
      const target = root.querySelector('.items-inspector, .items-reader');
      if (!target || typeof target.scrollIntoView !== 'function' || typeof global.innerWidth !== 'number') return;
      if (global.innerWidth > 820) {
        if (!isGallery() || typeof target.getBoundingClientRect !== 'function') return;
        const { top } = target.getBoundingClientRect();
        if (top >= topEdge() && top < global.innerHeight / 2) return;
      }
      target.scrollIntoView({ behavior: 'smooth', block: 'start' });
    }

    // Puts the opened item away: the list as it was, where the owner was in it,
    // on the item they opened.
    function returnToList({ nameFirst = false } = {}) {
      const from = opened || { id: selectedId, y: null };
      opened = null;
      itemSerial += 1;
      forgetLink();
      detail = { status: 'idle', id: null, data: null };
      selectedId = unopened();
      if (!paintDetailOnly()) paint();
      if (selectedId) fetchDetail(selectedId, { nameFirst });
      if (from.y !== null && typeof global.scrollTo === 'function') global.scrollTo(0, from.y);
      const node = rowOf(from.id);
      if (!node) return;
      if (typeof node.getBoundingClientRect === 'function' && typeof node.scrollIntoView === 'function') {
        const { top, bottom } = node.getBoundingClientRect();
        if (top < topEdge() || bottom > global.innerHeight) node.scrollIntoView({ block: 'center' });
      }
      if (typeof node.focus === 'function') node.focus({ preventScroll: true });
    }

    // Back or forward between a list and an item opened from it reads no list:
    // the one on the page is still that list, with all the owner loaded of it.
    function onPop() {
      const next = stateFromSearch(global.location.search);
      const kind = next.kind || defaultKind;
      const sameList = Boolean(payload) && listStatus === 'ready' && kind === state.kind
        && next.sub === state.sub && next.scope === state.scope && next.q === state.q
        && next.from === state.from && next.to === state.to;
      if (!sameList || (next.item && !items.some((row) => row.id === next.item))) {
        go(next, 'pop');
        return;
      }
      if (next.item === state.item) return;
      state = Object.assign({}, state, { item: next.item });
      if (!next.item) {
        returnToList({ nameFirst: true });
        return;
      }
      opened = { id: next.item, y: global.scrollY || 0, step: true };
      selectedId = next.item;
      fetchDetail(next.item, { nameFirst: true });
      showReader();
    }

    const opts = {
      toggleFilters() {
        filtersOpen = !filtersOpen;
        root.querySelector('[data-focus-key="filters"]').setAttribute('aria-expanded', filtersOpen ? 'true' : 'false');
        root.querySelector('#items-controls').setAttribute('data-open', filtersOpen ? 'true' : 'false');
      },
      setScope(scope) {
        go(Object.assign({}, state, { scope, kind: null, sub: 'all', item: null }), 'push');
      },
      setKind(kind) {
        if (state.kind === kind && state.sub === 'all') return;
        go(Object.assign({}, state, { kind, sub: 'all', item: null }), 'push');
      },
      setSub(sub) {
        if (state.sub === sub) return;
        go(Object.assign({}, state, { kind: state.kind || (payload && payload.kind) || 'documents', sub, item: null }), 'push');
      },
      setQuery(raw) {
        const q = String(raw || '').trim();
        state = Object.assign({}, state, { q, item: null });
        stopTyping();
        debounceTimer = ctx.setTimeout(filterNow, 160);
        markStale();
      },
      setDates(from, to) {
        datesCrossed = datesCross(from, to);
        if (datesCrossed) {
          paint();
          return;
        }
        if (from === state.from && to === state.to) {
          paint();
          return;
        }
        state = Object.assign({}, state, { from, to, item: null });
        stopTyping();
        debounceTimer = ctx.setTimeout(filterNow, 160);
        markStale();
      },
      clearFilter({ dates = false } = {}) {
        state = Object.assign({}, state, { q: '', item: null }, dates ? { from: '', to: '' } : {});
        if (dates) datesCrossed = false;
        filterNow();
      },
      selectItem(id) {
        // The item a link was pressed in goes, and what the link was opening goes with it.
        if (global.solMoves) global.solMoves.giveUp('item');
        const { scrollY } = global;
        const swaps = Boolean(state.item && selectedId);
        if (swaps && opened) opened.id = id;
        else opened = { id, y: swaps ? null : scrollY || 0, step: !swaps };
        state = Object.assign({}, state, { item: id });
        if (swaps) ctx.history.replace(urlFor(state));
        // Where the reader takes the list's place, a phone's Back undoes it.
        else ctx.history.push(urlFor(state), { link: isNarrowListViewport() });
        selectedId = id;
        fetchDetail(id);
        showReader();
      },
      closeItem() {
        // Closing what a link was pressed in gives up what the link was opening. A back
        // the owner took goes on.
        if (global.solMoves) global.solMoves.giveUp();
        // Over a move that is still out, a step back would only give up the move.
        const moving = global.solMoves && global.solMoves.current();
        const step = Boolean(opened && opened.step) && !(moving && !moving.committed);
        state = Object.assign({}, state, { item: null });
        if (!step) ctx.history.replace(urlFor(state));
        // Still not known whose journal answers: the list's own item waits too.
        returnToList({ nameFirst: detail.nameFirst });
        if (step) global.history.back();
      },
      loadMore() {
        readMore();
      },
      loadNewer() {
        readNewer();
      },
      reload() {
        readList();
      },
      retryItem() {
        if (selectedId) {
          const { nameFirst } = detail;
          detail = { status: 'idle', id: null, data: null };
          fetchDetail(selectedId, { nameFirst });
        }
      },
    };

    ctx.on(global, 'popstate', onPop);

    // What brings this view back as it was left. The address has the rest.
    ctx.keep?.({
      save: () => {
        const open = state.item ? items.findIndex((item) => item.id === state.item) : -1;
        // While another list is on its way, these rows are of the one before. One that
        // was never drawn is left as it was found.
        const at = drawnList === listNow() ? { start, loaded: items.length, row: firstRowInView()?.getAttribute('data-item-id') || null } : place;
        const rows = at ? { start: at.start, loaded: at.loaded, row: at.row } : {};
        return {
          state: Object.assign({ filters: filtersOpen }, rows),
          position: open < 0 ? null : { at: start + open + 1, of: Number(payload?.total_matching) },
        };
      },
    });

    // What had no answer is asked again once the journal answers. An item that waits
    // for the journal's name may end in a question, so only a press asks for it again.
    ctx.onReturn(() => {
      if (payload && listStatus === 'error') readList();
      else if (selectedId && detail.status === 'error' && !detail.nameFirst) fetchDetail(selectedId);
    });

    readList();
  }

  const api = {
    KINDS,
    SUBS,
    stateFromSearch,
    urlFor,
    listApiUrl,
    itemApiUrl,
    render,
    needs,
    mount,
  };

  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  if (global.SolViews && typeof global.SolViews.register === 'function') {
    global.SolViews.register('items', { needs, mount });
  }
})(typeof window !== 'undefined' ? window : globalThis);
