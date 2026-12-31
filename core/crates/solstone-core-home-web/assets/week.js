// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  // The week page is part of home. Home's mount hands it its context, and
  // what the page adds goes with home.

  function esc(s) {
    return String(s ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  }

  function cssEscape(value) {
    const raw = String(value ?? '');
    if (typeof CSS !== 'undefined' && typeof CSS.escape === 'function') return CSS.escape(raw);
    return raw.replace(/["\\]/g, '\\$&');
  }

  function markdown(text) {
    if (window.AppServices && typeof window.AppServices.renderMarkdown === 'function') {
      return window.AppServices.renderMarkdown(text);
    }
    return esc(text);
  }

  let activeMenu = null;

  function closeOpenMenu() {
    if (activeMenu) {
      const { btn, dropdown } = activeMenu;
      btn.setAttribute('aria-expanded', 'false');
      dropdown.hidden = true;
      dropdown.style.display = 'none';
      activeMenu = null;
    }
  }

  function openMenu(wrapper) {
    const btn = wrapper.querySelector('.week-menu-btn');
    const dropdown = wrapper.querySelector('.week-menu-dropdown');
    btn.setAttribute('aria-expanded', 'true');
    dropdown.hidden = false;
    dropdown.style.display = 'block';
    activeMenu = { btn, dropdown, wrapper };
  }

  function onDocumentClick(e) {
    if (activeMenu && !activeMenu.wrapper.contains(e.target)) {
      closeOpenMenu();
    }
  }

  function onDocumentKeydown(e) {
    if (e.key === 'Escape' && activeMenu) {
      e.preventDefault();
      const btn = activeMenu.btn;
      closeOpenMenu();
      if (btn) btn.focus();
    }
  }

  function rowForKey(model, key) {
    const memoryRow = (model.rows || []).find(function (row) { return row.key === key; });
    if (memoryRow) return memoryRow;
    const days = model.said && model.said.days ? model.said.days : [];
    for (let dayIndex = 0; dayIndex < days.length; dayIndex++) {
      const rows = days[dayIndex].rows || [];
      for (let rowIndex = 0; rowIndex < rows.length; rowIndex++) {
        if (rows[rowIndex].key === key) return rows[rowIndex];
      }
    }
    return null;
  }

  function clockLabel(hhmm) {
    const match = /^(\d{2}):(\d{2})$/.exec(String(hhmm || ''));
    if (!match || Number(match[1]) > 23 || Number(match[2]) > 59) return '';
    return new Date(2000, 0, 1, Number(match[1]), Number(match[2]))
      .toLocaleString(window.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' });
  }

  function isoTimeRange(startedAt, endedAt) {
    const startMatch = /T(\d{2}:\d{2})/.exec(String(startedAt || ''));
    const endMatch = /T(\d{2}:\d{2})/.exec(String(endedAt || ''));
    const start = startMatch ? clockLabel(startMatch[1]) : '';
    const end = endMatch ? clockLabel(endMatch[1]) : '';
    return window.JournalFormat.clockSpan(start, end);
  }

  // A link goes by its address on the page, for coming back to it.
  const linkTo = (href) => 'data-place-part="' + esc(href) + '" href="' + esc(href) + '"';

  const rowPlace = (key) => (key ? ' data-place="' + esc(key) + '"' : '');

  function renderSummaryRowHtml(r, inline) {
    if (r.left_out) {
      let html = '<div class="week-row week-row--left-out" data-memory-key="' + esc(r.key) + '"' + rowPlace(r.key) + '>';
      html += `<span class="week-left-out-text">${window.JournalI18n.renderHtml('journal.window.home.visible.text.left.out.of.this.week')} </span>`;
      html += '<button type="button" class="week-undo-btn" data-action="undo" data-key="' + esc(r.key) + `">${window.JournalI18n.renderHtml('journal.window.home.action.undo')}</button>`;
      html += '</div>';
      return html;
    }
    let html = '<div class="week-row" data-memory-key="' + esc(r.key) + '"' + rowPlace(r.key) + '>';
    html += '<div class="week-row-header">';
    if (!inline) {
      html += '<span class="week-row-day">' + esc(r.day_label) + '</span>';
    }
    html += '<div class="week-row-actions">';
    html += '<div class="week-menu-wrapper">';
    html += '<button type="button" class="week-menu-btn" data-place-part="menu" aria-expanded="false" aria-label="' + window.JournalI18n.renderHtml('journal.window.home.week.menu.accessible.name', [['day', String(r.day_label)]]) + '">···</button>';
    html += '<div class="week-menu-dropdown" hidden style="display:none;">';
    if (r.key) {
      html += '<button type="button" class="week-menu-item week-leave-out-btn" data-action="leave-out" data-key="' + esc(r.key) + `"><span class="week-menu-item-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.leave.out.of.this.week')}</span><span class="week-menu-hint">${window.JournalI18n.renderHtml('journal.window.home.visible.text.only.this.week.changes.the.memory')}</span></button>`;
    }
    html += '<a class="week-menu-item" data-place-part="menu" href="' + esc(r.menu_href) + `"><span class="week-menu-item-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.this.isn.t.right')}</span><span class="week-menu-hint">${window.JournalI18n.renderHtml('journal.window.home.visible.text.opens.where.it.came.from.so')}</span></a>`;
    html += '</div>';
    html += '</div>'; // week-menu-wrapper
    html += '</div>'; // week-row-actions
    html += '</div>'; // week-row-header
    html += '<div class="week-row-text">' + markdown(r.text) + '</div>';
    if (r.peek_caption) {
      html += '<div class="week-row-peek"><a ' + linkTo(r.peek_href) + '>' + esc(r.peek_caption) + ' · ' + esc(r.peek_label) + '</a></div>';
    } else if (r.peek_href && r.peek_label) {
      // The card's heading shows the day. The link's own name says it too,
      // for a list of links read without their headings.
      const name = r.peek_name ? ' aria-label="' + esc(r.peek_name) + '"' : '';
      html += '<div class="week-row-peek"><a ' + linkTo(r.peek_href) + name + '>' + esc(r.peek_label) + '</a></div>';
    }
    html += '</div>'; // week-row
    return html;
  }

  // The days with something to show, each of which has its own block.
  // When the week has at least one day block (experiences or activities),
  // summary-only days from model.rows merge in chronologically so every day
  // appears in order under the same section instead of falling below it.
  function populatedDays(weekDays, rowsByDay, cells) {
    const base = (Array.isArray(weekDays) ? weekDays : []).filter(function (day) {
      return (Array.isArray(day.experiences) && day.experiences.length)
        || (Array.isArray(day.activities) && day.activities.length)
        || Boolean(rowsByDay && rowsByDay.has(day.day));
    });
    if (!base.length || !rowsByDay || !rowsByDay.size) return base;
    const seen = new Set(base.map(function (day) { return day.day; }));
    const cellByDay = new Map();
    (Array.isArray(cells) ? cells : []).forEach(function (c) {
      if (c && typeof c.day === 'string') cellByDay.set(c.day, c);
    });
    const merged = base.slice();
    rowsByDay.forEach(function (rows, dayKey) {
      if (seen.has(dayKey)) return;
      const labelled = rows.find(function (r) { return r && r.day_label; });
      const cell = cellByDay.get(dayKey);
      const dayLabel = labelled
        ? labelled.day_label
        : (cell ? [cell.weekday, cell.day_number].filter(Boolean).join(' ') : '');
      merged.push({
        day: dayKey,
        day_label: dayLabel,
        activities_href: '',
        experiences: [],
        activities: []
      });
    });
    if (merged.length > base.length) {
      merged.sort(function (a, b) { return String(a.day).localeCompare(String(b.day)); });
    }
    return merged;
  }

  function renderWeekDaysHtml(populated, rowsByDay) {
    if (!populated.length) return '';
    let html = '<section class="week-days-section" data-week-days>';
    html += `<h2 class="week-days-heading">${window.JournalI18n.renderHtml('journal.window.home.week.days.heading')}</h2>`;
    populated.forEach(function (day) {
      const exps = Array.isArray(day.experiences) ? day.experiences : [];
      const acts = Array.isArray(day.activities) ? day.activities : [];
      const inlineRows = rowsByDay && rowsByDay.get(day.day) ? rowsByDay.get(day.day) : [];
      html += '<div class="week-day-block" data-week-day-entry="' + esc(day.day) + '" data-place="' + esc(day.day) + '">';
      html += '<div class="week-day-head">';
      html += '<h3 class="week-day-label" tabindex="-1">' + esc(day.day_label) + '</h3>';
      if (day.activities_href) {
        html += '<a class="week-day-open" ' + linkTo(day.activities_href) + '>'
          + window.JournalI18n.renderHtml('journal.window.home.week.day.open.activities')
          + '</a>';
      }
      html += '</div>';
      if (exps.length) {
        html += '<div class="week-day-experiences">';
        exps.forEach(function (exp) {
          const timeRange = isoTimeRange(exp.started_at, exp.ended_at);
          const dot = exp.facet_color
            ? '<span class="week-facet-dot" style="background:' + esc(exp.facet_color) + '" aria-hidden="true"></span>'
            : '';
          const facetTitle = exp.facet_title || exp.primary_facet || '';
          const metaParts = [facetTitle, timeRange].filter(Boolean);
          html += '<a class="week-day-exp" ' + linkTo(exp.href || ('/app/experiences/' + day.day)) + '>';
          html += '<div class="week-day-exp-meta">' + dot + '<span>' + esc(metaParts.join(' · ')) + '</span></div>';
          html += '<div class="week-day-exp-title">' + esc(exp.title || facetTitle) + '</div>';
          if (exp.summary) {
            html += '<p class="week-day-exp-summary">' + esc(exp.summary) + '</p>';
          }
          html += '</a>';
        });
        html += '</div>';
      }
      if (!exps.length && inlineRows.length) {
        inlineRows.forEach(function (r) {
          html += renderSummaryRowHtml(r, true);
        });
      }
      if (acts.length) {
        const summaryText = window.JournalI18n.render('journal.window.home.week.day.activities.summary', [
          ['quantity', window.JournalI18n.cardinalQuantity(acts.length)],
          ['count', String(acts.length)],
        ]);
        html += '<details class="week-day-activities">';
        html += '<summary class="week-day-activities-summary">' + esc(summaryText) + '</summary>';
        html += '<ul class="week-day-activities-list">';
        acts.forEach(function (act) {
          const time = act.time ? (clockLabel(act.time) || act.time) : '';
          const dot = act.facet_color
            ? '<span class="week-facet-dot" style="background:' + esc(act.facet_color) + '" aria-hidden="true"></span>'
            : '';
          html += '<li class="week-day-activity-row">';
          html += '<a class="week-day-activity-link" ' + linkTo(act.href || day.activities_href || '/app/activities/') + '>';
          if (time) html += '<span class="week-day-activity-time">' + esc(time) + '</span>';
          html += dot;
          html += '<span class="week-day-activity-title">' + esc(act.title || '') + '</span>';
          if (act.facet_title) html += '<span class="week-day-activity-facet">' + esc(act.facet_title) + '</span>';
          html += '</a>';
          html += '</li>';
        });
        html += '</ul>';
        if (day.activities_href) {
          html += '<a class="week-day-activities-open" href="' + esc(day.activities_href) + '">'
            + window.JournalI18n.renderHtml('journal.window.home.week.day.open.activities')
            + '</a>';
        }
        html += '</details>';
      }
      html += '</div>';
    });
    html += '</section>';
    return html;
  }

  function renderSaidHtml(said) {
    if (!said) return '';
    if (said.unreadable) {
      return '<p class="week-said-unreadable">' + esc(said.unreadable) + '</p>';
    }
    let html = '<section class="week-said">';
    html += '<h2 class="week-said-heading">' + esc(said.heading) + '</h2>';
    (said.days || []).forEach(function (day) {
      html += '<div class="week-said-day">';
      html += '<p class="week-said-day-label">' + esc(day.day_label) + '</p>';
      (day.rows || []).forEach(function (row) {
        if (row.left_out) {
          html += '<div class="week-row week-row--left-out" data-memory-key="' + esc(row.key) + '"' + rowPlace(row.key) + '>';
          html += `<span class="week-left-out-text">${window.JournalI18n.renderHtml('journal.window.home.visible.text.left.out.of.this.week')} </span>`;
          html += '<button type="button" class="week-undo-btn" data-action="undo" data-key="' + esc(row.key) + `">${window.JournalI18n.renderHtml('journal.window.home.action.undo')}</button>`;
          html += '</div>';
        } else {
          html += '<div class="week-row" data-memory-key="' + esc(row.key) + '"' + rowPlace(row.key) + '>';
          html += '<div class="week-row-header">';
          html += '<div class="week-row-actions">';
          html += '<div class="week-menu-wrapper">';
          html += '<button type="button" class="week-menu-btn" data-place-part="menu" aria-expanded="false" aria-label="' + window.JournalI18n.renderHtml('journal.window.home.week.menu.accessible.name', [['day', String(day.day_label)]]) + '">···</button>';
          html += '<div class="week-menu-dropdown" hidden style="display:none;">';
          html += '<button type="button" class="week-menu-item week-leave-out-btn" data-action="leave-out" data-key="' + esc(row.key) + `"><span class="week-menu-item-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.leave.out.of.this.week')}</span><span class="week-menu-hint">` + esc(said.leave_out_hint) + '</span></button>';
          html += '<a class="week-menu-item" data-place-part="menu" href="' + esc(row.href) + `"><span class="week-menu-item-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.this.isn.t.right')}</span><span class="week-menu-hint">${window.JournalI18n.renderHtml('journal.window.home.visible.text.opens.where.it.came.from.so')}</span></a>`;
          html += '</div>';
          html += '</div>';
          html += '</div>';
          html += '</div>';
          html += '<p class="week-said-quote">"' + esc(row.quote) + '"</p>';
          html += '<a class="week-said-link" ' + linkTo(row.href) + '>' + esc(row.link_label) + '</a>';
          html += '</div>';
        }
      });
      html += '</div>';
    });
    html += '</section>';
    return html;
  }

  function renderWeekHtml(model, opts) {
    let html = '<div class="week-dashboard" data-week-day="' + esc(model.day) + '">';

    // Top Nav (above title): carry a link back to today on standalone week views,
    // and prev/next week steps everywhere. Embedded in Notifications, the parent
    // bar already carries "open the week page".
    const embedded = Boolean(opts && opts.embedded);
    if (!embedded || model.prev_href || model.next_href) {
      html += '<div class="week-nav">';
      if (!embedded) {
        html += '<a class="week-nav-today" href="/app/home">' + window.JournalI18n.renderHtml('journal.window.home.week.navigation.today') + '</a>';
      }
      if (model.prev_href || model.next_href) {
        html += '<div class="week-nav-steps">';
        if (model.prev_href) {
          html += '<a class="week-nav-prev" href="' + esc(model.prev_href) + '">' + esc(model.prev_label) + '</a>';
        }
        if (model.next_href) {
          html += '<a class="week-nav-next" href="' + esc(model.next_href) + '">' + esc(model.next_label) + '</a>';
        }
        html += '</div>';
      }
      html += '</div>';
    }

    // Header
    const titleTag = embedded ? 'h2' : 'h1';
    const titleClass = embedded ? 'week-title' : 'page-title week-title';
    html += '<div class="week-header">';
    html += '<' + titleTag + ' class="' + titleClass + '">' + esc(model.title) + '</' + titleTag + '>';
    if (model.links?.length) {
      html += '<div class="week-nav"><div class="week-nav-steps">';
      for (const link of model.links) {
        html += '<a ' + linkTo(link.href) + '>' + esc(link.label) + '</a>';
      }
      html += '</div></div>';
    }
    if (model.intro !== null) {
      html += '<p class="week-intro">' + esc(model.intro) + '</p>';
    }
    html += '</div>';

    const rowsByDay = new Map();
    (model.rows || []).forEach(function (r) {
      if (r && typeof r.day === 'string' && r.day) {
        if (!rowsByDay.has(r.day)) rowsByDay.set(r.day, []);
        rowsByDay.get(r.day).push(r);
      }
    });
    const populated = populatedDays(model.week_days, rowsByDay, model.cells);
    const shownDays = new Set(populated.map(function (day) { return day.day; }));
    const inlineDays = new Set();
    populated.forEach(function (day) {
      const exps = Array.isArray(day.experiences) ? day.experiences : [];
      if (!exps.length && rowsByDay.has(day.day)) inlineDays.add(day.day);
    });
    const standaloneRows = (model.rows || []).filter(function (r) {
      return !(r && typeof r.day === 'string' && inlineDays.has(r.day));
    });

    // Grid (omitted on factual historical weeks that carry no reflection day states)
    if (Array.isArray(model.cells) && model.cells.length > 0) {
      html += `<div class="week-grid" role="group" aria-label="${window.JournalI18n.renderHtml('journal.window.home.accessible.name.days.of.the.week')}">`;
      // A day with a block further down goes to it. The others only say
      // how the day was.
      model.cells.forEach(function (c) {
        const goes = shownDays.has(c.day);
        html += goes
          ? '<button type="button" class="week-cell week-cell--link ' + esc(c.state) + '" data-week-go="' + esc(c.day) + '" aria-label="' + esc(c.accessible_name) + '">'
          : '<div class="week-cell ' + esc(c.state) + '" role="img" aria-label="' + esc(c.accessible_name) + '">';
        html += '<span class="week-cell-weekday">' + esc(c.weekday) + '</span>';
        html += '<span class="week-cell-day">' + esc(c.day_number) + '</span>';
        html += '<span class="week-cell-mark ' + esc(c.state) + `" aria-hidden="true"></span>`;
        html += goes ? '</button>' : '</div>';
      });
      html += '</div>';
    }

    // The days without a memory. A full week needs no line: the dots show it.
    if (model.missing_line) {
      html += '<p class="week-missing-line">' + esc(model.missing_line) + '</p>';
    }

    // Notice
    if (model.left_out_notice) {
      html += '<p class="week-left-out-notice">' + esc(model.left_out_notice) + '</p>';
    }

    // Experiences lead the week, with inline summary rows for experience-less days.
    html += renderWeekDaysHtml(populated, rowsByDay);

    // Standalone summary rows (e.g. summary-only weeks with no day blocks on disk).
    if (standaloneRows.length) {
      html += '<div class="week-rows">';
      standaloneRows.forEach(function (r) {
        html += renderSummaryRowHtml(r, false);
      });
      html += '</div>';
    }

    html += renderSaidHtml(model.said);

    html += '<p class="week-end-line">' + esc(model.end_line || window.JournalI18n.render('journal.window.home.week.end')) + '</p>';

    if (model.prev_href) {
      html += '<p class="week-prev-repeat"><a href="' + esc(model.prev_href) + '">' + esc(model.prev_label) + '</a></p>';
    }

    html += '</div>';
    return html;
  }

  function wireWeekEvents(container, change) {
    // Menu toggle
    container.querySelectorAll('.week-menu-wrapper').forEach(function (wrapper) {
      const btn = wrapper.querySelector('.week-menu-btn');
      const dropdown = wrapper.querySelector('.week-menu-dropdown');
      if (!btn || !dropdown) return;

      btn.addEventListener('click', function (e) {
        e.stopPropagation();
        const isOpen = btn.getAttribute('aria-expanded') === 'true';
        closeOpenMenu();
        if (!isOpen) openMenu(wrapper);
      });
    });

    container.querySelectorAll('[data-week-go]').forEach(function (btn) {
      btn.addEventListener('click', function () {
        const block = container.querySelector('[data-week-day-entry="' + btn.getAttribute('data-week-go') + '"]');
        if (!block) return;
        block.scrollIntoView({ block: 'start' });
        block.querySelector('.week-day-label').focus({ preventScroll: true });
      });
    });

    // Leave-out and undo buttons
    container.querySelectorAll('[data-action="leave-out"]').forEach(function (btn) {
      btn.addEventListener('click', function (e) {
        e.preventDefault();
        const key = btn.getAttribute('data-key');
        if (key) change?.(key, false);
      });
    });

    container.querySelectorAll('[data-action="undo"]').forEach(function (btn) {
      btn.addEventListener('click', function (e) {
        e.preventDefault();
        const key = btn.getAttribute('data-key');
        if (key) change?.(key, true);
      });
    });
  }

  function drawWeek(container, model, opts, change) {
    container.innerHTML = renderWeekHtml(model, opts);
    wireWeekEvents(container, change);
  }

  // The view another surface draws a week in, from bindDocument. A line left
  // out there is that view's change.
  let host = null;

  // A week drawn by another surface, from a model it has read.
  function renderWeekPage(container, model, opts) {
    if (host) weekPage(host, container, model.day, { model, opts });
    else drawWeek(container, model, opts);
  }

  // What can be read in a week, and how far down the window it is read.
  const PLACES = '.week-header, [data-memory-key], .week-day-head, .week-day-exp, details[open] .week-day-activity-link';
  const READING_LINE = 0.3;

  // One week on the page: what it shows, and what became of each change made
  // to it here. `given` is a week another surface has read and keeps current.
  const weekUrl = (stem, route = 'week') => '/app/home/api/' + route + '/' + encodeURIComponent(stem);

  function weekPage(ctx, container, stem, given, route) {
    const url = weekUrl(stem, route);
    let model = null;
    // Rises with each drawing, so an answer asked for before one is known to
    // be older than what the page shows.
    let drawings = 0;
    let changes = 0;
    const waiting = new Set();
    // Lines whose change was refused, or can't be confirmed, and which way
    // it was meant to go.
    const notes = new Map();

    // The days whose activities are open, and those that were when the owner left.
    let left = given ? null : ctx.place?.open || null;
    function daysOpen() {
      return Array.from(container.querySelectorAll('details[open]')).map(function (days) {
        return days.closest('[data-week-day-entry]')?.getAttribute('data-week-day-entry');
      }).filter(Boolean);
    }

    function rowOf(key) {
      return container.querySelector('[data-memory-key="' + cssEscape(key) + '"]');
    }

    function mark() {
      container.querySelectorAll('[data-memory-key]').forEach(function (row) {
        const key = row.getAttribute('data-memory-key');
        if (waiting.has(key)) row.setAttribute('aria-busy', 'true');
        else row.removeAttribute('aria-busy');
        const text = notes.get(key)?.text || '';
        const old = row.querySelector('.week-row-error');
        if (old && old.textContent === text) return;
        if (old) old.remove();
        if (!text) return;
        const line = document.createElement('p');
        line.className = 'week-row-error';
        line.setAttribute('role', 'alert');
        line.textContent = text;
        const note = notes.get(key);
        if (note?.retry) {
          const retry = document.createElement('button');
          retry.type = 'button';
          retry.className = 'week-undo-btn';
          retry.textContent = window.JournalI18n.render('journal.window.home.visible.text.try.again');
          retry.addEventListener('click', () => change(key, !note.out));
          line.appendChild(retry);
        }
        row.appendChild(line);
      });
    }

    // `pressed` is the line this drawing answers a change of.
    function draw(next, pressed) {
      const active = document.activeElement;
      const within = Boolean(active) && container.contains(active);
      const line = within ? active.closest('[data-memory-key]')?.getAttribute('data-memory-key') : null;
      const href = within && active.tagName === 'A' ? active.getAttribute('href') : null;
      const openDays = left || daysOpen();
      left = null;
      const menu = activeMenu && container.contains(activeMenu.wrapper)
        ? activeMenu.wrapper.closest('[data-memory-key]')?.getAttribute('data-memory-key') : null;
      closeOpenMenu();
      model = next;
      drawings += 1;
      still(function () {
        drawWeek(container, model, given?.opts, change);
        const notice = container.querySelector('.week-left-out-notice');
        if (notice) {
          const retry = document.createElement('button');
          retry.type = 'button';
          retry.className = 'week-undo-btn';
          retry.textContent = window.JournalI18n.render('journal.window.home.visible.text.try.again');
          retry.addEventListener('click', readAgain);
          notice.appendChild(retry);
        }
        notes.forEach(function (note, key) {
          const matches = rowForKey(model, key)?.left_out === note.out;
          if (note.retry ? !matches : matches) notes.delete(key);
        });
        mark();
        container.querySelectorAll('[data-week-day-entry]').forEach(function (day) {
          const days = day.querySelector('details');
          if (days && openDays.includes(day.getAttribute('data-week-day-entry'))) days.setAttribute('open', '');
        });
      }, pressed);
      const wrapper = menu && rowOf(menu)?.querySelector('.week-menu-wrapper');
      if (wrapper) openMenu(wrapper);
      if (!within) return;
      const same = href
        ? Array.from(container.querySelectorAll('a')).find(function (link) { return link.getAttribute('href') === href; })
        : null;
      if (same) same.focus({ preventScroll: true });
      else if (line) focusLine(line);
    }

    // The control a line has now: its menu, or undo.
    function focusLine(key) {
      rowOf(key)?.querySelector('.week-undo-btn, .week-menu-btn')?.focus({ preventScroll: true });
    }

    function failure(error) {
      return window.SurfaceState.error({
        heading: window.JournalI18n.render('journal.window.home.week.load.failed'),
        serverMessage: error?.serverMessage,
        detail: error,
        retry: true
      });
    }

    async function load() {
      container.innerHTML = window.SurfaceState.loading({
        text: window.JournalI18n.render('journal.window.home.visible.text.loading.your.week'), busy: false
      });
      try {
        const next = await ctx.read(url);
        if (ctx.disposed) return;
        draw(next);
        ctx.ready('content');
      } catch (error) {
        if (ctx.disposed) return;
        container.innerHTML = failure(error);
        container.querySelector('.surface-state-retry')?.addEventListener('click', load);
        ctx.ready('error');
      }
    }

    // Reads the week again without taking it away: only an answer that differs
    // is drawn, and never under an open menu or a change still waiting.
    async function readAgain() {
      if (!model) return load();
      const from = drawings;
      try {
        const next = await ctx.read(url, { fresh: true });
        if (ctx.disposed || from !== drawings || activeMenu || waiting.size) return;
        still(() => container.querySelector('.surface-state-refresh-error')?.remove());
        if (JSON.stringify(next) !== JSON.stringify(model)) draw(next);
      } catch (error) {
        if (ctx.disposed || from !== drawings || window.readOutcome(error) === 'transient') return;
        const note = document.createElement('div');
        note.className = 'surface-state-refresh-error';
        note.innerHTML = failure(error);
        note.querySelector('.surface-state-retry')?.addEventListener('click', readAgain);
        still(() => {
          container.querySelector('.surface-state-refresh-error')?.remove();
          container.prepend(note);
        });
      }
    }

    // Where each part of the week stands, by a name it keeps when it is drawn
    // again. Two with one name name neither.
    function places() {
      const found = new Map();
      container.querySelectorAll(PLACES).forEach(function (el) {
        const { top, bottom } = el.getBoundingClientRect();
        if (bottom <= top) return;
        const name = [
          el.closest('[data-week-day-entry]')?.getAttribute('data-week-day-entry'),
          el.getAttribute('data-memory-key') ?? el.getAttribute('href') ?? el.className
        ].join(' ');
        found.set(name, found.has(name) ? null : { name, top, bottom });
      });
      return found;
    }

    // Changes the week or what is above it, and leaves what is being read where
    // it is: the line just pressed while it is in view, or else what stands at
    // the reading line. If that has gone, the nearest above it that is still
    // there stands in. It is measured right before and right after, so the
    // reader's own scroll until then counts, and so does what the browser has
    // already put back by itself. At the very top nothing moves.
    function still(change, pressed) {
      const before = window.scrollY > 0 ? Array.from(places().values()).filter(Boolean) : [];
      change();
      if (!before.length) return;
      const line = window.innerHeight * READING_LINE;
      const off = (place) => Math.max(place.top - line, line - place.bottom, 0);
      const read = (pressed && before.find((place) => (place.name === ' ' + pressed || place.name.endsWith(' ' + pressed)) && place.top >= 0 && place.top < window.innerHeight))
        || before.reduce((nearest, place) => (off(place) < off(nearest) ? place : nearest));
      const after = places();
      const held = before.slice(0, before.indexOf(read) + 1).reverse().find((place) => after.get(place.name));
      const moved = held ? after.get(held.name).top - held.top : 0;
      if (Math.abs(moved) >= 1) window.scrollBy({ top: moved, left: 0, behavior: 'instant' });
    }

    // The journal can save a change and still answer with an error, or not at
    // all. So the page says a line is left out only when an answer or a read
    // shows it, says nothing changed only when the journal refused, and
    // otherwise says it can't tell. It never sends the change again.
    async function change(key, undo) {
      closeOpenMenu();
      if (waiting.has(key)) return;
      const out = !undo;
      const sent = ++changes;
      const subject = 'week ' + key;
      let seen = null;
      notes.delete(key);
      waiting.add(key);
      mark();
      const tell = async function (result) {
        if (ctx.disposed || result.state === 'dropped') return;
        waiting.delete(key);
        const active = document.activeElement;
        const stayed = !active || active === document.body || Boolean(rowOf(key)?.contains(active));
        if (result.state === 'saved') {
          // Another visit can join this key's write from a different week.
          // Its response belongs to the URL that sent it.
          const answer = result.value ? (result.value.url === url ? result.value.model : null) : seen;
          const next = await latest(answer, key, out, sent);
          if (ctx.disposed) return;
          draw(next, key);
          if (result.value?.model?.search_queued === false && rowForKey(model, key)?.left_out === out) {
            notes.set(key, { text: window.JournalI18n.render('journal.window.home.week.search.pending'), out, retry: true });
            mark();
          }
        } else {
          const text = result.state === 'refused'
            ? window.JournalI18n.render(out ? 'journal.window.home.week.leave.out.apply.failed' : 'journal.window.home.week.leave.out.undo.failed')
            : window.SolWrites.unsettledText(result.state);
          if (text) notes.set(key, { text, out });
          mark();
        }
        if (stayed) focusLine(key);
      };
      await tell(await window.SolWrites.settle(ctx, {
        subject,
        intent: out ? 'out' : 'in',
        repeatable: true,
        refused: [400],
        send: async function () {
          const model = await ctx.write(url + '/leave-out', {
            method: 'POST',
            noAuthRedirect: true,
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ key, undo })
          });
          return { url, model };
        },
        check: async function () {
          seen = await ctx.read(url, { fresh: true });
          return seen;
        },
        shown: (next) => rowForKey(next, key)?.left_out === out,
        late: tell
      }));
    }

    // An answer to one change can be older than another change made since. The
    // week read again shows both, unless another was drawn while it was read.
    // Then, or with no answer, only this line is shown as saved.
    async function latest(answer, key, out, sent) {
      if (answer && sent === changes && !waiting.size) return answer;
      const from = drawings;
      const read = await ctx.read(url, { fresh: true }).catch(() => null);
      if (read && from === drawings) return read;
      const next = JSON.parse(JSON.stringify(model));
      const row = rowForKey(next, key);
      if (row) row.left_out = out;
      return next;
    }

    if (given) return draw(given.model);
    ctx.onReturn(readAgain);
    ctx.keep?.({ save: () => ({ returnLabel: model?.title, state: { open: left || daysOpen() } }) });
    load();
  }

  function mount(ctx, stem, route) {
    ctx.on(document, 'click', onDocumentClick);
    ctx.on(document, 'keydown', onDocumentKeydown);
    ctx.onDispose(function () { activeMenu = null; });
    const surface = document.querySelector('[data-pulse-surface]') || document.querySelector('[data-home-root]');
    if (surface) weekPage(ctx, surface, stem, null, route);
  }

  // Document listeners for the open menu. Home's mount uses them, and another
  // surface that renders a week can use the same ones without mounting Home.
  function bindDocument(target, sink) {
    const page = target || document;
    const bind = function (type, fn) {
      if (sink && typeof sink.on === 'function') sink.on(page, type, fn);
      else if (page && typeof page.addEventListener === 'function') page.addEventListener(type, fn);
    };
    bind('click', onDocumentClick);
    bind('keydown', onDocumentKeydown);
    if (sink) host = sink;
    const dispose = function () {
      if (host === sink) host = null;
      if (!sink || typeof sink.on !== 'function') {
        if (page && typeof page.removeEventListener === 'function') {
          page.removeEventListener('click', onDocumentClick);
          page.removeEventListener('keydown', onDocumentKeydown);
        }
      }
      closeOpenMenu();
    };
    if (sink && typeof sink.onDispose === 'function') sink.onDispose(dispose);
    return dispose;
  }

  window.HomeWeek = { mount, bindDocument, needs: (stem, read, route) => read(weekUrl(stem, route)) };
  window.renderWeekPage = renderWeekPage;
  window.renderWeekHtml = renderWeekHtml;
})();
