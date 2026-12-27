// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A look at one activity or one experience, from a view that names one:
// `SolActivityPreview.open({ href, opener, signal })`.
//
// `href` is the link to it in Activities or Experiences, and the way to all of
// it. It is read as the journal has it now, and nothing here can change it.
(function (global) {
  const words = (id, args) => global.JournalI18n.render(id, args);

  function element(tag, className, text) {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text) node.textContent = text;
    return node;
  }

  // `/app/activities/20260309?facet=work#work/standup`, and from an experience with the
  // stream it means: `#work/standup/desk`
  function targetOf(href) {
    const url = new URL(href, global.location.href);
    const [, view, day] = /^\/app\/(activities|experiences)\/(\d{8})\/?$/.exec(url.pathname) || [];
    const [facet, id, stream] = url.hash.slice(1).split('/', 3).map(decodeURIComponent);
    const asked = url.searchParams.get('facet');
    const of = facet || asked || '';
    // Its day, with the facet it is in when the link asks for one.
    const dayHref = `/app/${view}/${day}${asked ? `?facet=${encodeURIComponent(of)}` : ''}`;
    return { view, day, facet: of, id, stream, dayHref };
  }

  const clockText = (clock) => (/^\d{6}$/.test(clock || '')
    ? global.JournalFormat.segmentTimeOfDay(clock, { omitMissing: true }) || '' : '');
  // `2026-03-09T10:00:00`, as the journal wrote it down.
  const clockOf = (written) => clockText(/T(\d{2}):(\d{2})/.exec(written || '')?.slice(1).concat('00').join(''));
  const span = (from, to) => global.JournalFormat.clockSpan(from, to);

  // `093000_300`: when it starts, and how many seconds it runs.
  function spanOfParts(parts) {
    const at = (parts || []).map((part) => /^(\d{2})(\d{2})(\d{2})_(\d+)/.exec(part)).filter(Boolean)
      .map(([, h, m, s, length]) => {
        const start = Number(h) * 3600 + Number(m) * 60 + Number(s);
        return [start, Math.min(start + Number(length), 86399)];
      });
    if (!at.length) return '';
    const clock = (seconds) => clockText([seconds / 3600, (seconds / 60) % 60, seconds % 60]
      .map((part) => String(Math.floor(part)).padStart(2, '0')).join(''));
    return span(clock(Math.min(...at.map(([start]) => start))), clock(Math.max(...at.map(([, end]) => end))));
  }

  const source = (day, time) => [global.JournalFormat.day(day), time].filter(Boolean).join(' · ');

  function drawActivity({ day }, { record }) {
    const node = element('div', 'sol-memory');
    const description = String(record.description || '').trim();
    // What the journal wrote up often opens with the description, or is all there is.
    const story = String(record.story?.body || '').trim();
    if (description && description !== record.title && !story.includes(description)) node.append(element('p', 'sol-memory-text', description));
    if (story) node.append(element('p', 'sol-memory-text', story));
    const details = String(record.details || '').trim();
    if (details) node.append(element('p', 'sol-memory-text', details));
    return {
      title: record.title || description,
      source: source(day, spanOfParts(record.segments)),
      node: node.children.length ? node : null
    };
  }

  function drawExperience({ day }, { experience }) {
    const node = element('div', 'sol-memory');
    const summary = String(experience.summary || '').trim();
    if (summary) node.append(element('p', 'sol-memory-text', summary));
    const moments = (experience.moments || []).filter((moment) => String(moment.summary || '').trim());
    if (moments.length) {
      const list = element('ol', 'sol-memory-lines');
      moments.forEach((moment) => {
        const row = element('li', 'sol-memory-line');
        const time = span(clockOf(moment.started_at), clockOf(moment.ended_at));
        if (time) row.append(element('p', 'sol-memory-who', time));
        row.append(element('p', 'sol-memory-text', moment.summary));
        list.append(row);
      });
      node.append(list);
    }
    const story = experience.story_pending ? 'waiting' : 'none';
    return {
      title: experience.title,
      source: source(day, span(clockOf(experience.started_at), clockOf(experience.ended_at))),
      node: node.children.length ? node : element('p', '', words(`journal.window.facets.experiences.story.${story}`))
    };
  }

  const KINDS = {
    activities: {
      kind: 'journal.window.year.source.or.date.unit.label.activity',
      full: 'journal.window.facets.experiences.action.open.in.activities',
      missing: 'journal.window.facets.activities.linked.missing',
      read: ({ day, facet, id }) => `/app/activities/api/day/${day}/record/${encodeURIComponent(id)}?facet=${encodeURIComponent(facet)}`,
      // One with its id in another stream is another activity, and so is one the journal
      // can't tell the stream of.
      isIt: ({ stream }, answer) => !stream || answer.effective_stream === stream,
      draw: drawActivity
    },
    experiences: {
      kind: 'journal.window.year.source.or.date.unit.label.experience',
      full: 'journal.window.facets.activities.experiences.open',
      missing: 'journal.window.facets.experiences.error.find.experience',
      read: ({ day, facet, id }) => `/app/activities/api/day/${day}/experience/${encodeURIComponent(id)}?facet=${encodeURIComponent(facet)}`,
      draw: drawExperience
    }
  };

  async function load(target, read) {
    const { read: address, isIt = () => true, draw, missing } = KINDS[target.view];
    try {
      const answer = await read(address(target));
      if (isIt(target, answer)) return draw(target, answer);
    } catch (error) {
      if (error?.status !== 404) throw error;
    }
    // It can be gone, or written on a line that can't be read. The link would lead
    // nowhere, so its day takes its place.
    const why = words(missing);
    return {
      title: global.JournalFormat.day(target.day),
      source: '',
      node: element('p', '', why),
      said: why,
      full: { label: words('journal.window.search.link.day'), href: target.dayHref }
    };
  }

  function open({ href, opener, signal }) {
    const target = targetOf(href);
    const { kind, full } = KINDS[target.view];
    return global.SolGlance.open({
      signal,
      opener,
      kind: words(kind),
      load: ({ read }) => load(target, read),
      empty: words('journal.window.facets.activities.look.empty'),
      full: { label: words(full), href }
    });
  }

  // Links marked `data-look="activity"` or `data-look="experience"` open here.
  global.SolGlance.looks.activity = open;
  global.SolGlance.looks.experience = open;
  global.SolActivityPreview = { open };
})(window);
