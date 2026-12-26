// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Support on the view contract: this script only registers. The button opens
// the shell's report flow, which is the page's and outlives the view.
(function() {
  function mountSupport(ctx) {
    const button = document.getElementById('make-report');
    if (!button) throw new Error('support has no report button');
    ctx.on(button, 'click', () => {
      const report = window.convey?.reportError;
      if (typeof report === 'function') {
        report({ source: 'support-page' });
      }
    });
    const i18n = window.JournalI18n;
    const actions = button.parentElement;
    if (i18n && i18n.locale && i18n.locale !== 'en-US' && actions && actions.parentElement
        && !actions.parentElement.querySelector('[data-portal-english-notice]')) {
      const note = document.createElement('p');
      note.setAttribute('data-portal-english-notice', '');
      note.style.marginTop = '0.75rem';
      note.style.fontSize = '0.86rem';
      note.style.color = 'var(--ink-faint)';
      note.textContent = i18n.render('journal.window.chrome.portal.english.notice');
      actions.parentElement.appendChild(note);
    }
    ctx.keep({});
    ctx.ready('content');
  }

  window.SolViews.register('support', { needs: async () => {}, mount: mountSupport });
})();
