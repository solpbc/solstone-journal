// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A look at a person, or at anything else the journal keeps a page for, from a
// view that names one: `SolPersonPreview.open({ href, name, opener, signal })`.
//
// `href` is the link to that page in Entities, and the way to all of it. The
// preview shows what the journal has written down, never what it makes of it.
// A link marked `data-look="person"` opens here, with the name in `data-look-name`.
(function (global) {
  const words = (id, args) => global.JournalI18n.render(id, args);

  function said(entity) {
    const facets = (entity.facets || []).filter((facet) => facet.name);
    const notes = Number(entity.total_observation_count) || 0;
    const aliases = (entity.aka || []).map(String);
    return [
      ...facets.map((facet) => facet.description),
      aliases.length && words('journal.window.entities.detail.aliases.other.names', [['aliases', global.JournalI18n.list(aliases)]]),
      facets.length && words('journal.window.facets.curation.suggestions.person.facet.membership', [['facet_list', global.JournalI18n.list(facets.map((facet) => String(facet.title || facet.name)))]]),
      notes && words('journal.window.facets.curation.suggestions.person.notes.count', [['quantity', global.JournalI18n.cardinalQuantity(notes)], ['count', String(notes)]]),
      entity.last_active_day && words('journal.window.entities.detail.last.mentioned.date', [['day', global.JournalFormat.day(entity.last_active_day)]])
    ].filter(Boolean);
  }

  // As words, never as markup: names and notes are whatever was written.
  function draw(entity) {
    const lines = said(entity);
    if (!lines.length) return null;
    const list = document.createElement('ul');
    list.className = 'sol-person';
    lines.forEach((text) => {
      const line = document.createElement('li');
      line.textContent = text;
      list.append(line);
    });
    return list;
  }

  const full = (href, name) => ({ label: words('journal.window.facets.curation.suggestions.open.person.name', [['person_name', name]]), href });

  // One that was merged or deleted has no page to go to.
  async function load(href, name, read) {
    const id = decodeURIComponent(new URL(href, global.location.href).hash.slice(1));
    let entity;
    try {
      ({ entity } = await read(`/app/entities/api/journal/entity/${encodeURIComponent(id)}`));
    } catch (error) {
      if (error?.status !== 404) throw error;
      return { node: null, full: null };
    }
    const called = entity.name || name;
    return { node: draw(entity), title: called, kind: entity.type?.toLocaleLowerCase(document.documentElement.lang || undefined), full: full(href, called) };
  }

  function open({ href, name, kind, opener, signal }) {
    return global.SolGlance.open({
      signal,
      opener,
      kind,
      title: name,
      load: ({ read }) => load(href, name, read),
      empty: words('journal.window.shared.look.person.empty', [['person_name', name]]),
      full: full(href, name)
    });
  }

  global.SolGlance.looks.person = ({ link, ...rest }) => open({ ...rest, name: link.dataset.lookName || link.textContent.trim() });
  global.SolPersonPreview = { open };
})(window);
