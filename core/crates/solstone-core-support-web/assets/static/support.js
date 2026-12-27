// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Support on the view contract: this script only registers. The button opens
// the shell's report flow, which is the page's and outlives the view.
(function() {
  function mountSupport(ctx) {
    const button = document.getElementById('make-report');
    if (!button) throw new Error('support has no report button');
    const failure = document.getElementById('report-load-error');
    const openReport = () => {
      const report = window.convey?.reportError;
      if (typeof report !== 'function') return false;
      report({ source: 'support-page' });
      return true;
    };
    // The flow is in the shell's second file, which can still be on its way.
    // The press waits for it, and counts once. A file that didn't come is asked
    // for again by the next press.
    ctx.on(button, 'click', async () => {
      if (button.getAttribute('aria-busy') === 'true' || window.solDashboardLock?.left) return;
      failure.hidden = true;
      if (openReport()) return;
      button.setAttribute('aria-busy', 'true');
      // Expire only this press. The shared script may still finish for a retry.
      let timer;
      let loaded;
      try {
        loaded = await Promise.race([
          window.loadShellRest?.(),
          new Promise(resolve => { timer = setTimeout(resolve, 15000, false); })
        ]);
      } finally {
        clearTimeout(timer);
        button.removeAttribute('aria-busy');
      }
      if (ctx.signal.aborted || window.solDashboardLock?.left) return;
      if (!loaded || !openReport()) failure.hidden = false;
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
