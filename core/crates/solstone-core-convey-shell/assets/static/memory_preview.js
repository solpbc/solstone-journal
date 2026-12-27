// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A look at one entry in Memories, a recording, a page, a note or a message, from
// a view that names one: `SolMemoryPreview.open({ href, opener, signal })`.
//
// `href` is the link to that entry in Memories, and the way to all of it. The
// preview shows the lines around what the link names, a second
// (`#segment/tab/HHMMSS`) or a message (`?turn=&at=`), or else how the entry
// starts.
(function (global) {
  const words = (id, args) => global.JournalI18n.render(id, args);
  // Lines before and after the one that was named, and how many open an entry.
  const BEFORE = 2, AFTER = 3, OPENING = 6;
  // A note or a page can run on. What's left of it is behind the link.
  const TEXT_MAX = 1500;
  // How much of a long message comes before the passage a link names, in bytes.
  const LEAD = 300;

  function element(tag, className, text) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text) node.textContent = text;
    return node;
  }

  function targetOf(href) {
    const url = new URL(href, global.location.href);
    const day = /^\/app\/(?:memories|transcripts)\/(\d{8})\/?$/.exec(url.pathname)?.[1] || null;
    const [key, tab, clock] = url.hash.slice(1).split('/', 3).map(decodeURIComponent);
    const at = url.searchParams.get('at');
    return {
      day, key, tab,
      stream: url.searchParams.get('stream'),
      clock: /^\d{6}$/.test(clock || '') ? clock : null,
      turn: url.searchParams.get('turn'),
      at: /^\d+$/.test(at || '') ? Number(at) : null
    };
  }

  const digits = (time) => String(time || '').replace(/\..*$/, '').replace(/:/g, '');

  function clockText(time) {
    const clock = digits(time);
    return /^\d{6}$/.test(clock)
      ? global.JournalFormat.segmentTimeOfDay(clock, { omitMissing: true, seconds: true }) || ''
      : '';
  }

  // `093000_300`: when it starts, and how many seconds it runs.
  function whenOf({ day, key }, item) {
    const said = global.JournalFormat.day(day);
    const [, h, m, s, length] = /^(\d{2})(\d{2})(\d{2})_(\d+)/.exec(key) || [];
    if (h === undefined || global.JournalFormat.isDateOnlyImport(item)) return said;
    const at = (seconds) => {
      const whole = Math.min(seconds, 86399);
      return global.JournalFormat.segmentTimeOfDay([whole / 3600, (whole / 60) % 60, whole % 60]
        .map((part) => String(Math.floor(part)).padStart(2, '0')).join(''), { omitMissing: true }) || '';
    };
    const start = Number(h) * 3600 + Number(m) * 60 + Number(s);
    return `${said} · ${global.JournalFormat.clockSpan(at(start), at(start + Number(length)))}`;
  }

  // What it is, and whether that already says where it came from.
  function kindOf(data) {
    const conversation = global.JournalFormat.conversationItem((data.conversation_items || [])[0] || {});
    const item = conversation || (data.item ? global.JournalFormat.importItem(data.item) : '');
    if (item) return { kind: item, says: true };
    if (data.kind === 'glow') return { kind: words('journal.window.search.glow.label'), says: false };
    const has = new Set((data.chunks || []).map(({ type }) => type));
    if (data.audio_file) has.add('audio');
    const kind = has.has('audio') && has.has('screen') ? words('journal.window.transcripts.kind.audio.plus.screen')
      : has.has('audio') ? words('journal.window.transcripts.visible.text.audio')
        : has.has('screen') ? words('journal.window.transcripts.visible.text.screen')
          : has.has('browser') ? words('journal.window.transcripts.kind.pages')
            : words('journal.window.view.memories.label');
    return { kind, says: false };
  }

  const textOf = (chunk) => String(chunk.text || chunk.markdown || '');

  // The line the link names, or -1 when it names none that is still there.
  function named(chunks, { turn, clock }) {
    if (turn) return chunks.findIndex(({ message }) => message?.turn_id === turn);
    if (clock) return chunks.findLastIndex(({ time }) => /^\d{6}$/.test(digits(time)) && digits(time) <= clock);
    return -1;
  }

  // Who said it. A name the journal isn't sure of says so, as in Memories.
  function speakerOf({ message, owner_line_label: own, speaker_label: label, speaker_candidate: candidate }) {
    if (message) {
      if (message.is_owner === true) return words('journal.window.transcripts.message.you');
      if (message.role === 'assistant' && (!message.author || message.author === 'Assistant')) return words('journal.window.transcripts.message.assistant');
      return message.role === 'unknown' ? '' : message.author || '';
    }
    const who = label || candidate;
    if (own && !own.speaker) return '';
    if (!who) return '';
    if (who.confidence_state === 'unknown' && !own) return '';
    const name = who.is_owner ? words('journal.window.transcripts.message.you') : String(who.name || '');
    if (!name || own) return name;
    if ((candidate && !label) || who.owner_margin_declined || who.acoustic_margin_declined) {
      return who.is_owner ? words('journal.window.transcripts.speaker.chip.maybe.owner')
        : words('journal.window.transcripts.speaker.chip.maybe.name', [['speaker_name', name]]);
    }
    if (who.confidence_state === 'high') return name;
    return who.is_owner ? words('journal.window.transcripts.speaker.chip.probable.owner')
      : words('journal.window.transcripts.speaker.chip.probable.name', [['speaker_name', name]]);
  }

  // Cut where a paragraph ends, or a word, or anywhere in writing without spaces.
  function cut(text) {
    if (text.length <= TEXT_MAX) return text;
    const near = [text.lastIndexOf('\n\n', TEXT_MAX), text.lastIndexOf(' ', TEXT_MAX)].find((at) => at > TEXT_MAX / 3);
    return `${text.slice(0, near ?? TEXT_MAX).replace(/[\uD800-\uDBFF]$/, '').trimEnd()}…`;
  }

  // A message from its passage on: the block it is in, or a little before it when
  // that block is long. The journal counts in bytes, and this page in letters.
  function passageOf(chunk, at) {
    const text = textOf(chunk);
    const block = at === null ? null : (chunk.message?.blocks || []).find(({ start, end }) => at >= start && at < end);
    if (!block) return text;
    const bytes = new TextEncoder().encode(text);
    const inside = at - block.start > LEAD;
    let from = inside ? at - LEAD : block.start;
    if (!from) return text;
    while ((bytes[from] & 0xC0) === 0x80) from += 1;
    const rest = new TextDecoder().decode(bytes.subarray(from));
    return inside ? `… ${rest.replace(/^\S{0,40}\s+/, '')}` : `…\n\n${rest}`;
  }

  // The journal's own notes on a screen, a page or a file are markdown. The view
  // under this may not have what draws it, so its marks are taken off.
  function unmarked(markdown) {
    return markdown
      // The time a screen was seen, which the line above it already says.
      .replace(/^\s*#{1,6}\s+\d{1,2}:\d{2}(?::\d{2}(?:\.\d+)?)?\s*$/m, '')
      .replace(/^\s*(?:```|~~~).*$/gm, '')
      .replace(/^\s*\|?(?:\s*:?-{3,}:?\s*\|)+\s*:?-*:?\s*$/gm, '')
      .replace(/^\s{0,3}(?:#{1,6}|>)\s+/gm, '')
      .replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
      .replace(/(\*\*|__)(?=\S)(.+?)\1/g, '$2')
      .replace(/`([^`\n]+)`/g, '$1')
      .replace(/\n{3,}/g, '\n\n')
      .trim();
  }

  function line(chunk, target, here, images) {
    const row = element('li', 'sol-memory-line');
    if (here) row.setAttribute('aria-current', 'true');
    const time = clockText(chunk.time);
    const speaker = speakerOf(chunk);
    if (time || speaker) {
      const head = element('p', 'sol-memory-who');
      if (speaker) head.append(element('b', '', speaker));
      if (time) head.append(element('time', '', time));
      row.append(head);
    }
    const url = chunk.type === 'image' && images[chunk.source_ref?.raw];
    const caption = String(chunk.photo?.caption || chunk.photo?.description || '').trim();
    if (url) {
      const image = element('img', 'sol-memory-image');
      image.alt = caption || words('journal.window.shared.import.item.kind.photo');
      image.src = url;
      row.append(image);
    }
    const spoken = chunk.type === 'audio' || chunk.type === 'transcript';
    const text = cut(spoken ? here ? passageOf(chunk, target.at) : textOf(chunk) : unmarked(textOf(chunk)));
    if (text) row.append(element('div', 'sol-memory-text', text));
    return row;
  }

  // It waits at the second that was named. Only the owner starts it.
  function player(data, chunk) {
    const url = chunk?.audio_url || data.audio_file || (data.audio_speech?.sources || []).find((source) => source.audio_file)?.audio_file;
    if (!url) return null;
    const audio = element('audio', 'sol-memory-audio');
    audio.controls = true;
    audio.preload = 'metadata';
    audio.setAttribute('aria-label', words('journal.window.transcripts.media.audio.label'));
    const origin = chunk?.audio_url ? Number(chunk.audio_origin) : (data.chunks || [])[0]?.timestamp;
    const from = (Number(chunk?.timestamp) - Number(origin)) / 1000;
    if (from > 0) audio.addEventListener('loadedmetadata', () => { audio.currentTime = from; }, { once: true });
    audio.src = url;
    return audio;
  }

  // The link would lead nowhere, so its day takes its place.
  function gone(target) {
    const why = words('journal.window.transcripts.preview.unavailable');
    return {
      title: global.JournalFormat.day(target.day),
      node: element('p', '', why),
      said: why,
      full: { label: words('journal.window.search.link.day'), href: `/app/memories/${target.day}` }
    };
  }

  async function load(target, read) {
    let { stream } = target;
    try {
      // A link written before it had to say which device.
      if (!stream) {
        const day = await read(`/app/transcripts/api/day/${target.day}`);
        stream = (day.segments || []).find((segment) => segment.key === target.key)?.stream;
      }
      if (!stream) return gone(target);
      const data = await read(`/app/transcripts/api/segment/${target.day}/${encodeURIComponent(stream)}/${encodeURIComponent(target.key)}`);
      // Memories says until when, and can take it back out.
      if (data.trash) {
        return {
          title: whenOf(target),
          node: element('p', '', words('journal.window.transcripts.stretch.copy.heading.this.segment.is.in.the.trash'))
        };
      }
      // A glow or a purchase says what it holds in the lines the day's list shows.
      if (!(data.chunks || []).length) {
        const picks = encodeURIComponent(JSON.stringify([[stream, target.key]]));
        const listed = await read(`/app/transcripts/api/browser/window/${target.day}?mode=picks&picks=${picks}`);
        data.chunks = (listed.items?.[0]?.lines || []).map(({ text, clock, tab }) => ({ type: 'transcript', text, time: clock, tab }));
      }
      if (global.JournalFormat.needsStreamLabel(stream)) await global.JournalFormat.beginStreamLabels();
      return draw(data, target, stream);
    } catch (error) {
      if (error?.status !== 404) throw error;
      return gone(target);
    }
  }

  function draw(data, target, stream) {
    // One part of a recording runs beside another. The link's tab says which.
    const part = data.chunks.filter(({ type }) => type === target.tab);
    const chunks = part.length ? part : data.chunks;
    const at = named(chunks, target);
    const from = Math.max(0, at - BEFORE);
    // A message that is gone isn't answered with another one.
    const shown = at >= 0 ? chunks.slice(from, at + AFTER + 1) : target.turn ? [] : chunks.slice(0, OPENING);
    const heard = player(data, chunks[at]);
    const { kind, says } = kindOf(data);
    const head = {
      kind,
      title: whenOf(target, data.item),
      source: says ? '' : global.JournalFormat.stream(stream)
    };
    if (!shown.length && !heard) return Object.assign(head, { node: null });
    const node = element('div', 'sol-memory');
    if (heard) node.append(heard);
    if (shown.length) {
      const list = element('ul', 'sol-memory-lines');
      shown.forEach((chunk, i) => list.append(line(chunk, target, at >= 0 && from + i === at, data.image_files || {})));
      node.append(list);
    }
    return Object.assign(head, { node });
  }

  function open({ href, opener, signal, kind = words('journal.window.view.memories.label') }) {
    const target = targetOf(href);
    return global.SolGlance.open({
      signal,
      opener,
      kind,
      load: ({ read }) => load(target, read),
      empty: words('journal.window.shared.import.item.text.unavailable'),
      full: { label: words('journal.window.search.link.transcript'), href }
    });
  }

  // Links marked `data-look="moment"` open here.
  global.SolGlance.looks.moment = open;
  global.SolMemoryPreview = { open };
})(window);
