// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  const WEEKDAYS_IDS = [
    'journal.window.date.weekdays.sunday',
    'journal.window.date.weekdays.monday',
    'journal.window.date.weekdays.tuesday',
    'journal.window.date.weekdays.wednesday',
    'journal.window.date.weekdays.thursday',
    'journal.window.date.weekdays.friday',
    'journal.window.date.weekdays.saturday'
  ];
  const WEEKDAYS = WEEKDAYS_IDS.map(id => window.JournalI18n.render(id));
  const WEEKDAYS_SHORT_IDS = [
    'journal.window.date.weekdays.short.sun',
    'journal.window.date.weekdays.short.mon',
    'journal.window.date.weekdays.short.tue',
    'journal.window.date.weekdays.short.wed',
    'journal.window.date.weekdays.short.thu',
    'journal.window.date.weekdays.short.fri',
    'journal.window.date.weekdays.short.sat'
  ];

  const WEEKDAYS_SHORT = WEEKDAYS_SHORT_IDS.map(id => window.JournalI18n.render(id));
  const MONTHS_SHORT_IDS = [
    'journal.window.date.months.short.jan',
    'journal.window.date.months.short.feb',
    'journal.window.date.months.short.mar',
    'journal.window.date.months.short.apr',
    'journal.window.date.months.short.may',
    'journal.window.date.months.short.jun',
    'journal.window.date.months.short.jul',
    'journal.window.date.months.short.aug',
    'journal.window.date.months.short.sep',
    'journal.window.date.months.short.oct',
    'journal.window.date.months.short.nov',
    'journal.window.date.months.short.dec'
  ];

  const MONTHS_SHORT = MONTHS_SHORT_IDS.map(id => window.JournalI18n.render(id));
  const MONTHS_IDS = [
    'journal.window.shared.date.nav.months.label.january',
    'journal.window.shared.date.nav.months.label.february',
    'journal.window.shared.date.nav.months.label.march',
    'journal.window.shared.date.nav.months.label.april',
    'journal.window.shared.date.nav.months.label.may',
    'journal.window.shared.date.nav.months.label.june',
    'journal.window.shared.date.nav.months.label.july',
    'journal.window.shared.date.nav.months.label.august',
    'journal.window.shared.date.nav.months.label.september',
    'journal.window.shared.date.nav.months.label.october',
    'journal.window.shared.date.nav.months.label.november',
    'journal.window.shared.date.nav.months.label.december'
  ];

  function parseDay(dateString) {
    dateString = String(dateString || '');
    if (!/^\d{8}$/.test(dateString)) return null;
    const year = Number(dateString.slice(0, 4));
    const month = Number(dateString.slice(4, 6)) - 1;
    const day = Number(dateString.slice(6, 8));
    const parsed = new Date(year, month, day);
    if (
      parsed.getFullYear() !== year ||
      parsed.getMonth() !== month ||
      parsed.getDate() !== day
    ) {
      return null;
    }
    parsed.setHours(0, 0, 0, 0);
    return parsed;
  }

  function normalizeToday(now) {
    const today = now instanceof Date ? new Date(now) : new Date();
    today.setHours(0, 0, 0, 0);
    return today;
  }

  function currentJournalYear() {
    if (window.JournalClock) {
      return window.JournalClock.parts(window.JournalClock.now()).year;
    }
    return new Date().getFullYear();
  }

  // Whole days from the journal's today to this one.
  function dayDelta(parsed, now) {
    let today;
    if (now) {
      today = normalizeToday(now);
    } else if (window.JournalClock) {
      const todayKey = window.JournalClock.today();
      today = parseDay(todayKey) || normalizeToday();
    } else {
      today = normalizeToday();
    }
    return Math.round((parsed.getTime() - today.getTime()) / 86400000);
  }

  // `weekday: false` leaves the weekday out of a dated day, for a narrow column.
  function formatDateShort(dateString, now, { sourceEnglish = false, weekday = true } = {}) {
    const parsed = parseDay(dateString);
    if (!parsed) return dateString;
    const deltaDays = dayDelta(parsed, now);

    const render = sourceEnglish ? window.JournalI18n.renderEnglish : window.JournalI18n.render;
    if (deltaDays === 0) return render('journal.window.date.today');
    if (deltaDays === -1) return render('journal.window.date.yesterday');
    if (deltaDays === 1) return render('journal.window.date.tomorrow');
    if (deltaDays >= -6 && deltaDays < 0) {
      const name = parsed.getDay();
      return sourceEnglish ? render(WEEKDAYS_IDS[name]) : WEEKDAYS[name];
    }
    return formatAnchoredDay(parsed, sourceEnglish, weekday);
  }

  // What an erase line needs to say when something erases. "today" and
  // "tomorrow" can't stand where a sentence expects a date, so each has its own
  // wording in the message, and the page can tell them apart in any language.
  function eraseArgs(dateString, now) {
    const parsed = parseDay(dateString);
    const deltaDays = parsed ? dayDelta(parsed, now) : null;
    return [
      ['when', deltaDays === 0 ? 'today' : deltaDays === 1 ? 'tomorrow' : 'date'],
      ['erase_day', window.JournalI18n.dateInSentence(formatDateFull(dateString ?? ''))],
    ];
  }

  // Always an anchored date. `formatDateShort` deliberately collapses the last
  // week to a bare weekday, which loses its anchor in a list that is not in
  // date order — and a bare "Tuesday" is not enough to decide a deletion on.
  function formatDateFull(dateString, { sourceEnglish = false } = {}) {
    const parsed = parseDay(dateString);
    return parsed ? formatAnchoredDay(parsed, sourceEnglish) : dateString;
  }

  // A calendar day in another language, with the year when it isn't this one.
  // Null when formatDate leaves it to the view.
  // The day goes in and out as UTC, so no zone moves it.
  function localCalendarDay(year, month, day, weekday) {
    return window.JournalI18n.formatDate(Date.UTC(year, month, day), {
      weekday, month: 'short', day: 'numeric', timeZone: 'UTC',
      year: year === currentJournalYear() ? undefined : 'numeric',
    });
  }

  // A journal month (`YYYYMM`) by its name, with the year when it isn't this one
  // or when `withYear` asks for it.
  function formatMonth(month, { withYear = false } = {}) {
    const parsed = parseDay(`${month}01`);
    if (!parsed) return String(month ?? '');
    const year = !withYear && parsed.getFullYear() === currentJournalYear() ? undefined : 'numeric';
    return window.JournalI18n.formatDate(parsed, { month: 'long', year })
      || window.JournalI18n.render(MONTHS_IDS[parsed.getMonth()]) + (year ? ` ${parsed.getFullYear()}` : '');
  }

  // A month the server names in English ("march 2011"), in the reader's
  // language and always with its year. Anything else is shown as it came.
  const ENGLISH_MONTHS = ['january', 'february', 'march', 'april', 'may', 'june', 'july',
    'august', 'september', 'october', 'november', 'december'];
  function formatNamedMonth(label) {
    const match = /^([a-z]+) (\d{4})$/.exec(String(label ?? ''));
    const month = match ? ENGLISH_MONTHS.indexOf(match[1]) : -1;
    if (month < 0 || window.JournalI18n.locale === 'en-US') return String(label ?? '');
    return window.JournalI18n.formatDate(Date.UTC(Number(match[2]), month, 1), { month: 'long', year: 'numeric', timeZone: 'UTC' })
      || `${window.JournalI18n.render(MONTHS_IDS[month])} ${match[2]}`;
  }

  function formatAnchoredDay(parsed, sourceEnglish, withWeekday = true) {
    const local = sourceEnglish ? null
      : localCalendarDay(parsed.getFullYear(), parsed.getMonth(), parsed.getDate(), withWeekday ? 'short' : undefined);
    if (local) return local;
    const weekday = sourceEnglish
      ? window.JournalI18n.renderEnglish(WEEKDAYS_SHORT_IDS[parsed.getDay()])
      : WEEKDAYS_SHORT[parsed.getDay()];
    const month = sourceEnglish
      ? window.JournalI18n.renderEnglish(MONTHS_SHORT_IDS[parsed.getMonth()])
      : MONTHS_SHORT[parsed.getMonth()];
    let label = `${withWeekday ? `${weekday} ` : ''}${month} ${parsed.getDate()}`;
    const thisYear = currentJournalYear();
    if (parsed.getFullYear() !== thisYear) {
      label += ` '${String(parsed.getFullYear()).slice(-2)}`;
    }
    return label;
  }

  // How an `import.<source>` stream reads, matching the journal's provenance
  // table (solstone-core-home/src/provenance.rs). The catalog sources use the
  // import catalog's own `display_name` (`SOURCES` in
  // solstone-core-import-web/src/imports.rs); the body sources come in through
  // `solstone-core body`; the rest name the kind of file imported. A source
  // with no entry here keeps the parsed lowercase form. S-8 / fresh-eyes 3 #7.
  const IMPORT_SOURCE_LABELS = {
    // body sources
    apple_health: 'Apple Health',
    oura: 'Oura',
    garmin: 'Garmin',
    strava: 'Strava',
    ics: 'journal.window.shared.date.format.import.ics',
    document: 'journal.window.shared.date.format.import.document',
    image: 'journal.window.shared.date.format.import.image',
    audio: 'journal.window.shared.date.format.import.audio',
    // import catalog
    chatgpt: 'ChatGPT',
    claude: 'Claude',
    gemini: 'Gemini',
    journal_archive: 'journal.window.shared.date.format.import.journal.archive',
    kindle: 'Kindle',
    obsidian: 'journal.window.shared.date.format.import.obsidian',
    evernote: 'Evernote',
    apple_notes: 'Apple Notes',
    old_blogs: 'journal.window.import.source.blog.name',
    facebook: 'Facebook',
    linkedin: 'LinkedIn',
    mem: 'Mem',
    facebook_messenger: 'Messenger',
    apple_journal: 'Apple Journal',
    day_one: 'Day One',
    google_keep: 'Google Keep',
    daylio: 'Daylio',
    bluesky: 'Bluesky',
    granola: 'Granola',
    email: 'Email',
  };

  // The journal's provenance table (`/api/streams/labels`). A name the table
  // holds reads its label; a name a loaded table lacks has no registry record
  // and reads unknown. Only while no table has loaded, or for a name whose own
  // re-read failed, does a name alone decide, and then only a dotted one.
  let streamLabelsTable = null;
  let inFlightLabelsFetch = null;
  const settledRereadStreams = new Set();
  const fallbackStreams = new Set();
  const loggedLabelProblems = new Set();

  // A table the journal could not read, or a read that errored, is a fault
  // and goes to the page's error log (with the original error, so a fetch
  // cancelled by navigation is recognised as one). A slow read and a partial
  // table are not faults: the page still names what it can, so they only warn.
  function logLabelProblem(kind, error) {
    if (loggedLabelProblems.has(kind)) return;
    loggedLabelProblems.add(kind);
    if (kind === 'failed' && typeof window !== 'undefined' && typeof window.logError === 'function') {
      window.logError(error || new Error('stream labels unavailable'), { context: 'stream-labels' });
    } else if (typeof console !== 'undefined' && typeof console.warn === 'function') {
      console.warn(`stream labels ${kind}`);
    }
  }

  // Each Bluesky record has a stream of its own, tens of thousands in a long
  // history. The journal leaves them out of its table (`page_names_it` in
  // provenance.rs), and the name alone says the source. So does the name they
  // share, which Memories groups them by and no stream has.
  function isBlueskyStream(raw) {
    return raw === 'import.bluesky'
      || (raw.startsWith('import.bluesky.') && raw.length > 'import.bluesky.'.length);
  }

  function dottedFallback(raw, render) {
    if (!raw || raw === '_default') return render('journal.window.shared.date.format.source.unknown');
    if (raw === 'photos') return render('journal.window.sources.source.or.date.unit.label.photos');
    // Three-part per-item source streams (`import.granola.<id>`) share one source
    // label in provenance.rs.
    if (raw.startsWith('import.granola.') && raw.length > 'import.granola.'.length) {
      return render('journal.window.shared.date.format.imported.source.label', [['source_name', IMPORT_SOURCE_LABELS.granola]]);
    }
    if (/^import\.facebook_messenger\.[0-9a-f]{12}$/.test(raw)) {
      return render('journal.window.shared.date.format.imported.source.label', [['source_name', IMPORT_SOURCE_LABELS.facebook_messenger]]);
    }
    if (/^import\.linkedin_messages\.[0-9a-f]{12}$/.test(raw)) {
      return render('journal.window.shared.date.format.imported.source.label', [['source_name', IMPORT_SOURCE_LABELS.linkedin]]);
    }
    // Exactly one dot with a name on each side, the shape the journal's own
    // table reads; anything else is unknown there too.
    const parts = raw.split('.');
    if (parts.length !== 2 || parts.some(part => part === '')) return render('journal.window.shared.date.format.source.unknown');
    if (parts[0] === 'import' && parts.length === 2) {
      const branded = Object.prototype.hasOwnProperty.call(IMPORT_SOURCE_LABELS, parts[1])
        ? IMPORT_SOURCE_LABELS[parts[1]]
        : parts[1].replace(/[_-]+/g, ' ').trim().toLowerCase();
      const label = branded.startsWith('journal.window.') && Object.hasOwn(IMPORT_SOURCE_LABELS, parts[1])
        ? render(branded)
        : branded;
      return render('journal.window.shared.date.format.imported.source.label', [['source_name', label]]);
    }
    if (parts.length === 2) {
      const qualifier = parts[1];
      if (qualifier === 'tmux') return render('journal.window.shared.date.format.source.terminal');
      if (qualifier === 'watch') return render('journal.window.shared.date.format.source.watch');
      if (qualifier === 'mobile' || qualifier === 'phone') return render('journal.window.shared.date.format.source.phone');
      if (qualifier === 'browser') return render('journal.window.shared.date.format.source.browser');
    }
    return render('journal.window.shared.date.format.source.unknown');
  }

  // A complete table replaces any table; a partial one replaces a partial
  // one. A partial read never changes a label a complete table already holds:
  // it only adds the names that table lacks. A failed or malformed body
  // installs nothing.
  function installStreamLabels(body) {
    if (!body || typeof body !== 'object' || !body.labels || typeof body.labels !== 'object') return;
    if (body.status !== 'complete' && body.status !== 'partial') return;
    const says = body.says && typeof body.says === 'object' ? body.says : {};
    if (body.status === 'partial' && streamLabelsTable && streamLabelsTable.status === 'complete') {
      for (const [name, label] of Object.entries(body.labels)) {
        if (!Object.prototype.hasOwnProperty.call(streamLabelsTable.labels, name)) {
          streamLabelsTable.labels[name] = label;
          if (says[name]) streamLabelsTable.says[name] = says[name];
        }
      }
    } else {
      streamLabelsTable = {
        status: body.status,
        labels: Object.assign({}, body.labels),
        says: Object.assign({}, says),
      };
    }
    // The registry was read whole: a name an earlier failed read left on the
    // fallback now reads what this table says of it.
    fallbackStreams.clear();
  }

  // What a stream's label says, as parts: its what word ("audio", "screen",
  // "camera", "location", "calendar") or null, and whether it names an
  // import. Pages use this to avoid printing a content type the label already
  // says.
  function streamLabelSays(stream) {
    const raw = String(stream || '').trim();
    const none = { what: null, imported: false };
    if (isBlueskyStream(raw)) return none;
    if (hasStreamLabel(raw)) {
      const says = streamLabelsTable.says[raw];
      return says ? { what: says.what || null, imported: Boolean(says.imported) } : none;
    }
    if (!streamLabelsTable || fallbackStreams.has(raw)) {
      if (raw === 'photos') {
        return { what: 'photos', imported: false };
      }
      if ((raw.startsWith('import.granola.') && raw.length > 'import.granola.'.length)
          || /^import\.(facebook_messenger|linkedin_messages)\.[0-9a-f]{12}$/.test(raw)) {
        return { what: null, imported: true };
      }
      const parts = raw.split('.');
      return { what: null, imported: parts.length === 2 && parts[0] === 'import' && parts[1] !== '' };
    }
    return none;
  }

  function hasStreamLabel(stream) {
    const raw = String(stream || '').trim();
    return isBlueskyStream(raw)
      || Boolean(streamLabelsTable && Object.prototype.hasOwnProperty.call(streamLabelsTable.labels, raw));
  }

  // Whether a live page should re-read the table for this name: it is not in
  // the table and has not had its one re-read yet.
  function needsStreamLabel(stream) {
    const raw = String(stream || '').trim();
    return Boolean(raw) && raw !== '_default' && !hasStreamLabel(raw) && !settledRereadStreams.has(raw);
  }

  function formatStreamLabel(stream, { sourceEnglish = false } = {}) {
    const render = sourceEnglish ? window.JournalI18n.renderEnglish : window.JournalI18n.render;
    const raw = String(stream || '').trim();
    if (!raw || raw === '_default') return render('journal.window.shared.date.format.source.unknown');
    if (isBlueskyStream(raw)) return IMPORT_SOURCE_LABELS.bluesky;
    if (hasStreamLabel(raw)) return streamLabelsTable.labels[raw];
    if (!streamLabelsTable || fallbackStreams.has(raw)) return dottedFallback(raw, render);
    return render('journal.window.shared.date.format.source.unknown');
  }

  // The same label, or nothing where it would say that the source is unknown.
  function formatKnownStreamLabel(stream) {
    const label = formatStreamLabel(stream);
    return label === window.JournalI18n.render('journal.window.shared.date.format.source.unknown') ? '' : label;
  }

  // Reads the table. Resolves true when the read answered (complete or
  // partial), false when it failed or took longer than LABELS_READ_LIMIT_MS;
  // never rejects. Concurrent callers share one read.
  const LABELS_READ_LIMIT_MS = 10000;
  function beginStreamLabels() {
    if (inFlightLabelsFetch) return inFlightLabelsFetch;
    const controller = typeof AbortController === 'function' ? new AbortController() : null;
    const limit = controller ? setTimeout(() => controller.abort(), LABELS_READ_LIMIT_MS) : null;
    inFlightLabelsFetch = fetch('/api/streams/labels', controller ? { signal: controller.signal } : undefined)
      .then((res) => {
        if (!res.ok) throw new Error(`stream labels unavailable: HTTP ${res.status}`);
        return res.json();
      })
      .then((body) => {
        if (body && (body.status === 'complete' || body.status === 'partial')) {
          installStreamLabels(body);
          if (body.status === 'partial') logLabelProblem('partial');
          return true;
        }
        logLabelProblem('failed', new Error('stream labels unavailable'));
        return false;
      })
      .catch((err) => {
        if (controller && controller.signal.aborted) logLabelProblem('slow');
        else logLabelProblem('failed', err);
        return false;
      })
      .finally(() => {
        if (limit !== null) clearTimeout(limit);
        inFlightLabelsFetch = null;
      });
    return inFlightLabelsFetch;
  }

  // A stream a live page first meets after load: re-read the table once for
  // it. A read already in flight may have been taken before the stream
  // existed, so a miss there is followed by one read of its own. If the
  // re-read fails, only the names waiting on it fall back; labels already
  // shown stay as they are.
  function noteLiveStream(name) {
    const raw = String(name || '').trim();
    if (!raw || raw === '_default') return Promise.resolve(window.JournalI18n.render('journal.window.shared.date.format.source.unknown'));
    if (hasStreamLabel(raw) || settledRereadStreams.has(raw)) {
      return Promise.resolve(formatStreamLabel(raw));
    }
    const joinedEarlierRead = Boolean(inFlightLabelsFetch);
    return beginStreamLabels()
      .then((answered) => (answered && joinedEarlierRead && !hasStreamLabel(raw) ? beginStreamLabels() : answered))
      .then((answered) => {
        settledRereadStreams.add(raw);
        if (!answered && !hasStreamLabel(raw)) fallbackStreams.add(raw);
        return formatStreamLabel(raw);
      });
  }

  function parseSegmentClock(segment) {
    const match = /^(\d{2})(\d{2})(\d{2})(?:_|$)/.exec(String(segment || ''));
    if (!match || Number(match[1]) > 23 || Number(match[2]) > 59 || Number(match[3]) > 59) return null;
    return match;
  }

  function formatSegmentTime(segment) {
    const clock = parseSegmentClock(segment);
    return clock ? `${clock[1]}:${clock[2]}:${clock[3]}` : window.JournalI18n.render('journal.window.shared.date.format.time.unavailable');
  }

  // The same segment prefix on the page's own clock. `formatSegmentTime` is
  // 24-hour and always carries seconds, which is right inside a disclosure and
  // wrong on a row that sits under a "10:55 PM". G1-202. `seconds` is for lines
  // that share a minute.
  function formatSegmentTimeOfDay(segment, { omitMissing = false, sourceEnglish = false, seconds = false } = {}) {
    const clock = parseSegmentClock(segment);
    if (!clock) return omitMissing ? null : window.JournalI18n.render('journal.window.shared.date.format.time.unavailable');
    const locale = sourceEnglish ? undefined : window.JournalI18n.formatLocale;
    return new Date(2000, 0, 1, Number(clock[1]), Number(clock[2]), Number(clock[3]))
      .toLocaleString(locale, { hour: 'numeric', minute: '2-digit', second: seconds ? '2-digit' : undefined });
  }

  // From one clock to another, written one way on every page: `7:06–7:11 AM`.
  // The first leaves out AM or PM when both share it. The clocks come already
  // written for the reader. One alone, or two the same, is that one time.
  function formatClockSpan(start, end) {
    const first = String(start ?? '');
    const last = String(end ?? '');
    if (!first || !last || first === last) return first || last;
    if (window.JournalI18n?.locale === 'ko') {
      // Some Intl versions use AM/PM even in the Korean prefix position.
      const korean = /^(오전|오후|AM|PM)(\s+\d{1,2}:\d{2}(?::\d{2})?)$/;
      const from = korean.exec(first);
      const to = korean.exec(last);
      if (from && to) {
        const marker = value => value === 'AM' ? '오전' : value === 'PM' ? '오후' : value;
        const left = marker(from[1]);
        const right = marker(to[1]);
        return left + from[2] + '~' + (left === right ? to[2].trimStart() : right + to[2]);
      }
    }
    const halfDay = /^(\d{1,2}:\d{2}(?::\d{2})?)\s([AP]M)$/i;
    const from = halfDay.exec(first);
    const to = halfDay.exec(last);
    return `${from && to && from[2] === to[2] ? from[1] : first}–${last}`;
  }

  function formatTimestamp(timestamp) {
    if (timestamp === null || timestamp === undefined || timestamp === '') return window.JournalI18n.render('journal.window.shared.date.format.time.unavailable');
    const thisYear = currentJournalYear();
    const d = timestamp instanceof Date ? timestamp : new Date(timestamp);
    if (Number.isNaN(d.getTime())) return window.JournalI18n.render('journal.window.shared.date.format.time.unavailable');
    const p = window.JournalClock ? window.JournalClock.parts(d) : null;
    const isThisYear = p ? p.year === thisYear : d.getFullYear() === thisYear;
    const options = {
      year: isThisYear ? undefined : 'numeric',
      month: 'short',
      day: 'numeric',
      hour: 'numeric',
      minute: '2-digit',
    };
    if (window.JournalClock) {
      return window.JournalClock.formatInstant(d, options);
    }
    return d.toLocaleString(globalThis.window?.JournalI18n?.formatLocale, options);
  }

  // The time half of the absolute ladder, for a list that already knows which
  // day it is showing. Same rendering as `formatTimestamp`, without the date.
  function formatTimeOfDay(timestamp) {
    if (timestamp === null || timestamp === undefined || timestamp === '') return window.JournalI18n.render('journal.window.shared.date.format.time.unavailable');
    const d = timestamp instanceof Date ? timestamp : new Date(timestamp);
    if (Number.isNaN(d.getTime())) return window.JournalI18n.render('journal.window.shared.date.format.time.unavailable');
    const options = { hour: 'numeric', minute: '2-digit' };
    if (window.JournalClock) {
      return window.JournalClock.formatInstant(d, options);
    }
    return d.toLocaleString(globalThis.window?.JournalI18n?.formatLocale, options);
  }

  // A moment: its day, as `dayText` says one, and then its time.
  function formatMoment(timestamp, dayText) {
    if (timestamp === null || timestamp === undefined || timestamp === '') return window.JournalI18n.render('journal.window.shared.date.format.time.unavailable');
    const d = timestamp instanceof Date ? timestamp : new Date(timestamp);
    if (Number.isNaN(d.getTime())) return window.JournalI18n.render('journal.window.shared.date.format.time.unavailable');
    const key = window.JournalClock
      ? window.JournalClock.dayKey(d)
      : `${d.getFullYear()}${String(d.getMonth() + 1).padStart(2, '0')}${String(d.getDate()).padStart(2, '0')}`;
    return window.JournalI18n.render('journal.window.shared.date.format.day.time', [
      ['day', dayText(key)],
      ['time', formatTimeOfDay(d)],
    ]);
  }

  // Its day said as every view says a day: today, yesterday, a weekday within
  // the week, then a date.
  function formatRelativeTimestamp(timestamp) {
    return formatMoment(timestamp, (key) => formatDateShort(key));
  }

  // Its day always a date, for a sentence that expects one: "on today,
  // 2:00 PM" doesn't read.
  function formatDatedTimestamp(timestamp) {
    return formatMoment(timestamp, (key) => formatDateFull(key));
  }

  function formatDuration(seconds) {
    if (seconds === null || seconds === undefined || !Number.isFinite(Number(seconds))) return window.JournalI18n.render('journal.window.shared.date.format.duration.unavailable');
    const value = Math.round(Math.max(0, Number(seconds)));
    if (value < 60) return window.JournalI18n.render('journal.window.shared.date.format.duration.second.count', [['quantity', window.JournalI18n.cardinalQuantity(value)], ['seconds', String(value)]]);
    // Stats' hour buckets reach thousands of minutes, so the ladder needs an
    // hours rung or 1,995 minutes reads "1995 min 0 sec". S-3 / G2-B14. A zero
    // remainder is dropped at every rung above seconds, so five minutes reads
    // "5 min" and an even hour reads "2 hr". S-8.
    if (value < 3600) {
      const remainderSeconds = value % 60;
      const minutes = Math.floor(value / 60);
      return remainderSeconds ? window.JournalI18n.render('journal.window.shared.date.format.duration.minute.and.second.count', [['quantity', window.JournalI18n.cardinalQuantity(minutes)], ['minutes', String(minutes)], ['seconds_quantity', window.JournalI18n.cardinalQuantity(remainderSeconds)], ['seconds', String(remainderSeconds)]]) : window.JournalI18n.render('journal.window.shared.date.format.duration.minute.count', [['quantity', window.JournalI18n.cardinalQuantity(minutes)], ['minutes', String(minutes)]]);
    }
    const remainderMinutes = Math.floor((value % 3600) / 60);
    const hours = Math.floor(value / 3600);
    return remainderMinutes ? window.JournalI18n.render('journal.window.shared.date.format.duration.hour.and.minute.count', [['quantity', window.JournalI18n.cardinalQuantity(hours)], ['hours', String(hours)], ['minutes_quantity', window.JournalI18n.cardinalQuantity(remainderMinutes)], ['minutes', String(remainderMinutes)]]) : window.JournalI18n.render('journal.window.shared.date.format.duration.hour.count', [['quantity', window.JournalI18n.cardinalQuantity(hours)], ['hours', String(hours)]]);
  }

  // A bare lookup on an object literal reaches Object.prototype, so a lane
  // named 'constructor' or 'toString' returned a function and the sentence
  // rendered it. Own keys only.
  //
  // This map is the sentence register: it is read before a reason or a
  // "last confirmed" age, so the local lane says 'local thinking' here, the
  // same noun as the status headline above it. The runs
  // and token tables name the same lane in a provider column, where the row's
  // other cells carry the sense and the bare 'local' is the value (X-05,
  // G2-43, S-5, and the matching notes in thinking.js and token-card.js).
  // 'confidential processing' is one phrase in both, so the column already
  // reads that way.
  const PROCESSING_LANES = {spp: window.JournalI18n.render('journal.window.shared.date.format.lane.spp'), local: window.JournalI18n.render('journal.window.shared.date.format.lane.local'),
    bundled: window.JournalI18n.render('journal.window.shared.date.format.lane.local'), 'byo-cloud': window.JournalI18n.render('journal.window.shared.date.format.lane.byo'), 'byo-endpoint': window.JournalI18n.render('journal.window.shared.date.format.lane.byo'),
    openai: 'OpenAI', anthropic: 'Anthropic', google: 'Google'};
  function processingLane(lane) {
    return Object.hasOwn(PROCESSING_LANES, lane) ? PROCESSING_LANES[lane] : window.JournalI18n.render('journal.window.shared.date.format.lane.default');
  }

  // A "since ..." sentence needs the day itself. formatDateShort answers
  // "which day is this" with Today and Yesterday, which read as nonsense after
  // "since" and stop being true while the sentence is still on screen. So this
  // one is absolute, lowercase, and carries the year only when it is not this
  // one (F-15). status_pane.js and health.js each held their own copy of it.
  const SINCE_MONTHS = [
    window.JournalI18n.render('journal.window.shared.date.format.months.since.jan'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.feb'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.mar'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.apr'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.may'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.jun'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.jul'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.aug'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.sep'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.oct'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.nov'),
    window.JournalI18n.render('journal.window.shared.date.format.months.since.dec'),
  ];
  function sinceDay(input) {
    if (input === null || input === undefined || input === '') return '';
    if (typeof input === 'string' && /^\d{8}$/.test(input)) {
      return sinceCalendarDay(Number(input.slice(0, 4)), Number(input.slice(4, 6)) - 1, Number(input.slice(6, 8)));
    }
    if (window.JournalClock) {
      const p = window.JournalClock.parts(input);
      if (p && p.year > 0) return sinceCalendarDay(p.year, Number(p.month) - 1, Number(p.day));
    }
    const value = new Date(input);
    if (Number.isNaN(value.getTime())) return '';
    return sinceCalendarDay(value.getFullYear(), value.getMonth(), value.getDate());
  }

  function sinceCalendarDay(year, month, day) {
    const local = localCalendarDay(year, month, day);
    if (local) return local;
    const label = SINCE_MONTHS[month] + ' ' + day;
    return year === currentJournalYear() ? label : label + " '" + String(year).slice(-2);
  }

  const IMPORT_ITEM_COPY = 'journal.window.shared.import.item.';
  const IMPORT_ITEM_KINDS = {
    notes: 'note',
    documents: 'document',
    transcripts: 'transcript',
    screen_text: 'screenshot',
    photos: 'photo',
    social: 'social',
  };
  const IMPORT_ITEM_SOURCES = {
    imported: 'imported',
    obsidian: 'obsidian',
    evernote: 'evernote',
    pdf: 'pdf',
    old_blogs: 'old.blogs',
    facebook: 'facebook',
    linkedin: 'linkedin',
    mem: 'mem',
    apple_notes: 'apple.notes',
    day_one: 'day.one',
    google_keep: 'google.keep',
    daylio: 'daylio',
    apple_journal: 'apple.journal',
  };

  function importItem(item) {
    if (!item || !Object.hasOwn(IMPORT_ITEM_KINDS, item.kind) || !Object.hasOwn(IMPORT_ITEM_SOURCES, item.source)) return '';
    const kind = window.JournalI18n.render(IMPORT_ITEM_COPY + 'kind.' + IMPORT_ITEM_KINDS[item.kind]);
    const source = window.JournalI18n.render(IMPORT_ITEM_COPY + 'source.' + IMPORT_ITEM_SOURCES[item.source]);
    return window.JournalI18n.render(IMPORT_ITEM_COPY + 'label', [['kind', kind], ['source', source]]);
  }

  // A saved conversation the journal resolved as written (messages), or
  // couldn't place (a conversation). Spoken transcripts keep importItem.
  const CONVERSATION_SOURCES = { ChatGPT: 'chatgpt', Claude: 'claude', Gemini: 'gemini', email: 'email', imported: 'imported' };

  function conversationKind(item) {
    if (!item) return null;
    if (item.conversation_state === 'unresolved') return 'conversation';
    if (item.content_kind === 'messages') return 'messages';
    if (item.content_kind === 'transcripts') return 'transcripts';
    return null;
  }

  function conversationItem(item) {
    const kind = conversationKind(item);
    if (kind !== 'messages' && kind !== 'conversation') return '';
    const source = CONVERSATION_SOURCES[item.source];
    if (!source) return '';
    const labelKind = kind === 'messages' && item.turn_count === 1 ? 'message' : kind;
    return window.JournalI18n.render(IMPORT_ITEM_COPY + 'label', [
      ['kind', window.JournalI18n.render(IMPORT_ITEM_COPY + 'kind.' + labelKind)],
      ['source', window.JournalI18n.render(IMPORT_ITEM_COPY + 'source.' + source)],
    ]);
  }

  // A company is any organized group, and shows as "organization". So does an
  // older entry stored as one.
  const ENTITY_TYPE_WORDS = {
    person: 'person',
    company: 'company',
    organization: 'company',
    project: 'project',
    tool: 'tool',
    place: 'place',
    other: 'other',
  };

  // What an entity is, in the reader's language. The stored type is an
  // English value; a type there is no word for shows as stored, in lowercase.
  function entityType(stored) {
    const kind = String(stored || '').trim().toLowerCase();
    return Object.hasOwn(ENTITY_TYPE_WORDS, kind)
      ? window.JournalI18n.render('journal.window.shared.entity.type.' + ENTITY_TYPE_WORDS[kind])
      : kind;
  }

  const isPlace = (entity) => String(entity?.type || '').trim().toLowerCase() === 'place';

  function isDateOnlyImport(item) {
    return item?.kind === 'notes' || item?.kind === 'documents';
  }

  let filedDayFormat;
  function filedDay(day) {
    const parts = /^(\d{4})(\d{2})(\d{2})$/.exec(day);
    if (!parts) return '';
    // A journal day is a civil date. UTC here avoids shifting it to the
    // browser's previous or next day when the owner travels.
    const [, year, month, date] = parts;
    const value = new Date(`${year}-${month}-${date}T00:00:00Z`);
    if (Number.isNaN(value.getTime())) return '';
    const locale = window.JournalI18n.formatLocale;
    filedDayFormat ??= new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeZone: 'UTC' });
    return window.JournalI18n.dateInSentence(filedDayFormat.format(value));
  }

  // Render each label in a bdi so dir=auto on the line sees the spoken
  // words first. Keep Latin text in one run for identical spacing.
  function speechParts(text, { source, excerpt = false, speaker = false } = {}) {
    const labels = [];
    if (/^[\p{Script=Latin}\p{Script=Common}\p{Script=Inherited}]*$/u.test(text)) return { labels, text };

    function take(label) {
      if (!label || !text.startsWith(label + ' ')) return;
      labels.push(label);
      text = text.slice(label.length + 1);
    }
    // Search can retain a fractional clock and emphasis within the labels.
    if (excerpt) {
      take(text.match(/^\[[^\]]*:[^\]]*:[^\]]*\]/)?.[0]);
      take(text.match(/^\([^()]+\)/)?.[0]);
    } else if (source) {
      take(`(${source})`);
    }
    // The reader strips explicit speakers. Computer audio can still have
    // the implicit label. Meeting imports prefix a name with "Granola: ".
    if (speaker) take(text.match(/^(?:(?:Granola|<strong>Granola<\/strong>): )?[^:]{1,100}:(?= )/)?.[0]);
    else take('Someone else:');
    return { labels, text };
  }

  window.JournalFormat = {
    speechParts,
    importItem,
    conversationItem,
    conversationKind,
    isDateOnlyImport,
    entityType,
    isPlace,
    filedDay,
    processingLane,
    sinceDay,
    compactTokens: value => value >= 999500 ? `${Math.round(value / 1000000)}M` : value >= 1000 ? `${Math.round(value / 1000)}K` : String(Math.round(value)),
    day: formatDateShort,
    dayFull: formatDateFull,
    month: formatMonth,
    namedMonth: formatNamedMonth,
    eraseArgs,
    stream: formatStreamLabel,
    knownStream: formatKnownStreamLabel,
    streamSays: streamLabelSays,
    installStreamLabels,
    beginStreamLabels,
    hasStreamLabel,
    needsStreamLabel,
    noteLiveStream,
    logStreamLabelProblem: logLabelProblem,
    segmentTime: formatSegmentTime,
    segmentTimeOfDay: formatSegmentTimeOfDay,
    clockSpan: formatClockSpan,
    timestamp: formatTimestamp,
    relativeTimestamp: formatRelativeTimestamp,
    datedTimestamp: formatDatedTimestamp,
    time: formatTimeOfDay,
    duration: formatDuration,
  };
  window.formatDateShort = formatDateShort;
})();
