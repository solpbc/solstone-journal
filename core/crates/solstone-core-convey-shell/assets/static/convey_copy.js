// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  const bundle = globalThis.SolstoneI18nBundles['journal-window'];
  const sourceLocale = 'en-US';
  const locale = globalThis.document?.documentElement?.lang;
  const language = locale && locale !== 'en' ? locale : sourceLocale;
  const prefix = 'journal.window.chrome.';
  const dynamicMessages = new Set(['view.document.title', 'view.status.document.title', 'zone.time', 'day.zones.part', 'day.zones.all']);

  function renderMessage(selected, id, args = []) {
    const message = bundle.render(selected, id, args, { useIsolating: selected !== sourceLocale });
    return selected === 'it' ? elideItalian(message) : message;
  }

  // Italian shortens an article before a number that starts with a vowel when
  // spoken: "dell'8 marzo", "dall'11", "all'80%". A translation can't know
  // which number fills a slot, so a message writes the whole article and it is
  // shortened here. Only right before a filled slot, which opens with an
  // isolation mark, so an owner's own words never change. The space between the
  // two can be a filled slot too.
  // The server does the same (solstone-core-window-catalog).
  function elideItalian(message) {
    return message.replace(/(^|[^\p{L}\p{N}])(il|del|dal|al|nel|sul)(?:[ \u00a0]|\u2068[ \u00a0]\u2069)(?=\u2068+(?:8|11(?!\p{N})))/giu,
      (_, before, article) => before + (article.toLowerCase() === 'il'
        ? `${article[0] === 'I' ? 'L' : 'l'}'` : `${article}l'`));
  }

  function render(id, args) {
    return renderMessage(language, id, args);
  }

  function renderEnglish(id, args) {
    return renderMessage(sourceLocale, id, args);
  }

  // One list for a sentence, such as "phone, laptop". The message owns the
  // comma and the space.
  function list(items) {
    return items.length < 2 ? items.join('') : items.map(String).reduce((joined, next) =>
      bundle.render(language, 'journal.window.shared.list.next',
        [['items', joined], ['next', next]], { useIsolating: false }));
  }

  // A date in the reader's own order and marks, or null when the view sets the
  // date out itself: in English, and in a language this browser has no dates
  // for (Chrome has none for Burmese, and would answer in its own language).
  // Years and digits match the ones in the messages.
  const hasLocalDates = language !== sourceLocale
    && Intl.DateTimeFormat.supportedLocalesOf(language).length > 0;
  function formatDate(date, options) {
    return hasLocalDates ? new Intl.DateTimeFormat(language,
      { calendar: 'gregory', numberingSystem: 'latn', ...options }).format(date) : null;
  }

  // Two dates as one range, such as "3.–8. Mai", or null where formatDate is.
  function formatDateRange(first, last, options) {
    if (!hasLocalDates) return null;
    // Some languages pad a range's days ("03–08 mag"), though not a single day.
    return new Intl.DateTimeFormat(language, { calendar: 'gregory', numberingSystem: 'latn', ...options })
      .formatRangeToParts(first, last)
      .map(({ type, value }) => type === 'day' && options.day === 'numeric' ? value.replace(/^0/, '') : value).join('');
  }

  // A date inside a sentence. Weekdays and months are lower case there in every
  // language but German, which writes nouns with a capital.
  function dateInSentence(text, { sourceEnglish = false } = {}) {
    return language === 'de' && !sourceEnglish ? String(text) : String(text).toLowerCase();
  }

  // A time of day on the reader's own clock, or null in English, where the
  // view sets the time out itself. Without the language's own dates it is on a
  // 24-hour clock, as Burmese is.
  function formatClock(hour, minute) {
    if (language === sourceLocale) return null;
    return formatDate(Date.UTC(2000, 0, 1, hour, minute),
      { hour: 'numeric', minute: '2-digit', timeZone: 'UTC' })
      ?? `${hour}:${String(minute).padStart(2, '0')}`;
  }

  // Whether the reader's clock runs to 24 hours, so no hour needs an AM or PM.
  const clock24 = language !== sourceLocale && (!hasLocalDates
    || /^h2/.test(new Intl.DateTimeFormat(language, { hour: 'numeric' }).resolvedOptions().hourCycle));

  function cardinalQuantity(value) {
    if (!Number.isInteger(value) || value < 0) return 0;
    // Preserve the plural family of large counts within the cardinal range.
    return value <= 2147483647 ? value : 1000000 + value % 1000000;
  }

  function escapeMarkup(value) {
    return value.replaceAll('&', '&amp;').replaceAll('<', '&lt;')
      .replaceAll('>', '&gt;').replaceAll('"', '&quot;').replaceAll("'", '&#39;');
  }

  // The message places named elements or wraps inline text with start/end
  // arguments. Catalog text and argument values stay text nodes.
  function renderMarkup(id, args, { elements = {}, fixed = {} }, selected = language) {
    const fence = '\uFDD0';
    const markers = /\uFDD0(?:\uFDD0|([+=-])(\d+)\uFDD1)/gu;
    const pairs = Object.entries(elements);
    const bindings = pairs.concat(Object.entries(fixed));
    const input = args.map(([name, value]) => [name,
      typeof value === 'string' ? value.replaceAll(fence, fence + fence) : value]);
    for (const [index, [name]] of bindings.entries()) {
      if (index < pairs.length) {
        input.push([`${name}_start`, `${fence}+${index}\uFDD1`],
          [`${name}_end`, `${fence}-${index}\uFDD1`]);
      } else {
        input.push([name, `${fence}=${index}\uFDD1`]);
      }
    }
    const message = renderMessage(selected, id, input);
    const parts = [];
    const open = [];
    const used = new Set();
    const invalid = () => new Error(`Invalid inline elements in ${id}`);
    const append = part => {
      const parent = open.at(-1)?.node;
      if (parent) parent.appendChild(typeof part === 'string' ? document.createTextNode(part) : part);
      else parts.push(part);
    };
    let position = 0;
    for (const match of message.matchAll(markers)) {
      const [marker, edge, index] = match;
      const end = match.index + marker.length;
      const isolated = edge && selected !== sourceLocale
        && message[match.index - 1] === '\u2068' && message[end] === '\u2069';
      append(message.slice(position, isolated ? match.index - 1 : match.index));
      position = isolated ? end + 1 : end;
      if (!edge) {
        append(fence);
      } else if (edge !== '-') {
        const node = bindings[Number(index)]?.[1];
        if (!node || used.has(index) || (edge === '+') !== (Number(index) < pairs.length)) throw invalid();
        used.add(index);
        if (isolated) append('\u2068');
        append(node);
        if (edge === '+') open.push({ index, node });
        else if (isolated) append('\u2069');
      } else {
        if (open.pop()?.index !== index) throw invalid();
        if (isolated) append('\u2069');
      }
    }
    if (open.length || used.size !== bindings.length) throw invalid();
    append(message.slice(position));
    return parts;
  }

  // Only shipped workspace templates contain message markers. Replace them
  // before inserting the workspace so the locale never changes asset bytes.
  function renderWorkspace(markup) {
    return markup.replace(/\{\{(!?)(journal\.window\.[a-z0-9.]+)\}\}/g, (_, restricted, id) =>
      escapeMarkup(restricted ? renderEnglish(id) : render(id)));
  }

  // Validate both the active locale and English before publishing either
  // global, so a partially loaded split catalog never leaves JournalI18n
  // half-initialized or lets a non-English page boot without en-US fallback.
  const staticChromeIds = bundle.messageIds
    .filter(id => id.startsWith(prefix) && !dynamicMessages.has(id.slice(prefix.length)));
  if (staticChromeIds.length > 0 && language !== sourceLocale) {
    renderEnglish(staticChromeIds[0]);
  }
  const conveyCopy = Object.freeze(Object.fromEntries(
    staticChromeIds.map(id => {
      const key = id.slice(prefix.length);
      return [key.replaceAll('.', '_').toUpperCase(), render(id)];
    }),
  ));

  window.JournalI18n = Object.freeze({
    render,
    renderEnglish,
    list,
    formatDate,
    formatDateRange,
    dateInSentence,
    formatClock,
    clock24,
    renderMarkup,
    renderEnglishMarkup: (id, args, bindings) => renderMarkup(id, args, bindings, sourceLocale),
    cardinalQuantity,
    renderHtml: (id, args) => escapeMarkup(render(id, args)),
    renderEnglishHtml: (id, args) => escapeMarkup(renderEnglish(id, args)),
    renderWorkspace,
    locale: language,
    // What a view hands to the browser's own formatters. A language the browser
    // lacks falls back to a day-first date and a 24-hour clock, not to whatever
    // language the browser itself is in.
    formatLocale: language === sourceLocale ? undefined : hasLocalDates ? language : [language, 'en-GB'],
  });
  window.CONVEY_COPY = conveyCopy;
})();
