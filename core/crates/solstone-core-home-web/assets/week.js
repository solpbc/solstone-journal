// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function () {
  // The week page is part of home. Home's mount hands it its context, and
  // what the page adds goes with home.
  let reportHomeReady = function () {};
  let weekCtx = null;

  function read(url, init) {
    return weekCtx ? weekCtx.fetch(url, init) : fetch(url, init);
  }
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
      .toLocaleString(window.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' })
      .toLowerCase();
  }

  function isoTimeRange(startedAt, endedAt) {
    const startMatch = /T(\d{2}:\d{2})/.exec(String(startedAt || ''));
    const endMatch = /T(\d{2}:\d{2})/.exec(String(endedAt || ''));
    const start = startMatch ? clockLabel(startMatch[1]) : '';
    const end = endMatch ? clockLabel(endMatch[1]) : '';
    if (start && end && start !== end) return start + ' - ' + end;
    return start || end || '';
  }

  function renderWeekDaysHtml(weekDays) {
    if (!Array.isArray(weekDays) || !weekDays.length) return '';
    const populated = weekDays.filter(function (day) {
      return (Array.isArray(day.experiences) && day.experiences.length)
        || (Array.isArray(day.activities) && day.activities.length);
    });
    if (!populated.length) return '';
    let html = '<section class="week-days-section" data-week-days>';
    html += `<h2 class="week-days-heading">${window.JournalI18n.renderHtml('journal.window.home.week.days.heading')}</h2>`;
    populated.forEach(function (day) {
      const exps = Array.isArray(day.experiences) ? day.experiences : [];
      const acts = Array.isArray(day.activities) ? day.activities : [];
      html += '<div class="week-day-block" data-week-day-entry="' + esc(day.day) + '">';
      html += '<div class="week-day-head">';
      html += '<h3 class="week-day-label">' + esc(day.day_label) + '</h3>';
      if (day.activities_href) {
        html += '<a class="week-day-open" href="' + esc(day.activities_href) + '">'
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
          const metaParts = [exp.facet_title || exp.primary_facet || '', timeRange].filter(Boolean);
          html += '<a class="week-day-exp" href="' + esc(exp.href || ('/app/experiences/' + day.day)) + '">';
          html += '<div class="week-day-exp-meta">' + dot + '<span>' + esc(metaParts.join(' · ')) + '</span></div>';
          html += '<div class="week-day-exp-title">' + esc(exp.title || '') + '</div>';
          if (exp.summary) {
            html += '<p class="week-day-exp-summary">' + esc(exp.summary) + '</p>';
          }
          html += '</a>';
        });
        html += '</div>';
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
          html += '<a class="week-day-activity-link" href="' + esc(act.href || day.activities_href || '/app/activities/') + '">';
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
          html += '<div class="week-row week-row--left-out" data-memory-key="' + esc(row.key) + '">';
          html += `<span class="week-left-out-text">${window.JournalI18n.renderHtml('journal.window.home.visible.text.left.out.of.this.week')} </span>`;
          html += '<button type="button" class="week-undo-btn" data-action="undo" data-key="' + esc(row.key) + `">${window.JournalI18n.renderHtml('journal.window.home.action.undo')}</button>`;
          html += '</div>';
        } else {
          html += '<div class="week-row" data-memory-key="' + esc(row.key) + '">';
          html += '<div class="week-row-header">';
          html += '<div class="week-row-actions">';
          html += '<div class="week-menu-wrapper">';
          html += '<button type="button" class="week-menu-btn" aria-expanded="false" aria-label="' + window.JournalI18n.renderHtml('journal.window.home.week.menu.accessible.name', [['day', String(day.day_label)]]) + '">···</button>';
          html += '<div class="week-menu-dropdown" hidden style="display:none;">';
          html += '<button type="button" class="week-menu-item week-leave-out-btn" data-action="leave-out" data-key="' + esc(row.key) + `"><span class="week-menu-item-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.leave.out.of.this.week')}</span><span class="week-menu-hint">` + esc(said.leave_out_hint) + '</span></button>';
          html += '<a class="week-menu-item" href="' + esc(row.href) + `"><span class="week-menu-item-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.this.isn.t.right')}</span><span class="week-menu-hint">${window.JournalI18n.renderHtml('journal.window.home.visible.text.opens.where.it.came.from.so')}</span></a>`;
          html += '</div>';
          html += '</div>';
          html += '</div>';
          html += '</div>';
          html += '<p class="week-said-quote">"' + esc(row.quote) + '"</p>';
          html += '<a class="week-said-link" href="' + esc(row.href) + '">' + esc(row.link_label) + '</a>';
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
    // bar already carries "open in today".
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
    const titleTag = opts && opts.embedded ? 'h2' : 'h1';
    html += '<div class="week-header">';
    html += '<' + titleTag + ' class="week-title">' + esc(model.title) + '</' + titleTag + '>';
    if (model.intro !== null) {
      html += '<p class="week-intro">' + esc(model.intro) + '</p>';
    }
    html += '</div>';

    // Grid (omitted on factual historical weeks that carry no reflection day states)
    if (Array.isArray(model.cells) && model.cells.length > 0) {
      html += `<div class="week-grid" role="group" aria-label="${window.JournalI18n.renderHtml('journal.window.home.accessible.name.days.of.the.week')}">`;
      model.cells.forEach(function (c) {
        html += '<div class="week-cell ' + esc(c.state) + '" role="img" aria-label="' + esc(c.accessible_name) + '">';
        html += '<span class="week-cell-weekday">' + esc(c.weekday) + '</span>';
        html += '<span class="week-cell-day">' + esc(c.day_number) + '</span>';
        html += '<span class="week-cell-mark ' + esc(c.state) + `" aria-hidden="true"></span>`;
        html += '</div>';
      });
      html += '</div>';
    }

    // Legend
    if (model.legend && model.legend.length > 0) {
      html += '<div class="week-legend">';
      model.legend.forEach(function (l) {
        html += '<div class="week-legend-item">';
        html += '<span class="week-cell-mark ' + esc(l.state) + `" aria-hidden="true"></span>`;
        html += '<span>' + esc(l.label) + '</span>';
        html += '</div>';
      });
      html += '</div>';
    }

    // From-line
    if (model.from_line) {
      html += '<p class="week-from-line">' + esc(model.from_line) + '</p>';
    }

    // Notice
    if (model.left_out_notice) {
      html += '<p class="week-left-out-notice">' + esc(model.left_out_notice) + '</p>';
    }

    // Rows
    html += '<div class="week-rows">';
    (model.rows || []).forEach(function (r) {
      if (r.left_out) {
        html += '<div class="week-row week-row--left-out" data-memory-key="' + esc(r.key) + '">';
        html += `<span class="week-left-out-text">${window.JournalI18n.renderHtml('journal.window.home.visible.text.left.out.of.this.week')} </span>`;
        html += '<button type="button" class="week-undo-btn" data-action="undo" data-key="' + esc(r.key) + `">${window.JournalI18n.renderHtml('journal.window.home.action.undo')}</button>`;
        html += '</div>';
      } else {
        html += '<div class="week-row" data-memory-key="' + esc(r.key) + '">';
        html += '<div class="week-row-header">';
        html += '<span class="week-row-day">' + esc(r.day_label) + '</span>';
        html += '<div class="week-row-actions">';
        html += '<div class="week-menu-wrapper">';
        html += '<button type="button" class="week-menu-btn" aria-expanded="false" aria-label="' + window.JournalI18n.renderHtml('journal.window.home.week.menu.accessible.name', [['day', String(r.day_label)]]) + '">···</button>';
        html += '<div class="week-menu-dropdown" hidden style="display:none;">';
        if (r.key) {
          html += '<button type="button" class="week-menu-item week-leave-out-btn" data-action="leave-out" data-key="' + esc(r.key) + `"><span class="week-menu-item-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.leave.out.of.this.week')}</span><span class="week-menu-hint">${window.JournalI18n.renderHtml('journal.window.home.visible.text.only.this.week.changes.the.memory')}</span></button>`;
        }
        html += '<a class="week-menu-item" href="' + esc(r.menu_href) + `"><span class="week-menu-item-label">${window.JournalI18n.renderHtml('journal.window.home.visible.text.this.isn.t.right')}</span><span class="week-menu-hint">${window.JournalI18n.renderHtml('journal.window.home.visible.text.opens.where.it.came.from.so')}</span></a>`;
        html += '</div>';
        html += '</div>'; // week-menu-wrapper
        html += '</div>'; // week-row-actions
        html += '</div>'; // week-row-header
        html += '<div class="week-row-text">' + markdown(r.text) + '</div>';
        if (r.peek_caption) {
          html += '<div class="week-row-peek"><a href="' + esc(r.peek_href) + '">' + esc(r.peek_caption) + ' · ' + esc(r.peek_label) + '</a></div>';
        } else if (r.peek_href && r.peek_label) {
          html += '<div class="week-row-peek"><a href="' + esc(r.peek_href) + '">' + esc(r.peek_label) + '</a></div>';
        }
        html += '</div>'; // week-row
      }
    });
    html += '</div>'; // week-rows

    html += renderWeekDaysHtml(model.week_days);

    html += renderSaidHtml(model.said);

    html += '<p class="week-end-line">' + esc(model.end_line || window.JournalI18n.render('journal.window.home.week.end')) + '</p>';

    if (model.prev_href) {
      html += '<p class="week-prev-repeat"><a href="' + esc(model.prev_href) + '">' + esc(model.prev_label) + '</a></p>';
    }

    html += '</div>';
    return html;
  }

  function wireWeekEvents(container, model, opts) {
    const day = model.day;

    // Menu toggle
    container.querySelectorAll('.week-menu-wrapper').forEach(function (wrapper) {
      const btn = wrapper.querySelector('.week-menu-btn');
      const dropdown = wrapper.querySelector('.week-menu-dropdown');
      if (!btn || !dropdown) return;

      btn.addEventListener('click', function (e) {
        e.stopPropagation();
        const isOpen = btn.getAttribute('aria-expanded') === 'true';
        closeOpenMenu();
        if (!isOpen) {
          btn.setAttribute('aria-expanded', 'true');
          dropdown.hidden = false;
          dropdown.style.display = 'block';
          activeMenu = { btn, dropdown, wrapper };
        }
      });
    });

    // Leave-out and undo buttons
    function sendLeaveOut(key, undo, triggerBtn) {
      closeOpenMenu();
      const escapedKey = cssEscape(key);
      const row = container.querySelector('[data-memory-key="' + escapedKey + '"]');
      if (row) {
        const existingErr = row.querySelector('.week-row-error');
        if (existingErr) existingErr.remove();
      }

      fetch('/app/home/api/week/' + encodeURIComponent(day) + '/leave-out', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json'
        },
        body: JSON.stringify({ key: key, undo: undo })
      })
        .then(function (res) {
          if (!res.ok) {
            return res.json().then(function (data) {
              throw new Error(data.error || (undo ? window.JournalI18n.render('journal.window.home.window.explanation.couldn.t.bring.this.back.nothing') : window.JournalI18n.render('journal.window.home.window.explanation.couldn.t.leave.this.out.nothing')));
            }).catch(function (err) {
              throw new Error(err.message || (undo ? window.JournalI18n.render('journal.window.home.window.explanation.couldn.t.bring.this.back.nothing') : window.JournalI18n.render('journal.window.home.window.explanation.couldn.t.leave.this.out.nothing')));
            });
          }
          return res.json();
        })
        .then(function (newModel) {
          renderWeekPage(container, newModel, opts);
          if (undo) {
            const restoredRow = container.querySelector('[data-memory-key="' + escapedKey + '"]');
            const menuBtn = restoredRow ? restoredRow.querySelector('.week-menu-btn') : null;
            if (menuBtn) menuBtn.focus();
          } else {
            const undoBtn = container.querySelector('[data-action="undo"][data-key="' + escapedKey + '"]');
            if (undoBtn) undoBtn.focus();
          }
        })
        .catch(function (_postErr) {
          // POST failed: re-fetch to see if disk state changed
          read('/app/home/api/week/' + encodeURIComponent(day))
            .then(function (res) {
              if (!res.ok) {
                throw new Error(window.JournalI18n.render('journal.window.home.week.load.failed'));
              }
              return res.json();
            })
            .then(function (freshModel) {
              const matchingRow = rowForKey(freshModel, key);
              const expectedLeftOut = !undo;
              if (matchingRow && matchingRow.left_out === expectedLeftOut) {
                // State changed on disk despite error response
                renderWeekPage(container, freshModel, opts);
                if (undo) {
                  const restoredRow = container.querySelector('[data-memory-key="' + escapedKey + '"]');
                  const menuBtn = restoredRow ? restoredRow.querySelector('.week-menu-btn') : null;
                  if (menuBtn) menuBtn.focus();
                } else {
                  const undoBtn = container.querySelector('[data-action="undo"][data-key="' + escapedKey + '"]');
                  if (undoBtn) undoBtn.focus();
                }
              } else {
                // State did not change: show inline row error
                const targetRow = container.querySelector('[data-memory-key="' + escapedKey + '"]');
                if (targetRow) {
                  const errP = document.createElement('p');
                  errP.className = 'week-row-error';
                  errP.setAttribute('role', 'alert');
                  errP.textContent = undo ? window.JournalI18n.render('journal.window.home.week.leave.out.undo.failed') : window.JournalI18n.render('journal.window.home.week.leave.out.apply.failed');
                  targetRow.appendChild(errP);
                }
                if (triggerBtn) triggerBtn.focus();
              }
            })
            .catch(function () {
              container.innerHTML = '<div class="surface-state surface-state--error" role="alert">'
                + `<h2 class="surface-state-heading">${window.JournalI18n.renderHtml('journal.window.home.week.load.failed')}</h2>`
                + '</div>';
            });
        });
    }

    container.querySelectorAll('[data-action="leave-out"]').forEach(function (btn) {
      btn.addEventListener('click', function (e) {
        e.preventDefault();
        const key = btn.getAttribute('data-key');
        if (key) sendLeaveOut(key, false, btn);
      });
    });

    container.querySelectorAll('[data-action="undo"]').forEach(function (btn) {
      btn.addEventListener('click', function (e) {
        e.preventDefault();
        const key = btn.getAttribute('data-key');
        if (key) sendLeaveOut(key, true, btn);
      });
    });
  }

  function renderWeekPage(container, model, opts) {
    container.innerHTML = renderWeekHtml(model, opts);
    wireWeekEvents(container, model, opts);
  }

  function initWeek(stem) {
    const surface = document.querySelector('[data-pulse-surface]') || document.querySelector('[data-home-root]');
    if (!surface) return;
    surface.innerHTML = '<div class="surface-state surface-state--loading" role="status">'
      + '<div class="surface-state-spinner" aria-hidden="true"></div>'
      + `<span class="surface-state-text">${window.JournalI18n.renderHtml('journal.window.home.visible.text.loading.your.week')}</span>`
      + `<span class="surface-state-still" data-role="still-working" aria-hidden="true">${window.JournalI18n.renderHtml('journal.window.chrome.still.working')}</span>`
      + '</div>';
    read('/app/home/api/week/' + encodeURIComponent(stem))
      .then(function (res) {
        if (!res.ok) {
          throw new Error(window.JournalI18n.render('journal.window.home.week.load.failed'));
        }
        return res.json();
      })
      .then(function (model) {
        renderWeekPage(surface, model);
        reportHomeReady('content');
      })
      .catch(function () {
        surface.innerHTML = '<div class="surface-state surface-state--error" role="alert">'
          + `<h2 class="surface-state-heading">${window.JournalI18n.renderHtml('journal.window.home.week.load.failed')}</h2>`
          + '</div>';
        reportHomeReady('error');
      });
  }

  function mount(ctx, stem) {
    weekCtx = ctx;
    reportHomeReady = ctx.ready;
    ctx.on(document, 'click', onDocumentClick);
    ctx.on(document, 'keydown', onDocumentKeydown);
    ctx.onDispose(function () {
      activeMenu = null;
      if (weekCtx === ctx) {
        weekCtx = null;
        reportHomeReady = function () {};
      }
    });
    initWeek(stem);
  }

  // Document listeners for the open menu. Home's mount uses them, and another
  // surface that renders a week can use the same ones without mounting Home.
  function bindDocument(target, sink) {
    const host = target || document;
    const bind = function (type, fn) {
      if (sink && typeof sink.on === 'function') sink.on(host, type, fn);
      else if (host && typeof host.addEventListener === 'function') host.addEventListener(type, fn);
    };
    bind('click', onDocumentClick);
    bind('keydown', onDocumentKeydown);
    const dispose = function () {
      if (!sink || typeof sink.on !== 'function') {
        if (host && typeof host.removeEventListener === 'function') {
          host.removeEventListener('click', onDocumentClick);
          host.removeEventListener('keydown', onDocumentKeydown);
        }
      }
      closeOpenMenu();
    };
    if (sink && typeof sink.onDispose === 'function') sink.onDispose(dispose);
    return dispose;
  }

  window.HomeWeek = { mount, bindDocument };
  window.initWeek = initWeek;
  window.renderWeekPage = renderWeekPage;
  window.renderWeekHtml = renderWeekHtml;
})();
