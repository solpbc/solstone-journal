// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Corrections a connected agent suggested, in the suggestions page. Every
// part of a card comes from the journal except the agent's reason, which is
// shown as its own words under a line naming the agent. Nothing an agent
// suggests changes the journal until the owner accepts it here.
(() => {
const API = '/app/agents/api/suggestions';
const PAGE = 20;
const LIST_MAX = 100;
const PENDING_STATUS = 'pending';
const EARLIER_STATUS = 'accepted,dismissed,undone,stale';

// The one agent an address asks about, or '' for every agent.
const agentIn = (url) => new URL(url, window.location.href).searchParams.get('agent') || '';

function listUrl(status, limit, before, agent) {
  const params = new URLSearchParams({status, limit: String(limit)});
  if (before) params.set('before', before);
  if (agent) params.set('agent', agent);
  return `${API}?${params}`;
}

// The first lists an address asks for: what waits, and what was answered.
// With something typed on one of them, as many as there can be of both: new ones on
// top must not push it off the page, and one that is out of date is said to be.
window.agentSuggestionLists = (url, kept = null) => [[PENDING_STATUS, kept?.wanted || PAGE], [EARLIER_STATUS, PAGE]]
  .map(([status, limit]) => listUrl(status, kept?.typed.length ? LIST_MAX : Math.min(limit, LIST_MAX), null, agentIn(url)));

// One visit's own: `ctx` is the suggestions view's. `kept` is what `save()` gave
// the last time, when the owner is back at the view.
window.startAgentSuggestions = (ctx, kept) => {
  'use strict';

  const global = window;

  // --- owner-facing strings ---
  const S = {
    group: window.JournalI18n.render('journal.window.facets.curation.suggestions.group'),
    earlier: window.JournalI18n.render('journal.window.facets.curation.window.explanation.earlier.from.your.agents'),
    onlyFrom: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.filter.only.agent', [['agent_name', String(agent ?? '')]]),
    noneFrom: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.filter.empty.agent', [['agent_name', String(agent ?? '')]]),
    showAll: window.JournalI18n.render('journal.window.facets.curation.suggestions.show.all'),
    loadFailed: window.JournalI18n.render('journal.window.facets.curation.window.explanation.couldn.t.load.what.your.agents'),
    retry: window.JournalI18n.render('journal.window.facets.curation.suggestions.retry'),
    kind: {
      who_said_it: window.JournalI18n.render('journal.window.facets.curation.suggestions.kind.who.said.it'),
      what_happened: window.JournalI18n.render('journal.window.facets.curation.suggestions.kind.what.happened'),
      recording: window.JournalI18n.render('journal.window.facets.curation.window.explanation.this.was.a.recording.or.video'),
      name: window.JournalI18n.render('journal.window.facets.curation.suggestions.kind.name'),
      same_person: window.JournalI18n.render('journal.window.facets.curation.suggestions.kind.same.person')
    },
    now: window.JournalI18n.render('journal.window.facets.curation.suggestions.now'),
    nowPeople: window.JournalI18n.render('journal.window.facets.curation.suggestions.now.people'),
    personIn: facets => window.JournalI18n.render('journal.window.facets.curation.suggestions.person.facet.membership', [['facet_list', String(facets ?? '')]]),
    samePersonChange: window.JournalI18n.render('journal.window.facets.curation.window.explanation.merge.them.into.one.person'),
    keepName: window.JournalI18n.render('journal.window.facets.curation.suggestions.keep.name'),
    suggested: window.JournalI18n.render('journal.window.facets.curation.suggestions.suggested'),
    why: window.JournalI18n.render('journal.window.facets.curation.suggestions.why'),
    then: window.JournalI18n.render('journal.window.facets.curation.suggestions.then'),
    basis: {
      owner_said: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.basis.agent.owner.said', [['agent_name', String(agent ?? '')]]),
      my_own_work: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.basis.agent.my.own.work', [['agent_name', String(agent ?? '')]]),
      journal_shows: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.basis.agent.journal.shows', [['agent_name', String(agent ?? '')]]),
      outside_source: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.basis.agent.outside.source', [['agent_name', String(agent ?? '')]])
    },
    accountAsWritten: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.account.attributed.agent', [['agent_name', String(agent ?? '')]]),
    recordingChange: window.JournalI18n.render('journal.window.facets.curation.window.explanation.this.was.a.recording.or.video'),
    thenAccount: days => window.JournalI18n.render('journal.window.facets.curation.suggestions.then.account.days', [['affected_days', String(days ?? '')]]),
    thenRecording: window.JournalI18n.render('journal.window.facets.curation.window.explanation.your.journal.will.think.this.through'),
    thenRename: (from, to) => window.JournalI18n.render('journal.window.facets.curation.suggestions.then.retain.previous.name', [['former_name', String(from ?? '')], ['new_name', String(to ?? '')]]),
    thenAlsoKnownAs: to => window.JournalI18n.render('journal.window.facets.curation.suggestions.then.alias.name', [['new_name', String(to ?? '')]]),
    thenSamePerson: (kept, other) => window.JournalI18n.render('journal.window.facets.curation.suggestions.then.merge.people', [['kept_name', String(kept ?? '')], ['merged_name', String(other ?? '')]]),
    accept: window.JournalI18n.render('journal.window.facets.curation.suggestions.accept'),
    edit: window.JournalI18n.render('journal.window.facets.curation.suggestions.edit'),
    dismiss: window.JournalI18n.render('journal.window.facets.curation.suggestions.dismiss'),
    cancel: window.JournalI18n.render('journal.window.facets.curation.suggestions.cancel'),
    undo: window.JournalI18n.render('journal.window.facets.curation.suggestions.undo'),
    ok: window.JournalI18n.render('journal.window.facets.curation.suggestions.ok'),
    openActivity: window.JournalI18n.render('journal.window.facets.curation.suggestions.open.activity'),
    openLines: window.JournalI18n.render('journal.window.facets.curation.suggestions.open.lines'),
    about: name => window.JournalI18n.render('journal.window.facets.curation.look.person', [['person_name', String(name ?? '')]]),
    openNamed: name => window.JournalI18n.render('journal.window.facets.curation.suggestions.open.person.name', [['person_name', String(name ?? '')]]),
    editAccountLabel: window.JournalI18n.render('journal.window.facets.curation.window.explanation.your.account.of.it'),
    editAccountHint: window.JournalI18n.render('journal.window.facets.curation.window.explanation.what.you.accept.is.kept.as'),
    editNameLabel: window.JournalI18n.render('journal.window.facets.curation.suggestions.edit.name.label'),
    updating: window.JournalI18n.render('journal.window.facets.curation.suggestions.updating'),
    accepted: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.accepted.ask', [['agent_name', String(agent ?? '')]]),
    acceptedNotAsked: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.accepted.ask.unconfirmed', [['agent_name', String(agent ?? '')]]),
    acceptedPartial: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.accepted.partial', [['agent_name', String(agent ?? '')]]),
    acceptedRename: (agent, from, to) => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.accepted.rename', [['agent_name', String(agent ?? '')], ['former_name', String(from ?? '')], ['new_name', String(to ?? '')]]),
    acceptedAlsoKnownAs: (agent, from, to) => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.accepted.alias', [['agent_name', String(agent ?? '')], ['former_name', String(from ?? '')], ['new_name', String(to ?? '')]]),
    acceptedSamePerson: (agent, kept, other) => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.accepted.merged.people', [['agent_name', String(agent ?? '')], ['kept_name', String(kept ?? '')], ['merged_name', String(other ?? '')]]),
    undone: window.JournalI18n.render('journal.window.facets.curation.window.explanation.undone.your.journal.will.think.about'),
    acceptedPlain: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.accepted.simple', [['agent_name', String(agent ?? '')]]),
    undonePlain: window.JournalI18n.render('journal.window.facets.curation.suggestions.undone.plain'),
    earlierAgent: window.JournalI18n.render('journal.window.facets.curation.suggestions.earlier.agent'),
    undoneNotAsked: window.JournalI18n.render('journal.window.facets.curation.window.explanation.undone.but.your.journal.couldn.t'),
    undoneRename: (from, to) => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.undone.rename', [['former_name', String(from ?? '')], ['new_name', String(to ?? '')]]),
    undoneAlsoKnownAs: (from, to) => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.undone.alias', [['former_name', String(from ?? '')], ['new_name', String(to ?? '')]]),
    undoRefused: window.JournalI18n.render('journal.window.facets.curation.window.explanation.couldn.t.undo.that.because.you'),
    dismissed: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.receipt.dismissed.agent', [['agent_name', String(agent ?? '')]]),
    stale: agent => window.JournalI18n.render('journal.window.facets.curation.suggestions.stale.changed.after.agent', [['agent_name', String(agent ?? '')]]),
    staleChip: window.JournalI18n.render('journal.window.facets.curation.suggestions.stale.chip'),
    staleSamePerson: {
      journal_candidate: (first, second) => window.JournalI18n.render('journal.window.facets.curation.suggestions.stale.pair.journal.candidate', [['first_name', String(first ?? '')], ['second_name', String(second ?? '')]]),
      owner_answered: (first, second) => window.JournalI18n.render('journal.window.facets.curation.suggestions.stale.pair.owner.answered', [['first_name', String(first ?? '')], ['second_name', String(second ?? '')]]),
      journal_question: (first, second) => window.JournalI18n.render('journal.window.facets.curation.suggestions.stale.pair.journal.question', [['first_name', String(first ?? '')], ['second_name', String(second ?? '')]]),
      changed: (first, second, agent) => window.JournalI18n.render('journal.window.facets.curation.suggestions.stale.pair.changed.after.agent', [['first_name', String(first ?? '')], ['second_name', String(second ?? '')], ['agent_name', String(agent ?? '')]]),
      busy: () => window.JournalI18n.render('journal.window.facets.curation.window.explanation.this.can.t.be.accepted.right')
    },
    openDuplicates: window.JournalI18n.render('journal.window.facets.curation.suggestions.open.duplicates'),
    earlierInDuplicates: window.JournalI18n.render('journal.window.facets.curation.suggestions.earlier.in.duplicates'),
    earlierKeptSeparate: window.JournalI18n.render('journal.window.facets.curation.window.explanation.you.kept.them.separate'),
    earlierNotAccepted: window.JournalI18n.render('journal.window.facets.curation.suggestions.earlier.not.accepted'),
    acceptFailed: window.JournalI18n.render('journal.window.facets.curation.window.explanation.couldn.t.accept.that.so.nothing'),
    actionFailed: window.JournalI18n.render('journal.window.facets.curation.window.explanation.that.didn.t.go.through.try'),
    acceptUnconfirmed: window.JournalI18n.render('journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so.variant2'),
    actionUnconfirmed: window.JournalI18n.render('journal.window.facets.curation.window.explanation.your.journal.didn.t.answer.so'),
    showMore: window.JournalI18n.render('journal.window.facets.curation.suggestions.show.more'),
    earlierAccepted: window.JournalI18n.render('journal.window.facets.curation.suggestions.earlier.accepted'),
    earlierPartial: window.JournalI18n.render('journal.window.facets.curation.window.explanation.saved.for.some.activities'),
    earlierDismissed: window.JournalI18n.render('journal.window.facets.curation.suggestions.earlier.dismissed'),
    earlierUndone: window.JournalI18n.render('journal.window.facets.curation.window.explanation.you.accepted.it.then.undid.it'),
    earlierStale: window.JournalI18n.render('journal.window.facets.curation.suggestions.earlier.stale'),
    open: window.JournalI18n.render('journal.window.facets.curation.suggestions.open')
  };
  const SEP = ' · ';
  // --- end owner-facing strings ---

  const LOAD = {bounds: {firstByteMs: 60000, stallMs: 20000}, fresh: true};

  const escapeHtml = global.AppServices.escapeHtml;

  function suggestionCount(value) {
    return [['quantity', window.JournalI18n.cardinalQuantity(value)], ['count', String(value)]];
  }

  function inlineSuggestion(id, args, elements) {
    return window.JournalI18n.renderMarkup(id, args, elements)
      .map(part => typeof part === 'string' ? escapeHtml(part) : part.outerHTML).join('');
  }

  function keyOf(agent) {
    return String(agent?.source || '').slice(0, 4);
  }

  function agentName(agent) {
    return String(agent?.label || '').trim() || S.earlierAgent;
  }

  function agentHtml(agent) {
    const key = keyOf(agent);
    return `<span class="sg-agent">${escapeHtml(agentName(agent))}${key ? `<span class="sg-key">${escapeHtml(SEP + key)}</span>` : ''}</span>`;
  }

  function agentText(agent) {
    const key = keyOf(agent);
    return key ? `${agentName(agent)}${SEP}${key}` : agentName(agent);
  }

  function day(dayKey) {
    return global.JournalFormat?.day ? global.JournalFormat.day(String(dayKey)) : String(dayKey);
  }

  // Inside a sentence the relative days read in lowercase ("about yesterday");
  // weekday and month names keep their capitals.
  function dayInSentence(dayKey) {
    const name = day(dayKey);
    return /^(Today|Yesterday|Tomorrow)$/.test(name) ? name.toLowerCase() : name;
  }

  function dayList(days) {
    return namesList((Array.isArray(days) ? days : []).filter(Boolean).map(dayInSentence));
  }

  function clock(value) {
    const m = /^(\d{2}):(\d{2})/.exec(String(value || ''));
    return m ? global.JournalFormat.segmentTimeOfDay(`${m[1]}${m[2]}00`) : '';
  }

  function when(instant) {
    if (global.JournalFormat?.timestamp) {
      return global.JournalFormat.timestamp(instant);
    }
    return global.JournalClock?.formatInstant
      ? global.JournalClock.formatInstant(instant, { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' })
      : new Date(instant).toLocaleString(window.JournalI18n?.formatLocale);
  }

  function placeText(card) {
    const place = card.place || {};
    if (place.kind === 'entity') {
      return [place.name, global.JournalFormat.entityType(place.type)].filter(Boolean).join(SEP);
    }
    const span = global.JournalFormat.clockSpan(clock(place.start), clock(place.end));
    const when = [place.day ? day(place.day) : '', span].filter(Boolean).join(', ');
    return [place.title, when].filter(Boolean).join(SEP);
  }

  // --- the same person ---------------------------------------------------------
  // Both people come from the journal (`change_parts.people`, in the order the
  // agent named them); the agent supplies only which two, and why. The owner
  // picks which one the merged person stays, and the other name is kept as
  // another name for them. A merge has no undo, so none is offered.
  let facetTitles = {};
  const keepChoice = new Map(kept?.keep);

  function setFacetTitles(titles) {
    facetTitles = titles && typeof titles === 'object' ? titles : {};
  }

  function facetName(slug) {
    return Object.prototype.hasOwnProperty.call(facetTitles, slug) ? facetTitles[slug] : String(slug || '');
  }

  function namesList(names) {
    if (names.length <= 1) return names.join('');
    return window.JournalI18n.render('journal.window.facets.curation.list.items', [
      ['preceding_items', window.JournalI18n.list(names.slice(0, -1))], ['last_item', String(names.at(-1))],
    ]);
  }

  function people(card) {
    const list = Array.isArray(card?.change_parts?.people) ? card.change_parts.people : [];
    return list.filter((person) => person && person.id);
  }

  // While it waits: the owner's pick on this page, then the journal's default.
  // Once acted on, only what the journal recorded: an accepted card names the
  // person it merged into, whatever another tab had selected.
  function keptId(card) {
    const list = people(card);
    const chosen = card.status === 'pending' ? keepChoice.get(String(card.id)) : '';
    const ids = [chosen, card.value?.keep_id, card.change_parts?.keep_id];
    return ids.find((id) => id && list.some((person) => person.id === id)) || list[0]?.id || '';
  }

  function pairOf(card) {
    const id = keptId(card);
    const list = people(card);
    return {
      kept: list.find((person) => person.id === id) || {},
      other: list.find((person) => person.id !== id) || {}
    };
  }

  // What each person is attached to, as the journal counts it: the facets
  // they appear in and the notes held under them. Nothing reported, nothing said.
  function personMeta(person) {
    const attachments = Array.isArray(person.attachments) ? person.attachments : [];
    const slugs = attachments.length
      ? attachments.map((item) => item?.facet).filter(Boolean)
      : (Array.isArray(person.facets) ? person.facets : []);
    const facets = [...new Set(slugs)].map(facetName).filter(Boolean);
    const notes = attachments.reduce((sum, item) => sum + (Number(item?.notes) || 0), 0);
    const parts = [];
    if (facets.length) parts.push(S.personIn(namesList(facets)));
    if (notes) parts.push(window.JournalI18n.render('journal.window.facets.curation.suggestions.person.notes.count', suggestionCount(notes)));
    const voiceSamples = Number(person.voice_samples) || 0;
    if (voiceSamples) parts.push(window.JournalI18n.render('journal.window.facets.curation.suggestions.person.voice.samples.count', suggestionCount(voiceSamples)));
    return parts.join(SEP);
  }

  function peopleHtml(card) {
    return `<ul class="sg-people">${people(card).map((person) => {
      const meta = personMeta(person);
      return `<li><strong>${escapeHtml(person.name || '')}</strong>${meta ? `<span class="sg-person-meta">${escapeHtml(meta)}</span>` : ''}</li>`;
    }).join('')}</ul>`;
  }

  function keepRow(card) {
    const list = people(card);
    if (list.length < 2) return '';
    const id = `sg-keep-${String(card.id).replace(/[^A-Za-z0-9_-]/g, '')}`;
    const kept = keptId(card);
    const options = list.map((person) => `<label class="sg-keep-option"><input type="radio" name="${id}" value="${escapeHtml(person.id)}" data-agent-keep${person.id === kept ? ' checked' : ''}><span>${escapeHtml(person.name || '')}</span></label>`).join('');
    return `<dt id="${id}">${escapeHtml(S.keepName)}</dt><dd><div class="sg-keep" role="radiogroup" aria-labelledby="${id}">${options}</div></dd>`;
  }

  function nowHtml(card) {
    const lines = Array.isArray(card.now_lines) ? card.now_lines : [];
    if (card.kind === 'who_said_it' && lines.length) {
      return `<ul class="sg-lines">${lines.map((line) => `<li><time>${escapeHtml(clock(line.time))}</time><span class="who">${escapeHtml(line.speaker || '')}</span><span class="said">${escapeHtml(line.text || '')}</span></li>`).join('')}</ul>`;
    }
    return escapeHtml(card.now || '');
  }

  // A recording's current state is a flag, not words: on a waiting card it is
  // always off, which the place line and the suggestion already say. When it is
  // on (the owner marked it first), the journal's words for that are shown.
  function nowRow(card) {
    if (card.kind === 'same_person') {
      return people(card).length ? `<dt>${escapeHtml(S.nowPeople)}</dt><dd>${peopleHtml(card)}</dd>` : '';
    }
    if (card.kind === 'recording') {
      const on = /^(on|true|yes)$/i.test(String(card.now || '').trim());
      return on ? `<dt>${escapeHtml(S.now)}</dt><dd>${escapeHtml(S.recordingChange)}</dd>` : '';
    }
    return `<dt>${escapeHtml(S.now)}</dt><dd>${nowHtml(card)}</dd>`;
  }

  function changeHtml(card) {
    const parts = card.change_parts || {};
    if (card.kind === 'same_person') return escapeHtml(S.samePersonChange);
    if (card.kind === 'who_said_it') {
      const args = suggestionCount(Number(parts.line_count) || 0);
      const speaker = document.createElement('strong');
      if (parts.speaker?.kind === 'owner') {
        return inlineSuggestion('journal.window.facets.curation.suggestions.lines.assigned.owner', args, { elements: { speaker } });
      }
      if (parts.speaker?.kind === 'someone_else') {
        return inlineSuggestion('journal.window.facets.curation.suggestions.lines.assigned.unknown', args, { elements: { speaker } });
      }
      speaker.textContent = String(parts.speaker?.label || '');
      return inlineSuggestion('journal.window.facets.curation.suggestions.lines.assigned.named', args, { fixed: { speaker } });
    }
    if (card.kind === 'what_happened') {
      return `<span class="sg-whoby">${escapeHtml(S.accountAsWritten(agentName(card.agent)))}</span><span class="sg-account">${escapeHtml(parts.text || '')}</span>`;
    }
    if (card.kind === 'name') {
      const id = parts.mode === 'also_known_as' ? 'journal.window.facets.curation.suggestions.name.alias'
        : 'journal.window.facets.curation.suggestions.name.change';
      const name = document.createElement('strong');
      name.textContent = String(parts.to || '');
      return inlineSuggestion(id, [['former_name', String(parts.from || '')]], { fixed: { new_name: name } });
    }
    return escapeHtml(S.recordingChange);
  }

  // Only what the journal reported it will do; a kind with nothing reported
  // gets no line rather than a guess.
  function thenText(card) {
    const parts = card.change_parts || {};
    if (card.kind === 'same_person') {
      const {kept, other} = pairOf(card);
      return kept.name && other.name ? S.thenSamePerson(kept.name, other.name) : '';
    }
    if (card.kind === 'name') {
      return parts.mode === 'also_known_as' ? S.thenAlsoKnownAs(parts.to || '') : S.thenRename(parts.from || '', parts.to || '');
    }
    const impact = card.impact || {};
    const activities = Array.isArray(impact.activities) ? impact.activities : [];
    const days = dayList(impact.days);
    if (!activities.length || !days) return '';
    if (card.kind === 'recording') return S.thenRecording;
    if (card.kind === 'what_happened') return S.thenAccount(days);
    return window.JournalI18n.render('journal.window.facets.curation.suggestions.then.activities.days', [
      ...suggestionCount(activities.length), ['affected_days', days],
    ]);
  }

  function openLabel(card) {
    if (card.kind === 'same_person') return S.openNamed(pairOf(card).kept.name || '');
    if (card.kind === 'name') return S.openNamed(card.place?.name || card.change_parts?.from || '');
    if (card.kind === 'who_said_it') return S.openLines;
    return S.openActivity;
  }

  // Where a card's link goes, and what a plain press on it looks at. The
  // journal's own link finds an activity's page, on a page load.
  function openTo(card) {
    const {entity_id: entity, day, stream, segment} = card.target || {};
    const {id, name} = card.kind === 'same_person' ? pairOf(card).kept : {id: card.kind === 'name' ? entity : '', name: card.place?.name || card.change_parts?.from};
    if (id) return {url: `/app/entities/#${encodeURIComponent(id)}`, look: name ? 'person' : '', id, name};
    if (card.kind === 'who_said_it' && day && segment) {
      return {url: `/app/memories/${encodeURIComponent(day)}${stream ? `?stream=${encodeURIComponent(stream)}` : ''}#${encodeURIComponent(segment)}`, look: 'moment'};
    }
    return {url: card.open_url || ''};
  }
  const openUrl = (card) => openTo(card).url;

  function openHtml(card) {
    const {url, look, name} = openTo(card);
    if (!url) return '';
    const looks = look ? ` data-look="${look}" aria-haspopup="dialog"${look === 'person' ? ` data-look-name="${escapeHtml(name)}"` : ''}` : '';
    return `<a class="sg-open" data-place-part="open"${looks} href="${escapeHtml(url)}">${escapeHtml(look === 'person' ? S.about(name) : openLabel(card))}</a>`;
  }

  function headHtml(card, extra = '') {
    return `<p class="sg-head">${agentHtml(card.agent)}<span class="sg-when">${escapeHtml(when(card.created_at))}</span></p>
      <p class="sg-kind">${escapeHtml(S.kind[card.kind] || '')}${extra}</p>
      ${placeText(card) ? `<p class="sg-place">${escapeHtml(placeText(card))}</p>` : ''}`;
  }

  const placeOf = (id) => `agent ${id}`;

  function attrs(card) {
    return `data-agent-suggestion data-suggestion-id="${escapeHtml(card.id)}" data-kind="${escapeHtml(card.kind)}"`;
  }

  // One in the list itself, which is what the owner's place is found by.
  const rowAttrs = (card) => `${attrs(card)} data-place="${escapeHtml(placeOf(card.id))}" data-agent="${escapeHtml(card.agent?.source || '')}"`;

  function pendingCardHtml(card) {
    const then = thenText(card);
    const basis = S.basis[card.basis];
    return `<article class="sg-card" ${rowAttrs(card)}>
      ${headHtml(card)}
      <dl class="sg-grid">
        ${nowRow(card)}
        <dt>${escapeHtml(S.suggested)}</dt><dd class="sg-change">${changeHtml(card)}</dd>
        ${card.kind === 'same_person' ? keepRow(card) : ''}
        ${card.reason ? `<dt>${escapeHtml(S.why)}</dt><dd>${basis ? `<span class="sg-whoby">${escapeHtml(basis(agentName(card.agent)))}</span>` : ''}<p class="sg-quote">"${escapeHtml(card.reason)}"</p></dd>` : ''}
        ${then ? `<dt>${escapeHtml(S.then)}</dt><dd class="sg-then">${escapeHtml(then)}</dd>` : ''}
      </dl>
      <div class="curation-actions">
        <button class="curation-button curation-button-primary" type="button" data-action="agent-accept">${escapeHtml(card.kind === 'same_person' && pairOf(card).kept.name ? window.JournalI18n.render('journal.window.facets.curation.suggestions.same.person.merge.action', [['kept_name', String(pairOf(card).kept.name)]]) : S.accept)}</button>
        ${card.editable && card.kind !== 'same_person' ? `<button class="curation-button" type="button" data-action="agent-edit">${escapeHtml(S.edit)}</button>` : ''}
        <button class="curation-button" type="button" data-action="agent-dismiss">${escapeHtml(S.dismiss)}</button>
        ${openHtml(card)}
      </div>
      <p class="curation-item-error" role="alert" hidden></p>
    </article>`;
  }

  // A same-person card that can't be accepted says where the pair is answered
  // instead; its people are as they were when the agent suggested it, so they
  // are not shown as how things stand now.
  const DUPLICATES_URL = '/app/entities/?folder=duplicates';

  function staleSamePersonHtml(card) {
    const names = people(card).map((person) => person.name || '');
    const reason = S.staleSamePerson[card.stale_reason] ? card.stale_reason : 'changed';
    const open = reason === 'journal_candidate'
      ? `<a class="sg-open" href="${escapeHtml(DUPLICATES_URL)}">${escapeHtml(S.openDuplicates)}</a>`
      : openHtml(card);
    const chip = reason === 'changed' ? `<span class="sg-chip">${escapeHtml(S.staleChip)}</span>` : '';
    return `<article class="sg-card sg-stale" ${rowAttrs(card)} data-phase="stale">
      ${headHtml(card, chip)}
      <p class="sg-stale-lead">${escapeHtml(S.staleSamePerson[reason](names[0] || '', names[1] || '', agentName(card.agent)))}</p>
      <div class="curation-actions">
        <button class="curation-button" type="button" data-action="agent-stale-ok">${escapeHtml(S.ok)}</button>
        ${open}
      </div>
    </article>`;
  }

  function staleCardHtml(card) {
    if (card.kind === 'same_person') return staleSamePersonHtml(card);
    return `<article class="sg-card sg-stale" ${rowAttrs(card)} data-phase="stale">
      ${headHtml(card, `<span class="sg-chip">${escapeHtml(S.staleChip)}</span>`)}
      <p class="sg-stale-lead">${escapeHtml(S.stale(agentName(card.agent)))}</p>
      ${nowRow(card) ? `<dl class="sg-grid">${nowRow(card)}</dl>` : ''}
      <div class="curation-actions">
        <button class="curation-button" type="button" data-action="agent-stale-ok">${escapeHtml(S.ok)}</button>
        ${openHtml(card)}
      </div>
    </article>`;
  }

  function editHtml(card) {
    const parts = card.change_parts || {};
    const id = `sg-edit-${String(card.id).replace(/[^A-Za-z0-9_-]/g, '')}`;
    const field = card.kind === 'name'
      ? `<label for="${id}">${escapeHtml(S.editNameLabel)}</label><input id="${id}" data-agent-edit-value data-place-part="edit" value="${escapeHtml(parts.to || '')}" maxlength="200">`
      : `<label for="${id}">${escapeHtml(S.editAccountLabel)}</label><textarea id="${id}" data-agent-edit-value data-place-part="edit" maxlength="600">${escapeHtml(parts.text || '')}</textarea><p class="sg-hint">${escapeHtml(S.editAccountHint)}</p>`;
    return `<article class="sg-card sg-edit" ${rowAttrs(card)}>
      ${headHtml(card)}
      <form data-agent-edit-form>
        ${field}
        <div class="curation-actions">
          <button class="curation-button curation-button-primary" type="submit">${escapeHtml(S.accept)}</button>
          <button class="curation-button" type="button" data-action="agent-edit-cancel">${escapeHtml(S.cancel)}</button>
        </div>
      </form>
      <p class="curation-item-error" role="alert" hidden></p>
    </article>`;
  }

  function receiptText(card, phase) {
    const agent = agentName(card.agent);
    const parts = card.change_parts || {};
    const aka = card.kind === 'name' && parts.mode === 'also_known_as';
    const failedAsk = card.asked === false && Boolean(card.ask_reason);
    if (phase === 'dismissed') return S.dismissed(agent);
    if (phase === 'undone') {
      if (card.kind === 'name') return (aka ? S.undoneAlsoKnownAs : S.undoneRename)(parts.from || '', parts.to || '');
      if (failedAsk) return S.undoneNotAsked;
      return card.asked === true ? S.undone : S.undonePlain;
    }
    if (card.incomplete) return S.acceptedPartial(agent);
    if (card.kind === 'name') return (aka ? S.acceptedAlsoKnownAs : S.acceptedRename)(agent, parts.from || '', parts.to || '');
    if (card.kind === 'same_person') {
      const {kept, other} = pairOf(card);
      return kept.name && other.name ? S.acceptedSamePerson(agent, kept.name, other.name) : S.acceptedPlain(agent);
    }
    // Thinking again is claimed only when the journal reports it asked.
    if (failedAsk) return S.acceptedNotAsked(agent);
    return (card.asked === true ? S.accepted : S.acceptedPlain)(agent);
  }

  function receiptHtml(card, phase, note = '') {
    const warn = (card.asked === false && card.ask_reason && card.kind !== 'name' && card.kind !== 'same_person') || note;
    const undo = phase === 'accepted' && card.can_undo
      ? `<button class="curation-button" type="button" data-action="agent-undo">${escapeHtml(S.undo)}</button>`
      : '';
    return `<div class="sg-receipt${warn ? ' sg-stale' : ''}" ${rowAttrs(card)} data-phase="${phase}" role="status">
      <p>${escapeHtml(note || receiptText(card, phase))}</p>
      ${undo}
      ${phase === 'dismissed' ? '' : openHtml(card).replace('class="sg-open"', 'class="sg-open sg-open-inline"')}
    </div>`;
  }

  function earlierRowHtml(card) {
    const isStalePair = card.kind === 'same_person' && card.status === 'stale';
    const pairStale = isStalePair
      ? {journal_candidate: S.earlierInDuplicates, owner_answered: S.earlierKeptSeparate,
        journal_question: S.earlierNotAccepted, busy: S.earlierNotAccepted}[card.stale_reason]
      : '';
    const status = pairStale || (card.incomplete && card.status === 'accepted' ? S.earlierPartial : {
      accepted: S.earlierAccepted,
      dismissed: S.earlierDismissed,
      undone: S.earlierUndone,
      stale: S.earlierStale
    }[card.status] || '');
    const subject = card.kind === 'same_person'
      ? namesList(people(card).map((person) => person.name).filter(Boolean))
      : (card.place?.kind === 'entity' ? (card.place?.name || '') : (card.place?.title || ''));
    const meta = [agentText(card.agent), status, when(card.updated_at || card.created_at)].filter(Boolean).join(SEP);
    const undo = card.status === 'accepted' && card.can_undo
      ? `<button class="curation-button" type="button" data-action="agent-undo">${escapeHtml(S.undo)}</button>` : '';
    const actions = card.status === 'accepted'
      ? `<div class="sg-earlier-actions" ${attrs(card)}>${undo}${openHtml(card)}</div>`
      : (isStalePair && card.stale_reason === 'journal_candidate'
        ? `<a href="${escapeHtml(DUPLICATES_URL)}">${escapeHtml(S.open)}</a>`
        : (openUrl(card) ? `<a href="${escapeHtml(openUrl(card))}">${escapeHtml(S.open)}</a>` : ''));
    return `<li data-earlier="${escapeHtml(card.id)}" data-place="${escapeHtml(`earlier ${card.id}`)}"><span class="what"><b>${escapeHtml(S.kind[card.kind] || '')}</b>${subject ? escapeHtml(SEP + subject) : ''}</span><span class="meta">${escapeHtml(meta)}</span>${actions}</li>`;

  }

  // --- state -----------------------------------------------------------------
  // `wanted` is how many waiting ones the owner has open, and `agent` whose the
  // lists are: the address can be ahead of them.
  const unread = (url) => ({agent: agentIn(url), wanted: PAGE, pending: [], earlier: [], agents: [], failed: false, loaded: false, pendingNext: null, earlierNext: null, pendingTotal: null});
  const state = {...unread(global.location.href), wanted: kept?.wanted || PAGE};
  const ownPath = global.location.pathname;
  const byId = new Map();

  const query = (status, limit, before) => listUrl(status, limit, before, state.agent);

  let loads = 0;
  let loadedSeq = 0;

  async function load() {
    const seq = ++loads;
    // As many as "show more" has brought.
    const many = (shown) => (unsent().length ? LIST_MAX : Math.min(shown, LIST_MAX));
    try {
      const [pending, earlier] = await Promise.all([
        ctx.read(query(PENDING_STATUS, many(state.wanted)), LOAD),
        ctx.read(query(EARLIER_STATUS, many(Math.max(PAGE, state.earlier.length))), LOAD)
      ]);
      if (seq < loadedSeq) return;
      loadedSeq = seq;
      take(pending, earlier);
    } catch (err) {
      global.logError?.(err, {context: 'curation-agent-suggestions'});
      if (seq < loadedSeq || (state.loaded && global.readOutcome(err) === 'transient')) return;
      state.pending = [];
      state.earlier = [];
      state.failed = true;
      know();
    }
  }

  // Turns to the agent, or everyone, an address asks about. What was read for
  // the one before is not taken any more.
  function turnTo(url) {
    Object.assign(state, unread(url));
    loadedSeq = ++loads;
  }

  // Reads the lists an address asks about, and answers with what puts them in
  // place of the ones shown.
  async function readFor(url, read) {
    const [pending, earlier] = await Promise.all(global.agentSuggestionLists(url, {typed: unsent()}).map((list) => read(list, LOAD)));
    return () => {
      turnTo(url);
      take(pending, earlier);
    };
  }

  function take(pending, earlier) {
    const items = (list) => (Array.isArray(list?.items) ? list.items : []);
    state.earlier = items(earlier);
    // The two are read side by side, so one that changed between them can be in both.
    // It isn't offered as waiting then.
    const passed = new Set(state.earlier.map((card) => String(card.id)));
    state.pending = items(pending).filter((card) => !passed.has(String(card.id)));
    state.agents = Array.isArray(pending?.agents) ? pending.agents : [];
    state.pendingNext = pending?.next_cursor || null;
    state.earlierNext = earlier?.next_cursor || null;
    state.pendingTotal = totalWaiting();
    if (state.pendingTotal != null) state.pendingTotal = Math.max(0, state.pendingTotal - (items(pending).length - state.pending.length));
    state.failed = false;
    know();
  }

  function know() {
    state.loaded = true;
    // The lists come a page at a time. One that was answered here and isn't on
    // them is still what the journal last said it was.
    byId.forEach((card, id) => { if (card.status === 'pending') byId.delete(id); });
    state.pending.concat(state.earlier).forEach((card) => byId.set(String(card.id), card));
  }

  // The group's count is every waiting suggestion, not just the page shown:
  // the journal reports each agent's waiting count beside the list.
  function totalWaiting() {
    const source = state.agent;
    const counts = state.agents
      .filter((agent) => !source || agent.source === source)
      .map((agent) => Number(agent.pending_count))
      .filter((n) => Number.isFinite(n) && n >= 0);
    return counts.length ? counts.reduce((sum, n) => sum + n, 0) : null;
  }

  function pendingCount() {
    if (state.failed) return null;
    const shown = state.pending.filter((card) => card.status === 'pending').length;
    // Without the journal's count, more than are shown is all that is known.
    return Math.max(shown, state.pendingTotal ?? (state.pendingNext ? Infinity : 0));
  }

  function moreHtml(list) {
    return `<button class="curation-button curation-button-link" type="button" data-action="agent-more" data-list="${list}">${escapeHtml(S.showMore)}</button>`;
  }

  async function loadMore(button, onChange) {
    const earlier = button.dataset.list === 'earlier';
    const wanted = state.wanted;
    if (!earlier) state.wanted = state.pending.length + PAGE;
    const held = document.activeElement === button;
    if (button.nextElementSibling?.hasAttribute('data-more-error')) button.nextElementSibling.remove();
    try {
      const added = await bring(button, earlier, onChange);
      // The button goes with the last of them, and the keyboard on to those.
      if (held && added && !button.isConnected && [null, document.body].includes(document.activeElement)) {
        added.querySelector('button, a, input')?.focus({preventScroll: true});
      }
    } catch (err) {
      global.logError?.(err, {context: 'curation-agent-more'});
      state.wanted = wanted;
      const note = document.createElement('p');
      note.className = 'curation-item-error';
      note.setAttribute('data-more-error', '');
      note.setAttribute('role', 'alert');
      note.textContent = S.loadFailed;
      button.insertAdjacentElement('afterend', note);
    }
  }

  // Brings the next ones before the button that asks for them, and answers with
  // the first.
  async function bring(button, earlier, onChange) {
    const before = earlier ? state.earlierNext : state.pendingNext;
    const limit = earlier ? PAGE : Math.min(state.wanted - state.pending.length, LIST_MAX);
    if (!before || limit < 1) return null;
    button.disabled = true;
    let more;
    try {
      more = await ctx.read(query(earlier ? EARLIER_STATUS : PENDING_STATUS, limit, before), LOAD);
    } finally {
      button.disabled = false;
    }
    // The page was drawn again meanwhile, with its own button.
    if (!button.isConnected) return null;
    const listed = new Set(state.pending.concat(state.earlier).map((card) => String(card.id)));
    const items = (Array.isArray(more?.items) ? more.items : []).filter((card) => !listed.has(String(card.id)));
    items.forEach((card) => byId.set(String(card.id), card));
    let first;
    if (earlier) {
      state.earlier = state.earlier.concat(items);
      state.earlierNext = more?.next_cursor || null;
      const fold = button.closest('.sg-earlier');
      const list = fold.querySelector('ul');
      const had = list.children.length;
      list.insertAdjacentHTML('beforeend', items.map(earlierRowHtml).join(''));
      first = list.children[had];
      fold.querySelector('summary').textContent = `${S.earlier} (${state.earlier.length})`;
      if (!state.earlierNext) button.remove();
    } else {
      state.pending = state.pending.concat(items);
      state.pendingNext = more?.next_cursor || null;
      const last = button.previousElementSibling;
      button.insertAdjacentHTML('beforebegin', items.map((card) => (card.status === 'stale' ? staleCardHtml(card) : pendingCardHtml(card))).join(''));
      first = last ? last.nextElementSibling : button.parentElement.firstElementChild;
      if (!state.pendingNext) button.remove();
    }
    onChange();
    return items.length ? first : null;
  }

  // After an answer as many wait on the page again. What can't be read stays
  // behind "show more".
  function refill(node, onChange) {
    const button = node?.closest('[data-review-group]')?.querySelector('[data-action="agent-more"][data-list="pending"]');
    if (!button || button.disabled) return;
    bring(button, false, onChange).catch((err) => global.logError?.(err, {context: 'curation-agent-refill'}));
  }

  function filteredAgent() {
    const source = state.agent;
    if (!source) return null;
    return state.agents.find((agent) => agent.source === source)
      || state.pending.concat(state.earlier).map((card) => card.agent).find((agent) => agent?.source === source)
      || {source, label: ''};
  }

  function showAllHref() {
    return `${ownPath}${global.location.hash || ''}`;
  }

  // The group renders whenever there is anything to say: something waiting,
  // something earlier, a failed load, or an owner who arrived for one agent.
  // `held`: a card that is no longer in it has something to say there.
  function groupHtml(isOpen, held = false) {
    if (!state.loaded) return '';
    const filtered = filteredAgent();
    if (!held && !state.failed && !state.pending.length && !state.earlier.length && !filtered) return '';
    const cards = state.pending.map((card) => (card.status === 'stale' ? staleCardHtml(card) : pendingCardHtml(card))).join('');
    const filterLine = filtered
      ? `<p class="sg-filter">${escapeHtml((state.failed || state.pending.length ? S.onlyFrom : S.noneFrom)(agentText(filtered)))} <a href="${escapeHtml(showAllHref())}" data-agent-show-all>${escapeHtml(S.showAll)}</a></p>`
      : '';
    const failed = state.failed
      ? `<p class="curation-item-error">${escapeHtml(S.loadFailed)}</p><div class="curation-actions"><button class="curation-button" type="button" data-action="agent-reload">${escapeHtml(S.retry)}</button></div>`
      : '';
    const earlier = state.earlier.length
      ? `<details class="sg-earlier"><summary>${escapeHtml(S.earlier)} (${state.earlier.length})</summary><ul>${state.earlier.map(earlierRowHtml).join('')}</ul>${state.earlierNext ? moreHtml('earlier') : ''}</details>`
      : '';
    return `<details class="curation-group" data-review-group="agents" ${isOpen ? 'open' : ''}><summary data-place="group agents">${escapeHtml(S.group)} <span data-group-count></span></summary><div class="curation-group-items">${filterLine}${failed}${cards}${state.pendingNext ? moreHtml('pending') : ''}${earlier}</div></details>`;
  }

  // --- actions ---------------------------------------------------------------
  function cardFor(node) {
    return node?.closest('[data-agent-suggestion]') || null;
  }

  function current(node) {
    return byId.get(String(node?.dataset?.suggestionId || '')) || null;
  }

  // What is said of an answered card is as tall as the card was, so the next
  // one doesn't move up under the finger.
  function replace(node, html) {
    const holder = document.createElement('div');
    holder.innerHTML = html.trim();
    const next = holder.firstElementChild;
    if (next.matches('.sg-receipt, .sg-stale') && node.offsetHeight) next.style.minHeight = `${node.offsetHeight}px`;
    node.replaceWith(next);
    return next;
  }

  // Says what became of a card, in each place the page has it: an answered one
  // is among the earlier ones too.
  function tell(node, card, phase, note = '') {
    const group = node.closest('[data-review-group]');
    const told = replace(node, receiptHtml(card, phase, note));
    group?.querySelectorAll('[data-agent-suggestion]').forEach((other) => {
      if (other !== told && other.dataset.suggestionId === told.dataset.suggestionId) replace(other, receiptHtml(card, phase, note));
    });
    return told;
  }

  function remember(card) {
    const was = byId.get(String(card?.id));
    if (was?.status === 'pending' && card?.status !== 'pending' && state.pendingTotal != null) {
      state.pendingTotal = Math.max(0, state.pendingTotal - 1);
    }
    if (card?.id) byId.set(String(card.id), card);
    const asNow = (item) => (String(item.id) === String(card?.id) ? card : item);
    state.pending = state.pending.map(asNow).filter((item) => ['pending', 'stale'].includes(item.status));
    state.earlier = state.earlier.map(asNow);
    return card;
  }

  function setBusy(node, busy) {
    node.dataset.busy = String(busy);
    node.querySelectorAll('button, input, textarea').forEach((control) => { control.disabled = busy; });
  }

  function showError(node, message) {
    const error = node.querySelector('.curation-item-error');
    if (!error) return;
    error.textContent = message || '';
    error.hidden = !message;
    if (message) error.scrollIntoView({block: 'nearest'});
  }

  function updating(node) {
    return replace(node, `<div class="sg-receipt" ${node.getAttributeNames().filter((n) => n.startsWith('data-')).map((n) => `${n}="${escapeHtml(node.getAttribute(n))}"`).join(' ')} role="status"><p class="sg-updating">${escapeHtml(S.updating)}</p></div>`);
  }

  // Makes one choice on a card. The journal finishes one it had only begun
  // when it lists the suggestions, so the list is what shows it was made; `card`
  // is then the card as the journal has it.
  async function choose(card, verb, {tools, status, kind, refused, body = {}, draw}) {
    let found = null;
    const settled = (result) => ({...result, card: result.value?.suggestion || found || card});
    draw(settled(await tools.choose({
      subject: `agent-suggestion:${card.id}`,
      kind,
      path: `${API}/${encodeURIComponent(card.id)}/${verb}`,
      body,
      refused,
      limitMs: 300000,
      check: async () => {
        let before = '';
        do {
          // Under any answer, since another one may be looked up in this.
          const params = new URLSearchParams({status: 'pending,stale,accepted,dismissed,undone', limit: String(LIST_MAX)});
          if (before) params.set('before', before);
          const read = await ctx.read(`${API}?${params}`, LOAD);
          found = read.items.find((item) => String(item.id) === String(card.id)) || null;
          before = read.next_cursor;
        } while (!found && before);
        return found;
      },
      shown: (read) => read?.status === status,
      late: (result) => draw(settled(result))
    })));
  }

  // The journal answered it some other way already, and its list says how.
  function answeredElsewhere(result) {
    return ['not_pending', 'not_accepted'].includes(result.error?.reasonCode);
  }

  // The owner's words on a card that can't take them any more. "ok" puts a card
  // away: with words on it that is for the button that says so.
  function withWords(node, box) {
    node.querySelector('[data-action="agent-stale-ok"]')?.remove();
    node.appendChild(box);
    return node;
  }

  // It was answered some other way, or what it would change has changed: the
  // card says so in its place, with what the owner had `typed` on it.
  function tellAsHeld(node, result, card, tools, typed = '') {
    const changed = result.error?.reasonCode === 'already_changed' && result.error.payload?.suggestion;
    const held = changed ? {...changed, status: 'stale'} : answeredElsewhere(result) && result.card;
    if (!held || held.status === card.status || held.status === 'pending') return false;
    remember(held);
    const told = held.status === 'stale' ? replace(node, staleCardHtml(held)) : tell(node, held, held.status);
    if (typed) withWords(told, tools.wordsBox(typed));
    if (!changed) tools.reload();
    return true;
  }

  async function accept(node, value, tools) {
    const card = current(node);
    if (!card) return;
    const held = node.contains(document.activeElement) ? document.activeElement : null;
    const field = node.querySelector('[data-agent-edit-value]');
    const typed = field && field.value !== field.defaultValue ? field.value : '';
    if (typed) sending.set(String(card.id), typedIn(drawn).find((one) => one.id === String(card.id)));
    // The card itself waits aside, with what was typed and picked in it.
    const waiting = updating(node);
    const place = () => (waiting.isConnected ? waiting : node);
    await choose(card, 'accept', {
      tools,
      status: 'accepted',
      kind: 'accept-suggestion',
      refused: ['invalid_body'],
      body: value === undefined ? {} : {value},
      draw(result) {
        sending.delete(String(card.id));
        if (result.state === 'saved') {
          refill(tell(place(), remember(result.card), 'accepted'), tools.onChange);
        } else if (!tellAsHeld(place(), result, card, tools, typed)) {
          if (waiting.isConnected) waiting.replaceWith(node);
          // Unless the owner has gone on to something else.
          if (held && [null, document.body].includes(document.activeElement)) held.focus({preventScroll: true});
          if (result.state === 'unconfirmed') showError(node, S.acceptUnconfirmed);
          else if (result.state !== 'dropped') showError(node, global.SolWrites.unsettledText(result.state) || S.acceptFailed);
          if (answeredElsewhere(result)) tools.reload();
        }
        tools.onChange();
      }
    });
  }

  async function act(node, verb, phase, tools) {
    const card = current(node);
    if (!card) return;
    setBusy(node, true);
    await choose(card, verb, {
      tools,
      status: phase,
      kind: `${verb}-suggestion`,
      refused: [],
      draw(result) {
        setBusy(node, false);
        if (result.state === 'saved') {
          refill(tell(node, remember(result.card), phase), tools.onChange);
        } else if (result.error?.reasonCode === 'undo_refused') {
          // The change stays accepted; the owner's later work is never overwritten.
          const kept = remember({...(result.error.payload?.suggestion || card), can_undo: false});
          tell(node, kept, kept.status, S.undoRefused);
        } else if (result.state !== 'dropped' && !tellAsHeld(node, result, card, tools)) {
          let error = node.querySelector('.curation-item-error');
          if (!error) {
            error = document.createElement('p');
            error.className = 'curation-item-error';
            error.setAttribute('role', 'alert');
            node.appendChild(error);
          }
          showError(node, result.state === 'unconfirmed' ? S.actionUnconfirmed
            : global.SolWrites.unsettledText(result.state) || S.actionFailed);
          if (answeredElsewhere(result)) tools.reload();
        }
        tools.onChange();
      }
    });
  }

  // After the group is drawn again: a card being edited, one with an answer on
  // its way and one that says what went wrong stay as they were. `cardAfter`
  // finds the card that comes after one that was between others.
  // `at` is the card the owner was at, on a return.
  function keep(was, now, tools, at = null) {
    const left = {typed: unsent(), at: owed.at || at};
    drawn = now;
    if (was) keepCards(was, now, tools.cardAfter);
    else if (kept?.earlier && now.querySelector('.sg-earlier')) now.querySelector('.sg-earlier').open = true;
    // Without the list nobody can say which of them is still there.
    owed = state.failed ? left : {typed: [], at: null};
    if (!state.failed) putBack(now, left, tools);
  }

  // Whether a card can still be answered in the owner's own words. The kinds that
  // can are the same for as long as they wait.
  const takesWords = (card) => card?.status === 'pending';

  function keepCards(was, now, cardAfter) {
    const earlier = now.querySelector('.sg-earlier');
    if (earlier && was.querySelector('.sg-earlier')?.open) earlier.open = true;
    const idOf = (card) => card.dataset.suggestionId;
    // One that was answered is listed under the earlier ones too, so a card is
    // only matched with one of its own list.
    const cards = [was, now].map((group) => Array.from(group.querySelectorAll('[data-agent-suggestion]'))
      .filter((card) => !card.closest('.sg-earlier')));
    const busy = (node) => node.dataset.busy === 'true' || node.querySelector('.sg-updating');
    // The answer may be on its way from the other place the card is in.
    const waiting = new Set(Array.from(was.querySelectorAll('[data-agent-suggestion]')).filter(busy).map(idOf));
    const out = (node) => waiting.has(idOf(node));
    // What was said of one stays, with its undo, for as long as it's so.
    const said = (node) => node.dataset.phase && byId.get(idOf(node))?.status === node.dataset.phase;
    const listed = (node) => !state.agent || byId.get(idOf(node))?.agent?.source === state.agent;
    const box = now.querySelector('.curation-group-items');
    const end = box.querySelector('[data-action="agent-more"][data-list="pending"]') || earlier;
    const ids = cards[0].map(idOf);
    cards[0].forEach((node, index) => {
      const same = cards[1].find((other) => idOf(other) === idOf(node));
      const error = node.querySelector('.curation-item-error');
      if (same) {
        if (out(node) || said(node) || (node.querySelector('[data-agent-edit-form]') && takesWords(byId.get(idOf(node))))
          || (error && !error.hidden && !same.classList.contains('sg-stale'))) same.replaceWith(node);
        return;
      }
      // One the list no longer has stays in its place: it is answered, or waits
      // there for the reply.
      if (!(said(node) && listed(node)) && !out(node)) return;
      const next = cardAfter(cards[1], idOf, {before: ids.slice(0, index), after: ids.slice(index + 1)}) || end;
      if (next) next.insertAdjacentElement('beforebegin', node);
      else box.appendChild(node);
    });
    const lines = Array.from(now.querySelectorAll('[data-earlier]'));
    was.querySelectorAll('.sg-earlier [data-agent-suggestion]').forEach((node) => {
      const error = node.querySelector('.curation-item-error');
      const line = lines.find((other) => other.dataset.earlier === idOf(node));
      const failed = error && !error.hidden && byId.get(idOf(node))?.status === 'accepted';
      if (!line || !(said(node) || busy(node) || failed)) return;
      line.children[2]?.remove();
      line.appendChild(node);
    });
  }

  // Handles clicks and submits inside the agents group; returns true when the
  // event was one of ours.
  function handle(event, tools) {
    const {onChange, reload} = tools;
    const form = event.target.closest?.('[data-agent-edit-form]');
    if (event.type === 'submit' && form) {
      event.preventDefault();
      const node = cardFor(form);
      const card = current(node);
      const input = form.querySelector('[data-agent-edit-value]');
      const text = String(input?.value || '').trim();
      if (!card || !text) return true;
      const value = card.kind === 'name'
        ? {text, mode: card.change_parts?.mode || 'replace'}
        : {text};
      accept(node, value, tools);
      return true;
    }
    const keep = event.target.closest?.('[data-agent-keep]');
    if (event.type === 'change' && keep) {
      const node = cardFor(keep);
      const card = current(node);
      if (!card) return true;
      keepChoice.set(String(card.id), keep.value);
      const then = node.querySelector('.sg-then');
      if (then) then.textContent = thenText(card);
      const acceptBtn = node.querySelector('[data-action="agent-accept"]');
      if (acceptBtn && card.kind === 'same_person' && pairOf(card).kept.name) {
        acceptBtn.textContent = window.JournalI18n.render('journal.window.facets.curation.suggestions.same.person.merge.action', [['kept_name', String(pairOf(card).kept.name)]]);
      }
      const open = node.querySelector('.curation-actions .sg-open');
      if (open) open.outerHTML = openHtml(card);
      return true;
    }
    if (event.type !== 'click') return false;
    const button = event.target.closest?.('[data-action^="agent-"]');
    if (!button) return false;
    const node = cardFor(button);
    const card = current(node);
    switch (button.dataset.action) {
      case 'agent-reload':
        reload();
        return true;
      case 'agent-more':
        loadMore(button, onChange);
        return true;
      case 'agent-accept':
        accept(node, card?.kind === 'same_person' && keptId(card) ? {keep_id: keptId(card)} : undefined, tools);
        return true;
      case 'agent-edit':
        if (card) replace(node, editHtml(card)).querySelector('[data-agent-edit-value]')?.focus();
        return true;
      case 'agent-edit-cancel':
        if (card) replace(node, pendingCardHtml(card));
        return true;
      case 'agent-dismiss':
        act(node, 'dismiss', 'dismissed', tools);
        return true;
      case 'agent-undo':
        act(node, 'undo', 'undone', tools);
        return true;
      case 'agent-stale-ok':
        if (node) node.remove();
        state.pending = state.pending.filter((item) => String(item.id) !== String(card?.id));
        onChange();
        return true;
      default:
        return false;
    }
  }

  const showsFor = (url) => agentIn(url) === state.agent;

  // ---- the owner's place

  const idOf = (card) => card.dataset.suggestionId;
  const mainCards = (group) => Array.from(group?.querySelectorAll('.sg-card') || []);

  // What the owner has typed and not sent: in a card that is open for it, or shown
  // on one that can't take it any more.
  function typedIn(group) {
    const rows = Array.from(group?.querySelectorAll('[data-place]') || []);
    const ids = rows.map((row) => row.dataset.place.slice(placeOf('').length));
    return rows.flatMap((row, index) => {
      const field = row.querySelector('[data-agent-edit-value]');
      const shown = row.querySelector('[data-kept-words]');
      if (!field && !shown) return [];
      return [{
        id: ids[index], agent: row.dataset.agent || '', words: row.querySelector('.sg-place, p').textContent.trim(),
        selection: field ? [field.selectionStart, field.selectionEnd, field.selectionDirection] : null,
        text: field ? field.value : shown.dataset.keptWords, sent: field?.dataset.sent, changed: !field || field.value !== field.defaultValue,
        before: ids.slice(0, index), after: ids.slice(index + 1)
      }];
    });
  }

  // What a return brought, or a list that couldn't be read took off the page,
  // until there is a list to put it in.
  let owed = {typed: kept?.typed || [], at: null};
  // The group as it was last drawn.
  let drawn = null;
  const unsent = () => [...owed.typed, ...typedIn(drawn)];
  // What was typed and is on its way, by card, until its answer. It can still be
  // refused after the owner has left, so their place has it too.
  const sending = new Map();
  // The journal took these words.
  const taken = (one) => one.sent === one.text && byId.get(one.id)?.status === 'accepted';

  function save(group) {
    const out = Array.from(sending.values(), (one) => ({...one, sent: one.text}));
    const typed = unsent();
    const fold = group?.querySelector('.sg-earlier');
    return {
      wanted: state.wanted, keep: [...keepChoice], typed: [...typed, ...out],
      earlier: fold ? fold.open : Boolean(kept?.earlier),
      unfinished: typed.some((one) => one.changed)
    };
  }

  // Whether the group has something to say though no suggestion is left in it. `at`
  // is the card the owner was at, on a return.
  const holds = (at) => Boolean(at) || unsent().some((one) => one.changed && !taken(one) && (!state.agent || one.agent === state.agent));

  // Puts what isn't sent back in its card, or shows it: on the card, when that is
  // here and out of date, or else in its place. Nothing is sent. The
  // card the owner was at is there as well: as the journal says it was answered, or
  // as gone.
  function putBack(group, {typed, at}, {cardAfter, saidCard, wordsBox}) {
    const box = group.querySelector('.curation-group-items');
    const missing = new Map(at ? [[at.id.slice(placeOf('').length), at]] : []);
    const drawnAs = (html) => {
      const holder = document.createElement('div');
      holder.innerHTML = html.trim();
      return holder.firstElementChild;
    };
    typed.forEach((one) => {
      const node = Array.from(group.querySelectorAll('[data-agent-suggestion]')).find((other) => idOf(other) === one.id && !other.closest('.sg-earlier'));
      const card = byId.get(one.id);
      if (taken(one) || node?.querySelector('[data-agent-edit-value], [data-kept-words]')) return;
      if (node && takesWords(card)) {
        const field = replace(node, editHtml(card)).querySelector('[data-agent-edit-value]');
        field.value = one.text;
        if (one.selection) {
          const selection = one.selection;
          field.setSelectionRange(...selection);
          // WebKit resets the range when Tab first reaches a rebuilt editor.
          // A click or tap chooses a new position instead.
          const resume = () => {
            if (field.selectionStart === selection[0] && field.selectionEnd === selection[1]) return;
            const {value, selectionStart, selectionEnd} = field;
            setTimeout(() => {
              if (document.activeElement === field && field.value === value
                  && field.selectionStart === selectionStart && field.selectionEnd === selectionEnd) {
                field.setSelectionRange(...selection);
              }
            }, 0);
          };
          field.addEventListener('focus', resume, {once: true});
          field.addEventListener('pointerdown', () => field.removeEventListener('focus', resume), {once: true});
        }
        if (one.sent !== undefined) field.dataset.sent = one.sent;
      } else if (node && one.changed) {
        withWords(node, wordsBox(one.text));
      } else if (one.changed && (!state.agent || one.agent === state.agent)) {
        missing.set(one.id, {...one, ...missing.get(one.id), id: placeOf(one.id), typed: one.text});
      }
    });
    missing.forEach((was, id) => {
      const cards = mainCards(group);
      const there = [...cards, ...group.querySelectorAll('[data-answered-card]')];
      if (there.some((one) => one.dataset.place === was.id) || (!was.typed && state.pendingNext && !byId.has(id))) return;
      const card = byId.get(id);
      let row;
      if (!was.typed && ['accepted', 'dismissed', 'undone'].includes(card?.status)) {
        row = drawnAs(receiptHtml(card, card.status));
      } else if (card?.status === 'stale') {
        // The journal lists one that is out of date with the earlier ones. It isn't
        // gone, so the card says what it is, with the owner's words on it.
        row = drawnAs(staleCardHtml(card));
        if (was.typed) withWords(row, wordsBox(was.typed));
      } else {
        row = saidCard(was);
      }
      const next = cardAfter(cards, idOf, was) || box.querySelector('[data-action="agent-more"][data-list="pending"]') || group.querySelector('.sg-earlier');
      if (next) next.insertAdjacentElement('beforebegin', row);
      else box.appendChild(row);
    });
  }

  // A card as it is without the owner's words on it.
  function drawAgain(node) {
    const card = current(node);
    return replace(node, card.status === 'stale' ? staleCardHtml(card) : receiptHtml(card, card.status));
  }

  // What the owner has typed that the list an address asks for leaves out, as one
  // text, or ''.
  function losesTo(url) {
    const agent = agentIn(url);
    const lost = agent ? unsent().filter((one) => one.changed && !taken(one) && one.agent !== agent) : [];
    return lost.length ? JSON.stringify(lost.map((one) => [one.id, one.text])) : '';
  }

  return {load, readFor, turnTo, showsFor, groupHtml, keep, handle, pendingCount, setFacetTitles, save, holds, drawAgain, losesTo};
};
})();
