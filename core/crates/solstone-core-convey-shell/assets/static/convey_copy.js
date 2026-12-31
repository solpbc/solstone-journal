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
    let message;
    try {
      message = bundle.render(selected, id, args, { useIsolating: selected !== sourceLocale });
    } catch (error) {
      if (bundle.add && /^(Unknown message|Unknown catalog|Message not found): /.test(error?.message)) {
        noteMissing(error, id);
      }
      throw error;
    }
    message = singleStop(selected === 'it' ? elideItalian(message) : message);
    return selected === 'ko' ? joinKorean(message) : message;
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

  // A short date or a time can end in a full stop of its own ("2 déc.",
  // "p.m."), and a sentence that ends on one would then show two. A translation
  // can't drop its stop, as the same slot can hold "today", so the message's is
  // dropped here. Only one right after a filled slot, which closes with an
  // isolation mark, so a value is never changed.
  // The server does the same (solstone-core-window-catalog).
  function singleStop(message) {
    return message.replace(/(\.\u2069+)\.(?![.\p{L}\p{N}])/gu, '$1');
  }

  // Korean joins its endings and units to the word before them ("5개월"), and
  // Chrome starts a new line at an isolation mark, which splits that word. So
  // Korean drops the marks, last, once the rules above have used them. Text with
  // right-to-left letters keeps them, to keep its order.
  // The server does the same (solstone-core-window-catalog).
  function joinKorean(message) {
    return /[\u0590-\u08ff\ufb1d-\ufdcf\ufdf0-\ufdff\ufe70-\ufefc]/.test(message) ? message : message.replace(/[\u2068\u2069]/g, '');
  }

  const portalEnglishNoticeId = 'journal.window.chrome.portal.english.notice';
  // Show the services-portal English notice only in non-English locales that
  // carry a translation for it (locales where every contract step in the
  // portal is translated omit this legal message and fall back to English).
  function portalEnglishNotice() {
    if (language === sourceLocale) return '';
    const text = render(portalEnglishNoticeId);
    return text === renderEnglish(portalEnglishNoticeId) ? '' : text;
  }

  function render(id, args) {
    return renderMessage(language, id, args);
  }

  function renderEnglish(id, args) {
    return renderMessage(sourceLocale, id, args);
  }

  // Enter and Escape that belong to an input method, as when typing Chinese,
  // accept or drop the word being typed. No field may save, submit or close on
  // them, so no page sees them. Safari ends the word before it sends the key,
  // so there only the key code still tells.
  globalThis.window?.addEventListener?.('keydown', event => {
    if ((event.key === 'Enter' || event.key === 'Escape') && (event.isComposing || event.keyCode === 229)) {
      event.stopImmediatePropagation();
    }
  }, true);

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
  // language but German and Indonesian, which write their names with a capital,
  // and Vietnamese, whose short Sunday is "CN".
  function dateInSentence(text, { sourceEnglish = false } = {}) {
    const keepsCapitals = ['de', 'id', 'vi'].includes(language) && !sourceEnglish;
    return keepsCapitals ? String(text) : String(text).toLowerCase();
  }

  // Text as a filter on the page compares it: without case, accents, curly
  // apostrophes or joined letters, so "jose" finds "José" and "coeur" finds
  // "cœur". Pass both sides through it, and never show what it returns.
  const plainLetters = { '‘': "'", '’': "'", 'œ': 'oe', 'æ': 'ae', 'ß': 'ss', 'ø': 'o', 'ł': 'l', 'đ': 'd', 'ð': 'd', 'þ': 'th', 'ı': 'i' };
  function filterText(value) {
    return String(value).toLowerCase().normalize('NFD').replace(/[\u0300-\u036f]/g, '').normalize('NFC')
      .replace(/[‘’œæßøłđðþı]/g, letter => plainLetters[letter]);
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

  // A figure to a fixed number of decimals, such as "3.4", with the reader's
  // own decimal mark. Only the mark differs from what `toFixed` writes.
  const decimalMark = hasLocalDates
    ? new Intl.NumberFormat(language).formatToParts(0.5).find(({ type }) => type === 'decimal').value : '.';
  function decimal(value, digits) {
    return value.toFixed(digits).replace('.', decimalMark);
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

  // The shell's and Today's messages come with the page, and every other
  // view's when it opens (see convey_message_parts.rs). A page that carries the
  // complete catalog, as setup does, has nothing to wait for.
  const parts = new Map();
  const reported = new Set();

  // The build puts every message a view names in its part, so this is a
  // mistake in the build or a fragment from a newer one. It is only told: the
  // caller fails as it would for any unknown message, and nothing is loaded
  // here. A mount that failed on one asks for every part when the owner tries
  // again.
  function noteMissing(error, id) {
    error.name = 'MissingMessageError';
    if (reported.has(id)) return;
    reported.add(id);
    window.logError?.(error, { context: 'message-missing' });
  }

  function partAddresses(view, all) {
    if (!bundle.add) return [];
    const table = window.__SOL_ENTRY_TABLE__ || {};
    const views = table.views || {};
    if (all) return Object.values(views).flatMap(row => row.messages || []).concat(table.restMessages || []);
    return Object.hasOwn(views, view) ? views[view].messages || [] : [];
  }

  function has(view) {
    return partAddresses(view).every(address => parts.get(address)?.loaded);
  }

  function partError(reason, address, { cause, status } = {}) {
    const error = new Error(`Messages ${reason}: ${address}`, { cause });
    error.name = 'MessagesError';
    error.reason = reason;
    error.status = status;
    return reason === 'unreachable' ? window.noteUnanswered(error) : error;
  }

  async function loadPart(address, signal) {
    let result;
    let text;
    try {
      result = await window.boundedRequest(address, { credentials: 'same-origin' }, { signals: [signal] });
      const { response } = result;
      if (response.ok) text = await result.readText();
    } catch (error) {
      throw partError('unreachable', address, { cause: error });
    }
    const { response } = result;
    if (!response.ok) {
      result.discard();
      const { status } = response;
      throw partError(status === 404 ? 'stale'
        : window.isGatewayFailure(response) ? 'unreachable'
          : window.isLoopbackRefusal(response) ? 'refused'
            : status === 401 || status === 403 ? 'denied' : 'failed', address, { status });
    }
    try {
      bundle.add(JSON.parse(text));
    } catch (error) {
      throw partError('failed', address, { cause: error });
    }
  }

  // One download per part, however many callers wait. It stops when the last
  // of them gives up, and a failed one is forgotten so the next call asks again.
  function waitForPart(address, signal) {
    let part = parts.get(address);
    if (part?.loaded) return Promise.resolve();
    if (!part) {
      const controller = new AbortController();
      part = { controller, waiting: 0, loaded: false };
      part.done = loadPart(address, controller.signal).then(
        () => { part.loaded = true; },
        (error) => {
          if (parts.get(address) === part) parts.delete(address);
          throw error;
        });
      part.done.catch(() => {});
      parts.set(address, part);
    }
    part.waiting += 1;
    return new Promise((resolve, reject) => {
      // An abort, an arrival or a failure, whichever is first, ends this wait.
      let waiting = true;
      const end = () => {
        if (!waiting) return false;
        waiting = false;
        part.waiting -= 1;
        signal?.removeEventListener('abort', stop);
        return true;
      };
      const stop = () => {
        if (!end()) return;
        if (part.waiting === 0 && !part.loaded) {
          if (parts.get(address) === part) parts.delete(address);
          part.controller.abort();
        }
        reject(aborted());
      };
      signal?.addEventListener('abort', stop, { once: true });
      part.done.then(() => { if (end()) resolve(); }, (error) => { if (end()) reject(error); });
    });
  }

  function aborted() {
    return new DOMException('The wait for messages was stopped', 'AbortError');
  }

  // Resolves once a view's messages are here, in English and in the page's own
  // language. With `all`, once every view's are. It never draws, navigates or
  // reloads. It rejects with an AbortError when `signal` ends the wait, or, as
  // soon as one part can't be had, with a `reason`: `stale` (the journal is
  // another build), `refused` (by a phone app's own proxy), `denied` (a 401 or
  // 403 from the journal), `unreachable`, or `failed`.
  async function ready(view, { signal, all = false } = {}) {
    if (signal?.aborted) throw aborted();
    await Promise.all(partAddresses(view, all).map(address => waitForPart(address, signal)));
  }

  // Validate both the active locale and English before publishing either
  // global, so a partially loaded split catalog never leaves JournalI18n
  // half-initialized or lets a non-English page boot without en-US fallback.
  const staticChromeIds = bundle.messageIds
    .filter(id => id.startsWith(prefix) && !dynamicMessages.has(id.slice(prefix.length)));
  if (bundle.add && staticChromeIds.length === 0) {
    throw new Error(`Unknown catalog: ${sourceLocale}`);
  }
  if (staticChromeIds.length > 0 && language !== sourceLocale) {
    renderEnglish(staticChromeIds[0]);
  }
  const conveyCopy = Object.freeze(Object.fromEntries(
    staticChromeIds.map(id => {
      const key = id.slice(prefix.length);
      return [key.replaceAll('.', '_').toUpperCase(), render(id)];
    }),
  ));

  // Browsers disagree about which digits Marathi and Burmese use, so those
  // languages name the 0-9 digits used in our messages.
  const formattedLanguage = language === 'mr' || language === 'my' ? `${language}-u-nu-latn` : language;

  window.JournalI18n = Object.freeze({
    render,
    renderEnglish,
    portalEnglishNotice,
    list,
    formatDate,
    formatDateRange,
    dateInSentence,
    filterText,
    formatClock,
    decimal,
    clock24,
    renderMarkup,
    renderEnglishMarkup: (id, args, bindings) => renderMarkup(id, args, bindings, sourceLocale),
    cardinalQuantity,
    renderHtml: (id, args) => escapeMarkup(render(id, args)),
    renderEnglishHtml: (id, args) => escapeMarkup(renderEnglish(id, args)),
    renderWorkspace,
    ready,
    has,
    locale: language,
    // What a view hands to the browser's own formatters. A language the browser
    // lacks falls back to a day-first date and a 24-hour clock, not to whatever
    // language the browser itself is in.
    formatLocale: language === sourceLocale ? undefined : !hasLocalDates ? [formattedLanguage, 'en-GB']
      : formattedLanguage,
  });
  window.CONVEY_COPY = conveyCopy;
})();
