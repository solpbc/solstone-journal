// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function() {
  const SUPPORT_URL = 'https://support.solstone.app/';
  const RECENT_LINE_LIMIT = 5;
  const RECENT_CHARACTER_LIMIT = 4000;

  window.convey = window.convey || {};

  let currentModal = null;
  let keydownHandler = null;
  // The view that was on the page as the review opened.
  let openedOn = null;

  // What the owner has changed in a review they closed without cancelling it, by the
  // problem it is about. An emptied one counts. In this page's memory only: it goes with
  // cancel and with the journal. Not with the handoff, since whether the owner then sent
  // it on the support website isn't known here.
  const edits = new Map();

  // Closing gives focus back: the modal layer returns it to a dialog under
  // the review, or to what had focus before it opened, and if neither is
  // left it goes to the workspace rather than the page. A close made by a
  // back leaves focus to the move.
  function settleFocus(restore) {
    const layer = window.ConveyModalLayer;
    if (layer && typeof layer.reconcile === 'function') layer.reconcile({ restore });
    const focused = document.activeElement;
    if (!focused || focused === document.body || !focused.isConnected) {
      document.getElementById('main-content')?.focus();
    }
  }

  function removeModal() {
    if (keydownHandler) {
      document.removeEventListener('keydown', keydownHandler, true);
      keydownHandler = null;
    }
    const closing = currentModal;
    currentModal?.remove();
    currentModal = null;
    return Boolean(closing);
  }

  function closeModal(restore = true) {
    if (removeModal()) settleFocus(restore);
  }

  // A back with the review open closes it, as a view's dialog closes on one
  // (modal_layer.js says when). So does another view, which it isn't about.
  window.addEventListener('sol-dashboard-back', () => closeModal(false));
  const viewOnPage = () => window.location.pathname.split('/')[2] || '';
  document.addEventListener('workspace:mounted', () => { if (viewOnPage() !== openedOn) closeModal(false); });

  // Nothing written here goes along to another journal.
  window.addEventListener('sol-dashboard-journal-left', () => {
    edits.clear();
    const recent = currentModal?.querySelector('#report-error-recent');
    if (recent) recent.value = '';
    removeModal();
  });

  function currentAppAndRoute(context) {
    const path = window.solPathContext?.() || {};
    return {
      app: String(context.app || path.appName || 'journal'),
      route: String(context.route || window.location.pathname),
    };
  }

  function recentErrorLines(context) {
    const lines = (Array.isArray(context.consoleEntries) ? context.consoleEntries : [])
      .map(entry => String(entry?.detail?.message || '').trim())
      .filter(Boolean)
      .slice(-RECENT_LINE_LIMIT);
    if (lines.length === 0 && context.apiError?.message) {
      lines.push(String(context.apiError.message).trim());
    }
    if (lines.length === 0 && context.heading) {
      lines.push(String(context.heading).trim());
    }
    return lines.join('\n').slice(0, RECENT_CHARACTER_LIMIT);
  }

  // Without its versions a report is still worth sending.
  async function versions() {
    try {
      return await fixedContext();
    } catch (error) {
      window.logError?.(error, { context: 'local support report context' });
      return { version: '', os: '', osVersion: '', about: '' };
    }
  }

  async function fixedContext() {
    const response = await fetch('/app/support/api/context', {
      headers: { Accept: 'application/json' },
      cache: 'no-store',
    });
    if (!response.ok) throw new Error('local support context unavailable');
    const value = await response.json();
    return {
      version: String(value.version || ''),
      os: String(value.os || ''),
      osVersion: String(value.os_version || ''),
      about: String(value.about || ''),
    };
  }

  function row(label, value) {
    const wrapper = document.createElement('div');
    const term = document.createElement('dt');
    const detail = document.createElement('dd');
    term.textContent = label;
    detail.textContent = value || '—';
    wrapper.append(term, detail);
    return wrapper;
  }

  function destination(fields, recent) {
    const fragment = new URLSearchParams();
    fragment.set('report', 'v1');
    // The support website takes nothing without an app, and shows it in the form.
    fragment.set('app', fields.app);
    fragment.set('version', fields.version);
    fragment.set('os', fields.os);
    fragment.set('os_version', fields.osVersion);
    if (fields.about) fragment.set('about', fields.about);
    if (!fields.fromSupport) fragment.set('route', fields.route);
    if (fields.errorCode) fragment.set('error_code', fields.errorCode);
    if (recent) fragment.set('recent', recent);
    return `${SUPPORT_URL}#${fragment.toString()}`;
  }

  // The review is there with the press, and what it is about is settled then: only its
  // versions are filled in as they arrive.
  function openModal(context) {
    removeModal();
    const fields = {
      version: '', os: '', osVersion: '', about: '',
      ...currentAppAndRoute(context),
      errorCode: String(context.apiError?.reasonCode || context.apiError?.status || ''),
    };
    // Someone who came to support for help isn't reporting the support view.
    fields.fromSupport = fields.app === 'support';

    const modal = document.createElement('div');
    modal.className = 'modal report-error-modal';
    modal.style.display = 'block';
    modal.setAttribute('role', 'dialog');
    modal.setAttribute('aria-modal', 'true');
    modal.setAttribute('aria-labelledby', 'report-error-title');

    const content = document.createElement('div');
    content.className = 'modal-content';
    modal.appendChild(content);

    const title = document.createElement('h2');
    title.id = 'report-error-title';
    title.textContent = window.CONVEY_COPY.REPORT_TITLE;
    content.appendChild(title);

    const note = document.createElement('p');
    note.textContent = window.CONVEY_COPY.REPORT_PRIVACY_NOTE;
    content.appendChild(note);

    const review = document.createElement('dl');
    review.className = 'report-error-review';
    const yours = row(window.JournalI18n.render('journal.window.shared.report.error.status.text.your.versions'), '');
    review.append(yours);
    if (!fields.fromSupport) {
      review.append(
        row(window.CONVEY_COPY.REPORT_APP_LABEL, fields.app),
        row(window.CONVEY_COPY.REPORT_ROUTE_LABEL, fields.route)
      );
    }
    if (fields.errorCode) {
      review.append(row(window.CONVEY_COPY.REPORT_ERROR_CODE_LABEL, fields.errorCode));
    }
    content.appendChild(review);

    const recentLabel = document.createElement('label');
    recentLabel.setAttribute('for', 'report-error-recent');
    recentLabel.textContent = window.CONVEY_COPY.REPORT_RECENT_LABEL;
    const recent = document.createElement('textarea');
    recent.id = 'report-error-recent';
    recent.className = 'report-error-detail';
    recent.maxLength = RECENT_CHARACTER_LIMIT;
    const lines = recentErrorLines(context);
    const problem = JSON.stringify([fields.app, fields.route, fields.errorCode, lines]);
    recent.value = edits.get(problem) ?? lines;
    // With nothing to show, say so rather than open an empty box.
    const noRecent = document.createElement('p');
    noRecent.className = 'report-error-none';
    noRecent.textContent = window.JournalI18n.render('journal.window.health.visible.text.no.recent.errors.variant2');
    const hasRecent = Boolean(lines.trim());
    if (hasRecent) content.append(recentLabel, recent);
    else content.appendChild(noRecent);

    const actions = document.createElement('div');
    actions.className = 'report-error-actions';
    const cancel = document.createElement('button');
    cancel.type = 'button';
    cancel.setAttribute('data-report-cancel', '');
    cancel.textContent = window.CONVEY_COPY.REPORT_ACTION_CANCEL;
    // A button, so that no link on the page has the words in its address. They leave
    // with this press and no other.
    const send = document.createElement('button');
    send.type = 'button';
    send.className = 'report-error-send';
    send.setAttribute('data-report-send', '');
    send.textContent = window.CONVEY_COPY.REPORT_ACTION_SEND;
    actions.append(cancel, send);
    content.appendChild(actions);

    cancel.addEventListener('click', () => {
      edits.delete(problem);
      closeModal();
    });
    send.addEventListener('click', () => {
      window.solstoneOutside?.openDelayed(destination(fields, recent.value.trim()), 'noopener,noreferrer');
    });
    recent.addEventListener('input', () => { edits.set(problem, recent.value); });
    modal.addEventListener('click', event => {
      if (event.target === modal) closeModal();
    });
    // One Escape closes one dialog: only the active top dialog responds.
    keydownHandler = event => {
      if (event.key !== 'Escape') return;
      if (!modal.hasAttribute('data-convey-active-dialog') && document.querySelector('[data-convey-active-dialog]')) {
        return;
      }
      event.preventDefault();
      event.stopImmediatePropagation();
      closeModal();
    };
    document.addEventListener('keydown', keydownHandler, true);
    document.body.appendChild(modal);
    currentModal = modal;
    openedOn = viewOnPage();
    if (hasRecent) recent.focus();
    else send.focus();

    versions().then(platform => {
      Object.assign(fields, platform);
      yours.querySelector('dd').textContent = fields.about
        || (fields.version && window.JournalI18n.render('journal.window.shared.report.error.journal.version', [['version', fields.version]]))
        || '—';
    });
  }

  window.convey.reportError = function(context) {
    try {
      openModal(context || {});
    } catch (error) {
      window.logError?.(error, { context: 'local support report context' });
    }
  };
})();
