// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

/**
 * App System JavaScript
 * Shared shell UI behavior.
 */


function copyToClipboard(text) {
  if (navigator.clipboard && navigator.clipboard.writeText) {
    return navigator.clipboard.writeText(text);
  }
  const textarea = document.createElement('textarea');
  textarea.value = text;
  textarea.style.position = 'fixed';
  textarea.style.opacity = '0';
  document.body.appendChild(textarea);
  textarea.select();
  try {
    return document.execCommand('copy') ? Promise.resolve() : Promise.reject(new Error('clipboard unavailable'));
  } catch (error) {
    return Promise.reject(error);
  } finally {
    document.body.removeChild(textarea);
  }
}

window.convey = window.convey || {};
window.convey.copyToClipboard = copyToClipboard;

const REPORT_KEY_CAP = 100;
const reportContexts = new Map();
let reportKeyCounter = 0;

function reportingEnabled() {
  return !(window.CONVEY_SETTINGS && window.CONVEY_SETTINGS.reportingEnabled === false);
}

function currentReportLocation() {
  const path = window.solPathContext?.() || {};
  return {
    app: path.appName || 'journal',
    route: window.location.pathname
  };
}

function captureReportContext({ heading, apiError, customDetail }) {
  const key = `rk-${reportKeyCounter}`;
  reportKeyCounter += 1;
  if (reportContexts.size >= REPORT_KEY_CAP) {
    reportContexts.delete(reportContexts.keys().next().value);
  }
  const location = currentReportLocation();
  reportContexts.set(key, {
    heading,
    apiError: apiError || null,
    customDetail: customDetail || '',
    app: location.app,
    route: location.route
  });
  return key;
}

/**
 * Shared loading / empty / error surface-state renderer.
 * Examples: SurfaceState.loading({ text: 'Loading…' }), SurfaceState.empty({ icon: window.ConveyIcons.svg('search'), heading: 'No results' }), SurfaceState.error({ heading: 'Request failed', retry: true }).
 * Load order: call only after DOMContentLoaded or from later event/callback code.
 */
window.SurfaceState = (() => {
  // A wait past ten seconds says it is still working. The line is in place
  // from the start and shown by the stylesheet at ten seconds; until then it
  // is hidden from assistive technology as well as from sight.
  const STILL_WORKING_HTML = `<span class="surface-state-still" data-role="still-working">${window.JournalI18n.renderHtml('journal.window.shared.app.visible.text.still.working')}</span>`;
  const STILL_WORKING_QUIET_HTML = `<span class="surface-state-still" data-role="still-working" aria-hidden="true">${window.JournalI18n.renderHtml('journal.window.shared.app.visible.text.still.working')}</span>`;
  const HEADING_LEVELS = new Set(['h1', 'h2', 'h3', 'h4', 'h5', 'h6']);
  const ERROR_ICON = window.ConveyIcons.svg('triangle-alert');
  // X-19 turned the em-dash that used to introduce this tail into a period or
  // a comma, per surface. The class accepts every separator the copy sweep can
  // leave behind, so a first-paint error never leaks refresh-only language.
  const STRIP_LAST_KNOWN = /\s*[—.,:-]\s*showing last known state\.?\s*$/i;
  // The browser's own wording for a dropped connection ("Load failed"), a
  // timeout, an abort or an unreadable body is not something to show an owner.
  const BROWSER_ERROR_NAMES = new Set(['TypeError', 'AbortError', 'TimeoutError', 'NetworkError', 'SyntaxError']);

  function escapeHtml(value) {
    return window.AppServices.escapeHtml(value);
  }

  function normalizeHeadingLevel(level) {
    return HEADING_LEVELS.has(level) ? level : 'h2';
  }

  function hasValue(value) {
    return value !== undefined && value !== null && value !== '';
  }

  function formatDetailTimestamp(timestamp) {
    if (!hasValue(timestamp)) {
      return '';
    }
    const date = new Date(timestamp);
    if (Number.isNaN(date.getTime())) {
      return '';
    }
    if (window.JournalClock) {
      return window.JournalClock.formatInstant(date);
    }
    return date.toLocaleString(window.JournalI18n?.formatLocale);
  }

  function renderErrorActions({ retry, retryLabel, secondary, reportable, heading, apiError }) {
    const parts = [];
    if (retry) {
      parts.push(`<button type="button" class="surface-state-retry">${escapeHtml(retryLabel)}</button>`);
    }
    if (secondary && hasValue(secondary.label)) {
      if (hasValue(secondary.href)) {
        parts.push(`<a class="surface-state-secondary" href="${escapeHtml(secondary.href)}">${escapeHtml(secondary.label)}</a>`);
      } else {
        parts.push(`<button type="button" class="surface-state-secondary">${escapeHtml(secondary.label)}</button>`);
      }
    }
    if (reportable && reportingEnabled()) {
      const reportKey = captureReportContext({ heading, apiError, customDetail: '' });
      const label = window.CONVEY_COPY.REPORT_BUTTON_LABEL;
      parts.push(`<button type="button" class="surface-state-report" data-report-key="${escapeHtml(reportKey)}">${escapeHtml(label)}</button>`);
    }
    return parts.length ? `<div class="surface-state-action-row">${parts.join('')}</div>` : '';
  }

  function renderErrorDetail(detail, serverMessage) {
    if (!detail) {
      return '';
    }

    const lines = [];
    if (hasValue(detail.status) && hasValue(detail.statusText) && hasValue(detail.url)) {
      lines.push(`<div>HTTP ${escapeHtml(detail.status)} ${escapeHtml(detail.statusText)} · ${escapeHtml(detail.url)}</div>`);
    }

    if (detail.name === 'TimeoutError' && Number.isFinite(detail.boundMs) && detail.boundMs > 0
        && (detail.deadline === 'first-byte' || detail.deadline === 'stall')) {
      const id = detail.deadline === 'stall'
        ? 'journal.window.shared.app.timeout.stalled'
        : 'journal.window.shared.app.timeout.waiting';
      lines.push(`<div>${window.JournalI18n.renderHtml(id, [['seconds', String(detail.boundMs / 1000)]])}</div>`);
    }

    const reason = hasValue(detail.rawDetail)
      ? detail.rawDetail
      : (hasValue(detail.serverMessage) ? detail.serverMessage : serverMessage);
    if (hasValue(reason)) {
      lines.push(`<div>${window.JournalI18n.renderHtml('journal.window.shared.app.visible.text.server.reason')} ${escapeHtml(reason)}</div>`);
    }

    const timestamp = formatDetailTimestamp(detail.timestamp);
    if (timestamp) {
      lines.push(`<div>${window.JournalI18n.renderHtml('journal.window.shared.app.visible.text.time')} ${escapeHtml(timestamp)}</div>`);
    }

    if (hasValue(detail.correlationId)) {
      const correlationId = String(detail.correlationId);
      lines.push(
        `<div>${window.JournalI18n.renderHtml('journal.window.shared.app.visible.text.reference')} <button type="button" class="surface-state-copy-reference" data-copy-value="${escapeHtml(correlationId)}">`
        + `${escapeHtml(correlationId)} <span class="surface-state-copy-affordance">${window.JournalI18n.renderHtml('journal.window.shared.app.visible.text.click.to.copy')}</span>`
        + `</button></div>`
      );
    }

    if (hasValue(detail.reasonCode)) {
      lines.push(`<div>${window.JournalI18n.renderHtml('journal.window.shared.app.visible.text.reason.code')} ${escapeHtml(detail.reasonCode)}</div>`);
    }

    if (!lines.length) {
      return '';
    }
    return `<details class="surface-state-detail"><summary>${window.JournalI18n.renderHtml('journal.window.shared.app.disclosure.label.show.details')}</summary>${lines.join('')}</details>`;
  }

  document.addEventListener('click', event => {
    const target = event.target instanceof Element ? event.target : null;
    const trigger = target ? target.closest('.surface-state-copy-reference') : null;
    if (!trigger) {
      return;
    }
    const value = trigger.getAttribute('data-copy-value') || '';
    if (!value) {
      return;
    }
    copyToClipboard(value).then(() => {
      const affordance = trigger.querySelector('.surface-state-copy-affordance');
      if (affordance) {
        affordance.textContent = window.JournalI18n.render('journal.window.shared.app.visible.text.copied');
      }
    }).catch(error => {
      if (window.logError) {
        window.logError(error, { context: 'surface-state copy reference failed' });
      }
    });
  });

  document.addEventListener('click', event => {
    const target = event.target instanceof Element ? event.target : null;
    const trigger = target ? target.closest('.surface-state-report') : null;
    if (!trigger) {
      return;
    }
    const key = trigger.getAttribute('data-report-key') || '';
    const context = reportContexts.get(key) || {
      heading: window.CONVEY_COPY.REPORT_DEFAULT_SUBJECT,
      apiError: null,
      customDetail: ''
    };
    if (window.convey && typeof window.convey.reportError === 'function') {
      window.convey.reportError({
        source: 'auto',
        heading: context.heading,
        apiError: context.apiError,
        customDetail: context.customDetail,
        app: context.app,
        route: context.route
      });
    } else if (window.logError) {
      window.logError(new Error('report-error handler unavailable'), { context: 'surface-state report failed' });
    }
  });

  function render(kind, {
    icon = '',
    heading = '',
    desc = '',
    action = '',
    headingLevel = 'h2',
    role = ''
  } = {}) {
    const tag = normalizeHeadingLevel(headingLevel);
    const roleAttr = role ? ` role="${role}"` : '';

    return `<div class="surface-state surface-state--${kind}"${roleAttr}>`
      + `${icon ? `<div class="surface-state-icon" aria-hidden="true">${icon}</div>` : ''}`
      + `${heading ? `<${tag} class="surface-state-heading">${escapeHtml(heading)}</${tag}>` : ''}`
      + `${desc ? `<p class="surface-state-desc">${escapeHtml(desc)}</p>` : ''}`
      + `${action ? `<div class="surface-state-action">${action}</div>` : ''}`
      + `</div>`;
  }

  function stripLastKnownFromHeading(errorHtml) {
    const template = document.createElement('template');
    template.innerHTML = errorHtml;
    const headingEl = template.content.querySelector('.surface-state-heading');
    if (headingEl) {
      headingEl.textContent = headingEl.textContent.replace(STRIP_LAST_KNOWN, '');
    }
    return template.innerHTML;
  }

  return {
    /**
     * The line an error surface may show under its heading: the server's own
     * message, or the text of an Error a caller built from the server's
     * answer. A browser-raised error yields '' so only the heading shows.
     */
    serverMessageFrom(err) {
      if (!err) {
        return '';
      }
      if (hasValue(err.serverMessage)) {
        return String(err.serverMessage);
      }
      if (BROWSER_ERROR_NAMES.has(err.name)) {
        return '';
      }
      return hasValue(err.message) ? String(err.message) : '';
    },

    // `busy: false` is a view on the view contract: its loading state is
    // announced as it appears, and the page itself says "still working" once
    // (the visual line stays out of the accessibility tree, so it isn't said
    // twice).
    loading({ text = '', busy = true } = {}) {
      return `<div class="surface-state surface-state--loading" role="status"${busy ? ' aria-busy="true"' : ''}>`
        + `<div class="surface-state-spinner" aria-hidden="true"></div>`
        + `${text ? `<span class="surface-state-text" data-role="loading-status">${escapeHtml(text)}</span>` : ''}`
        + (busy ? STILL_WORKING_HTML : STILL_WORKING_QUIET_HTML)
        + `</div>`;
    },

    empty(options = {}) {
      return render('empty', options);
    },

    error({
      heading = window.JournalI18n.render('journal.window.shared.app.window.explanation.couldn.t.load.this.section'),
      desc = window.CONVEY_COPY?.RELOAD_HINT || window.JournalI18n.render('journal.window.shared.app.window.explanation.reload.to.try.again'),
      serverMessage = '',
      retry = false,
      retryLabel = window.JournalI18n.render('journal.window.shared.shell.boot.button.label.try.again'),
      secondary = null,
      detail = null,
      reportable = true,
      headingLevel = 'h2'
    } = {}) {
      const tag = normalizeHeadingLevel(headingLevel);
      const reloadHint = window.CONVEY_COPY?.RELOAD_HINT || window.JournalI18n.render('journal.window.shared.app.window.explanation.reload.to.try.again');
      const line = retry && desc === reloadHint ? '' : desc;
      return `<div class="surface-state surface-state--error" role="alert">`
        + `<div class="surface-state-icon" aria-hidden="true">${ERROR_ICON}</div>`
        + `<${tag} class="surface-state-heading">${escapeHtml(heading)}</${tag}>`
        + `${line ? `<p class="surface-state-desc">${escapeHtml(line)}</p>` : ''}`
        + `${serverMessage ? `<p class="surface-state-server-message">${escapeHtml(serverMessage)}</p>` : ''}`
        + renderErrorActions({ retry, retryLabel, secondary, reportable, heading, apiError: detail })
        + renderErrorDetail(detail, serverMessage)
        + `</div>`;
    },

    // The card's fold alone, for a view that draws the rest of an error itself. Empty
    // when nothing more is known than that no answer came.
    errorDetail: (error) => renderErrorDetail(error, ''),

    /**
     * Replace an initial loading scaffold or append a singleton refresh error beside it.
     * Prevents the apps/entities anti-pattern where an `.error-message` is stuffed inside
     * the loading scaffold (`apps/entities/workspace.html:2671-2674`).
     * On first-paint, strips a trailing `— showing last known state` tail from the
     * rendered heading so callers can pass the same heading on first-paint and refresh
     * paths without leaking refresh-only language to first-paint owners.
     *
     * @param {string} containerId
     * @param {string} errorHtml
     * @returns {HTMLElement|null}
     */
    replaceLoading(containerId, errorHtml) {
      const container = document.getElementById(containerId);
      if (!container) {
        return null;
      }

      const isFirstPaint = container.querySelector('.surface-state--loading');
      if (isFirstPaint) {
        container.innerHTML = stripLastKnownFromHeading(errorHtml);
        return container;
      }

      const parent = container.parentElement;
      if (parent) {
        Array.from(parent.children).forEach(child => {
          if (child !== container && child.classList.contains('surface-state-refresh-error')) {
            child.remove();
          }
        });
      }

      if (container.nextElementSibling?.classList.contains('surface-state-refresh-error')) {
        container.nextElementSibling.remove();
      }

      const wrapper = document.createElement('div');
      wrapper.className = 'surface-state-refresh-error';
      wrapper.innerHTML = errorHtml;
      container.insertAdjacentElement('afterend', wrapper);
      return container;
    }
  };
})();

const MARKDOWN_URL_ATTRIBUTES = new Set([
  'background', 'cite', 'data', 'href', 'longdesc', 'poster', 'src', 'xlink:href'
]);
// Rendered text is never trusted, and a form in it would submit to this journal
// with the owner's click. So no form controls or submission targets survive.
const MARKDOWN_DISALLOWED_ATTRIBUTES = new Set([
  'action', 'formaction', 'imagesrcset', 'ping', 'srcdoc', 'srcset', 'style'
]);
const MARKDOWN_FORBIDDEN_TAGS = [
  'style', 'svg', 'math', 'link', 'meta', 'iframe', 'object', 'embed',
  'form', 'input', 'button', 'select', 'textarea'
];
let markdownSanitizerReady = false;
let markdownParser = null;

function findSolSourceSpans(text) {
  const spans = [];
  if (!text || typeof text !== 'string') return spans;
  const len = text.length;
  let i = 0;
  while (i < len) {
    const idx = text.slice(i).search(/sol:\/\//i);
    if (idx === -1) break;
    const start = i + idx;
    let end = start + 6;
    while (end < len) {
      const ch = text[end];
      if (/[A-Za-z0-9\/._\-#%\\:!~]/.test(ch)) {
        end++;
      } else {
        break;
      }
    }
    let ref = text.slice(start, end);
    while (ref.length > 6 && /[.,;:!?)]$/.test(ref)) {
      ref = ref.slice(0, -1);
      end--;
    }
    if (ref.length > 6) {
      spans.push({ start, end, reference: ref });
    }
    i = end > start ? end : start + 6;
  }
  return spans;
}

function buildSolSourceHref(reference) {
  return `/source?ref=${encodeURIComponent(reference)}`;
}

function isSegmentKey(val) {
  if (!val || typeof val !== 'string') return false;
  const parts = val.split('_');
  if (parts.length !== 2) return false;
  const [timePart, lengthPart] = parts;
  if (!/^\d{6}$/.test(timePart) || !/^\d+$/.test(lengthPart)) return false;
  const h = parseInt(timePart.slice(0, 2), 10);
  const m = parseInt(timePart.slice(2, 4), 10);
  const s = parseInt(timePart.slice(4, 6), 10);
  return h >= 0 && h <= 23 && m >= 0 && m <= 59 && s >= 0 && s <= 59;
}

function isValidCalendarDate(d) {
  if (!/^\d{8}$/.test(d)) return false;
  const y = parseInt(d.slice(0, 4), 10);
  const m = parseInt(d.slice(4, 6), 10);
  const day = parseInt(d.slice(6, 8), 10);
  if (m < 1 || m > 12 || day < 1 || day > 31) return false;
  const dt = new Date(Date.UTC(y, m - 1, day));
  return dt.getUTCFullYear() === y && dt.getUTCMonth() === m - 1 && dt.getUTCDate() === day;
}

function classifySolReference(reference) {
  if (!reference || typeof reference !== 'string') return null;
  const raw = reference.trim();
  if (!/^sol:\/\//i.test(raw)) return null;

  const withoutScheme = raw.slice(6);
  if (!withoutScheme || withoutScheme.startsWith('/')) return null;

  const [pathPart, fragmentPart] = withoutScheme.split('#');
  const parts = pathPart.split('/');
  if (parts.length === 0 || parts.some((p) => !p || p === '.' || p === '..' || p.includes('\\') || !/^[a-zA-Z0-9._-]+$/.test(p))) {
    return null;
  }
  if (fragmentPart !== undefined && (fragmentPart === '' || !/^[a-zA-Z0-9._-]+$/.test(fragmentPart))) {
    return null;
  }

  // 1. Facet schemas
  if (parts[0] === 'facets' && parts.length === 4) {
    const [, facet, kind, target] = parts;
    if (!facet || !/^[a-zA-Z0-9_-]+$/.test(facet)) {
      return null;
    }
    if (kind === 'news') {
      const day = target.endsWith('.md') ? target.slice(0, -3) : target;
      if (!isValidCalendarDate(day) || fragmentPart !== undefined) {
        return null;
      }
      return 'source';
    } else if (kind === 'activities') {
      if (!isValidCalendarDate(target) || !fragmentPart) {
        return null;
      }
      return 'moment';
    } else if (kind === 'events' || kind === 'reflections') {
      if (!isValidCalendarDate(target)) {
        return null;
      }
      return 'source';
    }
    return null;
  }

  // 2. Reflections arm
  if (parts[0] === 'reflections' && parts.length === 3 && parts[1] === 'weekly') {
    if (!isValidCalendarDate(parts[2]) || fragmentPart !== undefined) {
      return null;
    }
    return 'source';
  }

  // 3. Chronicle prefix for runs
  if (parts[0] === 'chronicle' && parts.length >= 3) {
    if (!isValidCalendarDate(parts[1]) || fragmentPart !== undefined) {
      return null;
    }
    return 'source';
  }

  // 4. Day-rooted schemas: sol://<day>/...
  if (/^\d{8}$/.test(parts[0])) {
    if (!isValidCalendarDate(parts[0]) || fragmentPart !== undefined) {
      return null;
    }
    if (parts.length === 2) {
      const cand = parts[1];
      if (isSegmentKey(cand)) {
        return 'moment';
      }
      if (cand.includes('.')) {
        return 'source';
      }
      return null;
    }
    if (parts.length === 3) {
      const [, middle, last] = parts;
      if (middle === 'talents') {
        return 'source';
      }
      if (isSegmentKey(last)) {
        return 'moment';
      }
      if (last.includes('.')) {
        return 'source';
      }
      return null;
    }
    if (parts.length > 3) {
      return 'source';
    }
    return null;
  }

  return 'source';
}
window.classifySolReference = classifySolReference;

function configureMarkdownSanitizer() {
  if (markdownSanitizerReady) return;
  // A task list keeps its state as a mark, not as a form control.
  markdownParser = new marked.Marked({
    breaks: true,
    gfm: true,
    renderer: { checkbox: ({ checked }) => (checked ? '\u2611' : '\u2610') }
  });
  DOMPurify.addHook('uponSanitizeAttribute', (_node, data) => {
    const name = data.attrName.toLowerCase();
    if (MARKDOWN_DISALLOWED_ATTRIBUTES.has(name)) {
      data.keepAttr = false;
    } else if (name === 'href') {
      let rawVal = String(data.attrValue || '').trim();
      if (rawVal.startsWith('<') && rawVal.endsWith('>')) {
        rawVal = rawVal.slice(1, -1).trim();
      }
      rawVal = rawVal.replace(/%5C/gi, '\\');
      const spans = findSolSourceSpans(rawVal);
      if (spans.length === 1 && spans[0].start === 0 && spans[0].end === rawVal.length) {
        data.attrValue = buildSolSourceHref(spans[0].reference);
      }
      try {
        const url = new URL(data.attrValue, window.location.href);
        if (url.origin !== window.location.origin || url.protocol !== window.location.protocol) {
          data.keepAttr = false;
        }
      } catch (_) {
        data.keepAttr = false;
      }
    } else if (MARKDOWN_URL_ATTRIBUTES.has(name)) {
      try {
        const url = new URL(data.attrValue, window.location.href);
        if (url.origin !== window.location.origin || url.protocol !== window.location.protocol) {
          data.keepAttr = false;
        }
      } catch (_) {
        data.keepAttr = false;
      }
    }
  });
  markdownSanitizerReady = true;
}

// Notification text can name files or people, so it lives only for the
// browser session (sessionStorage), never in persistent web storage. Copies an
// earlier version wrote to localStorage are removed on load, best effort.
const SESSION_NOTIFICATION_HISTORY_KEY = 'solstone:notification_history';
const SESSION_QUIET_NOTIFS_KEY = 'solstone:quiet_notifs';

function readSessionList(key) {
  try {
    const parsed = JSON.parse(window.sessionStorage.getItem(key) || '[]');
    return Array.isArray(parsed) ? parsed : [];
  } catch (_) {
    return [];
  }
}

function writeSessionList(key, list) {
  try {
    window.sessionStorage.setItem(key, JSON.stringify(list));
  } catch (_) {
    // Storage may be full or unavailable; the in-memory list still works.
  }
}

try {
  window.localStorage.removeItem(SESSION_NOTIFICATION_HISTORY_KEY);
  window.localStorage.removeItem(SESSION_QUIET_NOTIFS_KEY);
} catch (_) {
  // Storage unavailable: nothing persisted to remove.
}

// Single-tab browser alerts coordinated via Web Locks and Callosum SSE.
// Dashboard Lock suppresses plaintext OS notifications across every path.
const NOTICE_LOCK_NAME = 'solstone:notice-alert-leader';
const NOTICE_CLICK_KEY = 'solstone:notice-alert-open';

function isNoticeHexId(value) {
  if (window.SolNotice && typeof window.SolNotice.hexId === 'function') {
    return window.SolNotice.hexId(value);
  }
  return typeof value === 'string' && /^[0-9a-f]{32}$/.test(value);
}

function isDashboardCovered(doc, win) {
  if (window.SolNotice && typeof window.SolNotice.covered === 'function') {
    return window.SolNotice.covered(doc, win);
  }
  const root = doc && doc.documentElement;
  if (root && typeof root.hasAttribute === 'function' && root.hasAttribute('data-dashboard-covered')) return true;
  const scope = win || window;
  return Boolean(scope && scope.solDashboardLock && scope.solDashboardLock.covered === true);
}

function navigateToNoticePath(win, loc, path) {
  try {
    if (win && win.solRouter && typeof win.solRouter.navigate === 'function') {
      if (win.solRouter.navigate(path) !== false) return;
    }
  } catch (_) {}
  try {
    if (loc && typeof loc.assign === 'function') loc.assign(path);
  } catch (_) {}
}

function createNoticeController(env) {
  const win = env.window || window;
  const doc = env.document || document;
  const loc = env.location || (win && win.location);
  const AC = env.AbortController || (win && win.AbortController) || (typeof AbortController === 'function' ? AbortController : null);
  const events = 'appEvents' in env ? env.appEvents : (win && win.appEvents);
  const locks = 'locks' in env
    ? env.locks
    : ((win && win.navigator && win.navigator.locks) || (typeof navigator !== 'undefined' ? navigator.locks : null));

  let stopped = false, unsupported = false, paused = false, isLeader = false, acquiring = false;
  let lockRelease = null, lockAbort = null, readyOk = false, cursor = null, lastGeneration = null;
  let needsResync = false, snapshotDue = null, inflight = null, syncing = false, queuedMode = null;
  let syncPromise = null, epoch = 0, ticketSeq = 0, resetSeq = 0, memoryClick = null, spentClick = null;
  const handles = new Map(), constructed = new Set(), suppressed = new Set(), pending = new Map(), unsubs = [];

  const keyOf = (gen, id) => gen + '\n' + id;
  const clearsPresentation = (row) => Boolean(row && (row.read === true || row.state === 'withdrawn' || row.state === 'resolved'));
  const cursorPair = (body) => Boolean(body && typeof body.generation === 'string' && typeof body.revision === 'number' && Number.isFinite(body.revision));
  const detailItem = (body, id, gen) => (body && body.protocol_version === 1 && body.generation === gen && body.item && body.item.id === id ? body.item : null);
  const requestInit = (signal) => (signal ? { method: 'GET', credentials: 'same-origin', cache: 'no-store', signal } : { method: 'GET', credentials: 'same-origin', cache: 'no-store' });

  function getSessionStorage() {
    if ('sessionStorage' in env) return env.sessionStorage;
    try { return win && win.sessionStorage; } catch (_) { return null; }
  }
  function accessStopped() {
    if (stopped || unsupported) return true;
    try {
      const host = env.host ? env.host() : (win && win.__solstoneNoticeHost);
      const perm = env.permission ? env.permission() : 'denied';
      if ((host && typeof host === 'object') || perm !== 'granted') { halt(false); return true; }
    } catch (_) {
      halt(false);
      return true;
    }
    return false;
  }
  function closeHandle(gen, id) {
    const note = handles.get(keyOf(gen, id));
    if (!note) return;
    handles.delete(keyOf(gen, id));
    try { note.close(); } catch (_) {}
  }
  function closeOwned() {
    for (const note of handles.values()) { try { note.close(); } catch (_) {} }
    handles.clear();
  }
  function releaseLeadership() {
    if (lockAbort) { const ac = lockAbort; lockAbort = null; try { ac.abort(); } catch (_) {} }
    acquiring = false;
    isLeader = false;
    if (lockRelease) { const release = lockRelease; lockRelease = null; release(); }
  }
  function clearClick() {
    memoryClick = null;
    try { const s = getSessionStorage(); if (s) s.removeItem(NOTICE_CLICK_KEY); } catch (_) {}
  }
  function readClick() {
    try {
      const s = getSessionStorage();
      const raw = s && s.getItem(NOTICE_CLICK_KEY);
      if (raw) { const p = JSON.parse(raw); if (p && typeof p.id === 'string') return p; }
    } catch (_) {}
    return memoryClick;
  }
  function storeClick(id, gen) {
    const payload = { id, generation: gen };
    spentClick = null;
    memoryClick = payload;
    try { const s = getSessionStorage(); if (s) s.setItem(NOTICE_CLICK_KEY, JSON.stringify(payload)); } catch (_) {}
    try { if (win && typeof win.focus === 'function') win.focus(); } catch (_) {}
  }
  function invalidateScope() {
    closeOwned(); pending.clear(); constructed.clear(); suppressed.clear(); clearClick(); spentClick = null;
  }
  function halt(isUnsupported) {
    if (isUnsupported) {
      unsupported = true;
      if (typeof env.onUnsupported === 'function') { try { env.onUnsupported(); } catch (_) {} }
    }
    if (stopped) return;
    stopped = true;
    epoch += 1;
    queuedMode = null;
    if (inflight) { try { inflight.abort(); } catch (_) {} inflight = null; }
    while (unsubs.length) { try { unsubs.pop()(); } catch (_) {} }
    invalidateScope();
    cursor = null; snapshotDue = null; needsResync = false;
    releaseLeadership();
    if (typeof env.onHalt === 'function') { try { env.onHalt(); } catch (_) {} }
  }
  function visibleNoticeId() {
    const read = win && win.__solstoneVisibleNoticeId;
    if (typeof read !== 'function') return null;
    try { const v = read(); return isNoticeHexId(v) ? v : null; } catch (_) { return null; }
  }
  function eligibility(id) {
    if (isDashboardCovered(doc, win)) return 'suppress';
    if (doc && doc.hidden) return 'show';
    const path = (loc && typeof loc.pathname === 'string' ? loc.pathname : '').replace(/\/+$/, '') || '/';
    return (path === '/app/notifications' || visibleNoticeId() === id) ? 'suppress' : 'show';
  }
  function completeClick() {
    const payload = readClick();
    if (!payload || typeof payload.id !== 'string') return;
    if (!isNoticeHexId(payload.id) || (spentClick && spentClick.id === payload.id && spentClick.generation === payload.generation)) {
      clearClick(); return;
    }
    if (!cursor || typeof cursor.generation !== 'string') return;
    if (payload.generation !== cursor.generation) { clearClick(); return; }
    if (isDashboardCovered(doc, win) || accessStopped() || !isLeader) return;
    spentClick = { id: payload.id, generation: payload.generation };
    clearClick();
    navigateToNoticePath(win, loc, '/app/notifications/' + payload.id);
  }
  async function readBody(response) {
    if (!response) return { ok: false, value: null };
    try {
      if (typeof response.json === 'function') return { ok: true, value: await response.json() };
      if ('body' in response) return { ok: true, value: response.body };
    } catch (_) {}
    return { ok: false, value: null };
  }
  async function fetchV1(url, turn, haltOn404) {
    const ac = AC ? new AC() : null;
    inflight = ac;
    let response;
    try {
      response = await env.fetch(url, requestInit(ac && ac.signal));
    } catch (_) {
      if (inflight === ac) inflight = null;
      return (turn !== epoch || stopped || paused || !isLeader || accessStopped()) ? { kind: 'stale' } : { kind: 'transient' };
    }
    if (inflight === ac) inflight = null;
    if (turn !== epoch || stopped || paused || !isLeader || accessStopped()) return { kind: 'stale' };
    if (!response) return { kind: 'transient' };
    if (haltOn404 && response.status === 404) { halt(true); return { kind: 'unsupported' }; }
    if (response.status !== 200) return { kind: 'transient' };
    const parsed = await readBody(response);
    if (turn !== epoch || stopped || paused || !isLeader || accessStopped()) return { kind: 'stale' };
    if (!parsed.ok) return { kind: 'transient' };
    if (!parsed.value || parsed.value.protocol_version !== 1) { halt(true); return { kind: 'unsupported' }; }
    return { kind: 'ok', body: parsed.value };
  }
  function stillTicket(ticket) {
    for (const row of pending.values()) { if (row.ticket === ticket) return row; }
    return null;
  }
  async function loadDetail(row) {
    let response;
    try {
      response = await env.fetch('/api/notifications/' + row.id, requestInit());
    } catch (_) {
      row.inflight = false; needsResync = true; return;
    }
    const current = stillTicket(row.ticket);
    if (!current || accessStopped() || !isLeader) return;
    if (response && response.status === 404) {
      pending.delete(keyOf(row.generation, row.id));
      closeHandle(row.generation, row.id);
      return;
    }
    if (!response || response.status !== 200) { current.inflight = false; needsResync = true; return; }
    const parsed = await readBody(response);
    if (!stillTicket(row.ticket) || accessStopped() || !isLeader) return;
    if (!parsed.ok) { current.inflight = false; needsResync = true; return; }
    if (parsed.value && parsed.value.protocol_version !== 1) { halt(true); return; }
    const item = detailItem(parsed.value, row.id, row.generation);
    if (!item) { current.inflight = false; needsResync = true; return; }
    const mapKey = keyOf(row.generation, row.id);
    pending.delete(mapKey);
    if (row.purpose === 'close') {
      if (clearsPresentation(item)) closeHandle(row.generation, row.id);
      return;
    }
    if (clearsPresentation(item) || typeof item.title !== 'string' || constructed.has(mapKey) || suppressed.has(mapKey)) return;
    if (!cursor || cursor.generation !== row.generation) return;
    if (eligibility(row.id) === 'suppress') { suppressed.add(mapKey); return; }
    let note;
    try {
      note = new env.Notification(item.title, {
        body: typeof item.body === 'string' ? item.body : '',
        tag: 'solstone-notice:' + encodeURIComponent(row.generation) + ':' + row.id,
      });
    } catch (_) { return; }
    note.onclick = function () { storeClick(row.id, row.generation); completeClick(); };
    note.onclose = function () {};
    handles.set(mapKey, note);
    constructed.add(mapKey);
  }
  function pump() {
    if (stopped || unsupported || paused || !isLeader) return;
    for (const row of pending.values()) {
      if (!row.inflight) { row.inflight = true; void loadDetail(row); }
    }
  }
  function applyItem(gen, item) {
    if (!item || !isNoticeHexId(item.id)) return;
    const mapKey = keyOf(gen, item.id);
    if (item.op === 'cancel') {
      closeHandle(gen, item.id);
      const row = pending.get(mapKey);
      if (row && row.purpose === 'show') pending.delete(mapKey);
      return;
    }
    if (item.op !== 'upsert') return;
    if (item.alert !== true) {
      const row = pending.get(mapKey);
      if (row && row.purpose === 'show') pending.delete(mapKey);
      if (handles.has(mapKey)) pending.set(mapKey, { ticket: ++ticketSeq, id: item.id, generation: gen, purpose: 'close', inflight: false });
      return;
    }
    if (constructed.has(mapKey) || suppressed.has(mapKey) || pending.has(mapKey)) return;
    if (eligibility(item.id) === 'suppress') { suppressed.add(mapKey); return; }
    pending.set(mapKey, { ticket: ++ticketSeq, id: item.id, generation: gen, purpose: 'show', inflight: false });
  }
  async function reconcileSnapshot(listBody, turn) {
    const gen = listBody.generation;
    if (lastGeneration && lastGeneration !== gen) { lastGeneration = gen; invalidateScope(); return; }
    lastGeneration = gen;
    const onPage = new Map();
    for (const row of (Array.isArray(listBody.items) ? listBody.items : [])) {
      if (row && isNoticeHexId(row.id)) onPage.set(row.id, row);
    }
    for (const key of Array.from(handles.keys())) {
      if (turn !== epoch || accessStopped() || !isLeader) return;
      const split = key.split('\n'), rowGen = split[0], id = split.slice(1).join('\n');
      if (rowGen !== gen) { closeHandle(rowGen, id); continue; }
      if (onPage.has(id)) { if (clearsPresentation(onPage.get(id))) closeHandle(gen, id); continue; }
      let response;
      const retryClose = () => {
        pending.set(keyOf(gen, id), { ticket: ++ticketSeq, id, generation: gen, purpose: 'close', inflight: false });
        needsResync = true;
      };
      try { response = await env.fetch('/api/notifications/' + id, requestInit()); } catch (_) { retryClose(); continue; }
      if (turn !== epoch || accessStopped() || !isLeader) return;
      if (response && response.status === 404) { closeHandle(gen, id); continue; }
      if (!response || response.status !== 200) { retryClose(); continue; }
      const parsed = await readBody(response);
      if (turn !== epoch || accessStopped() || !isLeader) return;
      if (!parsed.ok) { retryClose(); continue; }
      if (parsed.value && parsed.value.protocol_version !== 1) { halt(true); return; }
      const item = detailItem(parsed.value, id, gen);
      if (!item) { retryClose(); continue; }
      if (clearsPresentation(item)) closeHandle(gen, id);
    }
  }
  async function reconcileSameGeneration(gen, seq, turn) {
    const floor = cursor && cursor.generation === gen && typeof cursor.since === 'number' ? cursor.since : null;
    const res = await fetchV1('/api/notifications?limit=1', turn, true);
    if (res.kind !== 'ok' || seq !== resetSeq || !cursorPair(res.body)) return false;
    if (res.body.generation !== gen) {
      cursor = { generation: res.body.generation, since: res.body.revision };
      lastGeneration = res.body.generation;
      invalidateScope();
      return true;
    }
    if (floor !== null && res.body.revision < floor) return false;
    cursor = { generation: res.body.generation, since: res.body.revision };
    await reconcileSnapshot(res.body, turn);
    if (turn !== epoch || seq !== resetSeq || accessStopped() || !isLeader) return false;
    completeClick();
    return true;
  }
  function applyBody(body) {
    if (body.reset === true) {
      resetSeq += 1;
      const prev = cursor ? cursor.generation : lastGeneration;
      cursor = { generation: body.generation, since: body.revision };
      lastGeneration = body.generation;
      if (prev && prev !== body.generation) { snapshotDue = null; invalidateScope(); return; }
      pending.clear();
      snapshotDue = { generation: body.generation, seq: resetSeq };
      return;
    }
    if (lastGeneration && lastGeneration !== body.generation) invalidateScope();
    lastGeneration = body.generation;
    snapshotDue = null;
    cursor = { generation: body.generation, since: body.revision };
    for (const item of (Array.isArray(body.items) ? body.items : [])) applyItem(cursor.generation, item);
    pump();
    completeClick();
  }
  async function runOneSync(mode) {
    const turn = epoch;
    if (stopped || unsupported || paused || !isLeader || accessStopped()) return;
    if (!readyOk) {
      const res = await fetchV1('/app/notifications/ready.json', turn, true);
      if (res.kind !== 'ok') { if (res.kind === 'transient') needsResync = true; return; }
      readyOk = true;
    }
    if (!cursor) {
      const res = await fetchV1('/api/notifications?limit=1', turn, true);
      if (res.kind !== 'ok' || !cursorPair(res.body)) { if (res.kind === 'transient' || res.kind === 'ok') needsResync = true; return; }
      cursor = { generation: res.body.generation, since: res.body.revision };
      needsResync = false;
      if (handles.size > 0 || (lastGeneration && lastGeneration !== res.body.generation)) {
        await reconcileSnapshot(res.body, turn);
        if (turn !== epoch || accessStopped() || !isLeader) return;
      } else {
        lastGeneration = res.body.generation;
      }
      completeClick();
      return;
    }
    if (snapshotDue) {
      if (!await reconcileSameGeneration(snapshotDue.generation, snapshotDue.seq, turn)) { needsResync = true; return; }
      snapshotDue = null;
    }
    const url = '/api/notifications/changes?generation=' + encodeURIComponent(cursor.generation)
      + '&since=' + encodeURIComponent(String(cursor.since)) + '&wait=0' + (mode === 'live' ? '&live=1' : '');
    const res = await fetchV1(url, turn, false);
    if (res.kind !== 'ok' || !cursorPair(res.body)) { if (res.kind === 'transient' || res.kind === 'ok') needsResync = true; return; }
    needsResync = false;
    applyBody(res.body);
    if (snapshotDue) {
      if (await reconcileSameGeneration(snapshotDue.generation, snapshotDue.seq, turn)) snapshotDue = null;
      else needsResync = true;
    }
  }
  function triggerSync(mode) {
    if (stopped || unsupported || paused || !isLeader || accessStopped()) return syncPromise || Promise.resolve();
    if (mode === 'live') queuedMode = 'live';
    else if (queuedMode === null) queuedMode = 'catchup';
    if (syncing) return syncPromise || Promise.resolve();
    syncing = true;
    syncPromise = (async function () {
      while (queuedMode && !stopped && !unsupported && !paused && isLeader) {
        const next = queuedMode; queuedMode = null;
        await runOneSync(next);
      }
    })().finally(function () { syncing = false; syncPromise = null; });
    return syncPromise;
  }
  function acquire() {
    if (stopped || unsupported || paused || isLeader || acquiring || accessStopped()) return;
    if (!locks || typeof locks.request !== 'function') { isLeader = true; void triggerSync('catchup'); return; }
    acquiring = true;
    const ac = AC ? new AC() : null, myEpoch = epoch;
    lockAbort = ac;
    const onErr = function (err) {
      if (lockAbort === ac) lockAbort = null;
      if (myEpoch !== epoch) return;
      acquiring = false;
      if (stopped || unsupported || paused || (err && err.name === 'AbortError')) return;
      isLeader = true; void triggerSync('catchup');
    };
    try {
      const req = locks.request(NOTICE_LOCK_NAME, ac ? { signal: ac.signal } : {}, function () {
        if (lockAbort === ac) lockAbort = null;
        if (myEpoch !== epoch) return;
        acquiring = false;
        if (stopped || unsupported || paused || accessStopped()) return;
        isLeader = true;
        return new Promise(function (resolve) {
          lockRelease = function () { lockRelease = null; isLeader = false; resolve(); };
          void triggerSync('catchup');
        });
      });
      if (req && typeof req.catch === 'function') req.catch(onErr);
    } catch (err) { onErr(err); }
  }
  function onRecovery() {
    if (stopped || unsupported || paused) return;
    completeClick();
    if (needsResync && isLeader) void triggerSync('catchup');
  }
  function pagehide(event) {
    paused = true; epoch += 1; queuedMode = null;
    if (inflight) { try { inflight.abort(); } catch (_) {} inflight = null; }
    if (!event || event.persisted !== true) closeOwned();
    pending.clear(); cursor = null; snapshotDue = null; needsResync = false;
    releaseLeadership();
  }
  function pageshow(event) {
    if (!event || event.persisted !== true || stopped || unsupported) return;
    paused = false; acquire();
  }
  function bind(target, type, fn) {
    if (!target || typeof target.addEventListener !== 'function') return;
    target.addEventListener(type, fn);
    unsubs.push(function () { if (typeof target.removeEventListener === 'function') target.removeEventListener(type, fn); });
  }

  bind(win, 'pagehide', pagehide);
  bind(win, 'pageshow', pageshow);
  bind(win, 'sol-dashboard-unlocked', onRecovery);
  bind(win, 'online', onRecovery);
  bind(doc, 'visibilitychange', function () { if (doc && !doc.hidden) onRecovery(); });
  const MO = env.MutationObserver || (win && win.MutationObserver);
  if (typeof MO === 'function' && doc && doc.documentElement) {
    try {
      const obs = new MO(function () { if (!isDashboardCovered(doc, win)) onRecovery(); });
      obs.observe(doc.documentElement, { attributes: true, attributeFilter: ['data-dashboard-covered'] });
      unsubs.push(function () { try { obs.disconnect(); } catch (_) {} });
    } catch (_) {}
  }
  if (events && typeof events.listen === 'function') {
    const off = events.listen('notifications', function (msg) {
      if (!stopped && !unsupported && !paused && (!msg || !msg.event || msg.event === 'changed') && isLeader) void triggerSync('live');
    });
    if (typeof off === 'function') unsubs.push(off);
  }
  if (events && typeof events.onConnectionState === 'function') {
    let connInit = false, connDown = false;
    const off = events.onConnectionState(function (state) {
      const ok = Boolean(state && state.connected);
      if (!connInit) { connInit = true; connDown = !ok; return; }
      if (!ok) { connDown = true; return; }
      if (connDown || needsResync) { connDown = false; if (isLeader) void triggerSync('catchup'); }
    });
    if (typeof off === 'function') unsubs.push(off);
  }

  return {
    start: function () { acquire(); return syncPromise || Promise.resolve(); },
    step: function (mode) { if (!isLeader && !acquiring) acquire(); return isLeader ? triggerSync(mode || 'catchup') : Promise.resolve(); },
    stop: function () { halt(false); },
    pagehide, pageshow,
    isLeader: function () { return isLeader; },
    isStopped: function () { return stopped; },
  };
}

let activeNoticeController = null;
let noticeControllerUnsupported = false;
let noticePermissionRequest = null;

function installNoticeController() {
  if (noticeControllerUnsupported) return;
  if (activeNoticeController && !activeNoticeController.isStopped()) return;
  if (typeof Notification !== 'function' || Notification.permission !== 'granted') return;
  if (window.__solstoneNoticeHost && typeof window.__solstoneNoticeHost === 'object') return;
  const controller = createNoticeController({
    fetch: function (url, init) { return window.fetch(url, init); },
    document: document,
    location: window.location,
    window: window,
    appEvents: window.appEvents,
    locks: (window.navigator && window.navigator.locks) || (typeof navigator !== 'undefined' ? navigator.locks : null),
    Notification: Notification,
    MutationObserver: window.MutationObserver,
    AbortController: window.AbortController,
    permission: function () { return Notification.permission; },
    host: function () { return window.__solstoneNoticeHost; },
    onUnsupported: function () { noticeControllerUnsupported = true; },
    onHalt: function () {
      if (activeNoticeController === controller) activeNoticeController = null;
    },
  });
  activeNoticeController = controller;
  void controller.start();
}

window.AppServices = {
  /**
   * Run fn now if the page is in view, or as soon as it comes into view.
   */
  whenVisible(fn) {
    if (!document.hidden) {
      fn();
      return;
    }
    const onVisibility = () => {
      if (document.hidden) return;
      document.removeEventListener('visibilitychange', onVisibility);
      fn();
    };
    document.addEventListener('visibilitychange', onVisibility);
  },

  /**
   * Run fn every ms while the page is in use. It stops while the page is
   * hidden or locked and while its link is known to be lost, runs once when
   * the page has returned (continuity.js), and carries on from there.
   * `local: true` is for something drawn from what the page already has: only
   * hiding the page stops that. Returns a function that stops it for good.
   */
  visibleInterval(fn, ms, { local = false } = {}) {
    let timer = null;
    let stopped = false;
    const tick = async () => {
      try {
        await fn();
      } catch (error) {
        console.error('[AppServices] visible interval failed:', error);
      }
    };
    const start = () => {
      if (timer === null && !stopped) timer = window.setInterval(tick, ms);
    };
    const pause = () => {
      if (timer !== null) {
        window.clearInterval(timer);
        timer = null;
      }
    };
    if (!local) {
      const stopReturn = window.solContinuity.onReturn(() => {
        start();
        return tick();
      }, { onRest: pause });
      if (!window.solContinuity.resting()) start();
      return () => {
        stopped = true;
        pause();
        stopReturn();
      };
    }
    const onVisibility = () => {
      if (stopped) return;
      if (document.hidden) {
        pause();
      } else if (timer === null) {
        tick();
        start();
      }
    };
    document.addEventListener('visibilitychange', onVisibility);
    if (!document.hidden) start();
    return () => {
      stopped = true;
      pause();
      document.removeEventListener('visibilitychange', onVisibility);
    };
  },

  /**
   * Notification system
   */
  notifications: {
    _stack: [],
    _history: readSessionList(SESSION_NOTIFICATION_HISTORY_KEY),
    _nextId: 1,
    _container: null,
    _dismissTimers: {},
    // The ones that are to be seen, and how much of the window's foot was looked at for them.
    _showing: [],
    _span: 0,
    // Notices whose countdown is waiting until they can be pressed: for the last dialog
    // to close, or for the newer ones that hide them.
    _held: new Set(),
    _dialogWatch: null,
    _defaultIconName: 'mailbox',
    _iconSvgByName: Object.freeze({
      'trash-2': window.ConveyIcons.svg('trash-2'),
      'undo-2': window.ConveyIcons.svg('undo-2'),
      'timer': window.ConveyIcons.svg('timer'),
      'triangle-alert': window.ConveyIcons.svg('triangle-alert'),
      'mailbox': window.ConveyIcons.svg('mailbox'),
      'life-buoy': window.ConveyIcons.svg('life-buoy'),
      'bot': window.ConveyIcons.svg('bot'),
      'circle-x': window.ConveyIcons.svg('circle-x'),
      'circle-check': window.ConveyIcons.svg('circle-check'),
      'refresh-cw': window.ConveyIcons.svg('refresh-cw'),
      'check': window.ConveyIcons.svg('check'),
      'mic-vocal': window.ConveyIcons.svg('mic-vocal'),
      'eye': window.ConveyIcons.svg('eye'),
      'eye-off': window.ConveyIcons.svg('eye-off')
    }),
    _legacyIconNameByGlyph: Object.freeze({
      '🗑️': 'trash-2',
      '↩️': 'undo-2',
      '⏱️': 'timer',
      '⚠️': 'triangle-alert',
      '📬': 'mailbox',
      '🛟': 'life-buoy',
      '🤖': 'bot',
      '❌': 'circle-x',
      '✅': 'circle-check',
      '🔄': 'refresh-cw',
      '✓': 'check',
      '🎙️': 'mic-vocal',
      '👁️': 'eye'
    }),

    _iconNameFor(value) {
      if (value === undefined || value === null || value === '') {
        return this._defaultIconName;
      }
      const text = String(value);
      if (Object.prototype.hasOwnProperty.call(this._iconSvgByName, text)) {
        return text;
      }
      return this._legacyIconNameByGlyph[text] || null;
    },

    _normalizeIconName(value) {
      const name = this._iconNameFor(value);
      if (name) {
        return name;
      }
      console.warn('[Notifications] unsupported icon value:', String(value));
      return this._defaultIconName;
    },

    _resolveIcon(value) {
      return this._iconSvgByName[this._iconNameFor(value) || this._defaultIconName];
    },

    /**
     * Show a persistent notification card
     * @param {object} options - {app, icon, title, message, action, dismissible, badge, autoDismiss, buttons, key, work_key, whole}
     *   whole: the message is shown in full, not cut at two lines
     * @returns {number} Notification ID
     */
    show(options) {
      // weekly_heads_up.rs emits this same card on notification/show: app
      // journal, key owner_notice:…. The history feed owns that interruption.
      // Skip the legacy browser alert and the session copy of its message.
      // Any other card, including an unrelated local one, still goes through.
      if (options && options.key != null && String(options.key).startsWith('owner_notice:')
          && (options.app == null || options.app === 'journal')) {
        return null;
      }
      const action = window.AppServices.sameOriginPath(options.action);
      const autoDismiss = Number.isFinite(options.autoDismiss) && options.autoDismiss > 0
        ? options.autoDismiss : null;
      const key = options.key ? String(options.key) : null;
      const workKey = options.work_key ? String(options.work_key) : null;
      const buttons = this._normalizeButtons(options.buttons);
      const hasIcon = Object.prototype.hasOwnProperty.call(options, 'icon');
      const normalizedIcon = hasIcon ? this._normalizeIconName(options.icon) : this._defaultIconName;

      if (key) {
        const existing = this._stack.find(n => n.key === key);
        if (existing) {
          if (!existing._workKeys) existing._workKeys = new Set();
          if (workKey) existing._workKeys.add(workKey);
          existing.count = existing._workKeys.size || 1;
          existing.lastSeen = Date.now();
          existing.app = options.app || existing.app;
          if (hasIcon) existing.icon = normalizedIcon;
          existing.title = options.title || existing.title;
          existing.message = options.message || '';
          existing.action = action;
          existing.dismissible = options.dismissible !== false;
          existing.badge = options.badge || this._countBadge(existing.count);
          existing.autoDismiss = autoDismiss;
          existing.buttons = buttons;
          this._say(existing);
          this._render();
          return existing.id;
        }
      }

      const timestamp = Date.now();
      const notif = {
        id: this._nextId++,
        app: options.app || 'system',
        icon: normalizedIcon,
        title: options.title || window.JournalI18n.render('journal.window.shared.app.notification.title'),
        message: options.message || '',
        action,
        dismissible: options.dismissible !== false,
        badge: options.badge || null,
        timestamp,
        lastSeen: timestamp,
        autoDismiss,
        buttons,
        whole: options.whole === true
      };

      if (key) {
        notif.key = key;
        notif._workKeys = new Set(workKey ? [workKey] : []);
        notif.count = notif._workKeys.size || 1;
        notif.badge = options.badge || this._countBadge(notif.count);
      }

      this._say(notif);
      this._addToHistory(notif);
      this._render();

      // A blocked screen description keeps this in-page card and its Thinking
      // action. That key must not also raise an operating-system banner.
      // Any other card still does unless Dashboard Lock is active.
      const quietDescribe = key != null && key.startsWith('observe.describe:');
      if (!quietDescribe && !isDashboardCovered(document, window) && 'Notification' in window && Notification.permission === 'granted') {
        const display = this._windowCopy(notif);
        new Notification(display.title, {
          body: display.message,
          tag: `${notif.app}-${notif.id}`
        });
      }

      return notif.id;
    },

    // One local banner for a saved test row. Permission must already be granted.
    // One read of that item, no second attempt, and no view write.
    async presentTest(record) {
      const id = record && record.id;
      if (!isNoticeHexId(id)) return;
      const isBlocked = () => {
        if (window.__solstoneNoticeHost && typeof window.__solstoneNoticeHost === 'object') return true;
        if (isDashboardCovered(window.document, window)) return true;
        return !('Notification' in window) || Notification.permission !== 'granted';
      };
      if (isBlocked()) return;
      if (!this._localTestIds) this._localTestIds = new Set();
      if (this._localTestIds.has(id)) return;
      this._localTestIds.add(id);
      let response;
      try {
        response = await window.fetch('/api/notifications/' + id, {
          method: 'GET',
          credentials: 'same-origin',
          cache: 'no-store',
          headers: { accept: 'application/json' },
        });
      } catch (_) {
        return;
      }
      if (!response || response.status !== 200 || typeof response.json !== 'function') return;
      let body;
      try {
        body = await response.json();
      } catch (_) {
        return;
      }
      const item = body && body.protocol_version === 1 ? body.item : null;
      if (isBlocked()) return;
      if (!item || item.id !== id || item.kind !== 'test'
          || typeof item.title !== 'string' || typeof item.body !== 'string') return;
      let note;
      try {
        note = new Notification(item.title, {
          body: item.body,
          tag: 'solstone-notice-test:' + id,
        });
      } catch (_) {
        return;
      }
      let opened = false;
      note.onclick = () => {
        if (opened || isBlocked()) return;
        opened = true;
        if (typeof window.focus === 'function') window.focus();
        navigateToNoticePath(window, window.location, '/app/notifications/' + id);
      };
    },

    /**
     * Dismiss a specific notification
     * @param {number} id - Notification ID
     */
    dismiss(id) {
      this._clearDismissTimer(id);
      this._stack = this._stack.filter(n => n.id !== id);
      this._render();
    },

    /**
     * Whether a notification is still there for the owner
     * @param {number} id - Notification ID
     */
    isOpen(id) {
      return this._stack.some(n => n.id === id);
    },

    /**
     * Dismiss all notifications for an app
     * @param {string} appName - App name
     */
    dismissApp(appName) {
      this._stack.filter(n => n.app === appName).forEach(n => this._clearDismissTimer(n.id));
      this._stack = this._stack.filter(n => n.app !== appName);
      this._render();
    },

    /**
     * Dismiss all notifications
     */
    dismissAll() {
      Object.keys(this._dismissTimers).forEach(id => this._clearDismissTimer(id));
      this._stack = [];
      this._render();
    },

    // A countdown runs only while its notice can be pressed. Under a modal
    // dialog the notices are inert, so every countdown waits for the last
    // dialog to close. The modal layer marks <body> while one is open; that
    // mark is the one record of it, so it is what this reads and watches.
    // While the lock's screen covers the dashboard nothing can be measured either, and the
    // page keeps its room, so the owner comes back to where they were.
    _dialogOpen() {
      return Boolean(document.body && document.body.classList.contains('has-managed-dialog')) || isDashboardCovered(document, window);
    },

    _watchDialogs() {
      if (this._dialogWatch || !document.body || typeof MutationObserver !== 'function') return;
      // Both answers are safe to give again, so any change to the classes
      // can be answered with the mark as it stands.
      this._dialogWatch = new MutationObserver(() => {
        if (this._dialogOpen()) this._holdAll();
        else this._releaseHeld();
        // A key can change them too. Only a dialog that opens or closes moves the notices.
        if (this._dialogOpen() !== (this._waits === 'dialog')) this._look();
      });
      this._dialogWatch.observe(document.body, { attributes: true, attributeFilter: ['class'] });
      this._dialogWatch.observe(document.documentElement, { attributes: true, attributeFilter: ['data-dashboard-covered'] });
    },

    // The notices stand at the foot of the page, over whatever is pinned there: the
    // dock, a move notice, a save bar. What that is differs by view, so it is measured
    // and not listed. At the top they would cover controls no scrolling can free.
    _measures() {
      return typeof document.elementsFromPoint === 'function';
    },

    // One that comes, or says something new, is the newest.
    _say(n) {
      if (!this._stack.includes(n)) this._stack.push(n);
      this._said = (this._said || 0) + 1;
      Object.assign(n, { at: this._said, news: true });
      // What it says now has all of its time, from when it can be seen.
      this._hold(n.id);
      this._came = true;
    },

    // What each one takes, on a copy out of sight that is gone again at once. So where they
    // go is decided with their own heights, and nothing is drawn that has no place. The
    // frame is as wide as the notices, and as high as the window.
    _sizes() {
      if (!this._frame) {
        this._frame = document.createElement('div');
        this._frame.className = 'notification-center notification-center--sizes';
        this._frame.inert = true;
        this._frame.setAttribute('aria-hidden', 'true');
        document.body.appendChild(this._frame);
      }
      this._order().slice(0, 2).forEach((n) => {
        const copy = this._createCard(this._windowCopy(n));
        copy.querySelectorAll('[id]').forEach((el) => el.removeAttribute('id'));
        this._frame.appendChild(copy);
        n.tall = copy.offsetHeight;
        this._releaseCard(copy);
      });
    },

    // While a view transition runs, the browser finds only the page itself at every point. It
    // does below the end of a short view too, so this asks where the view is.
    _changing() {
      const { top, left, width } = document.body.getBoundingClientRect();
      return document.elementsFromPoint(left + width / 2, Math.max(0, top) + 1)[0] === document.documentElement;
    },

    // What is pinned to the foot of the window at a point: its top edge, and whether it
    // stays there as the page scrolls. Null if nothing is.
    _pinnedAt(x, y, high, near) {
      const el = document.elementsFromPoint(x, y).find((one) => !this._container.contains(one));
      if (!el) return null;
      const stays = (one) => Boolean(one) && (window.getComputedStyle(one).position === 'fixed' || stays(one.parentElement));
      // In a pinned sheet that is too tall to stand over, it is the part of it that doesn't
      // scroll, if it is `near`.
      let part = el;
      let scrolls = false;
      for (let at = el; at && at !== document.body && at !== document.documentElement; at = at.parentElement) {
        const { position, bottom, overflowY } = window.getComputedStyle(at);
        // A heading that sticks to the top passes here too, and isn't pinned here.
        if (position === 'fixed' || (position === 'sticky' && bottom !== 'auto')) {
          const box = at.getBoundingClientRect();
          if (box.height < high * 0.4) return { top: box.top, stays: stays(at) };
          const inner = part.getBoundingClientRect();
          if (near && part !== at && !scrolls && inner.height < high * 0.4) return { top: inner.top, stays: stays(at) };
        }
        if (overflowY === 'auto' || overflowY === 'scroll') scrolls = true;
        part = at;
      }
      return null;
    },

    // The top edge of all that is pinned where notices `reach` high would stand, and of what
    // stays there as the page scrolls. Null while a view is changing.
    _foot(reach, { left, right, bottom: high }) {
      let line = high;
      let still = high;
      for (let i = 0; i < 6; i += 1) {
        // Pinned things can stand a little apart from each other, and clear of a
        // device's own bar at the bottom. A save bar rises with the page's end, so it is
        // looked for as high up as the notices would reach.
        const ups = [2, 14, 26, 38, 50, 62];
        for (let up = 86; up < reach + 8; up += 24) ups.push(up);
        // Their own top edge, 8 px from the foot, or a bar that only just reaches it is missed.
        ups.push(reach + 8);
        const found = ups.flatMap((up) => Array.from({ length: 9 }, (_, n) => (
          this._pinnedAt(left + (right - left) * (0.02 + 0.12 * n), line - up, high, up <= 62))));
        const pinned = found.filter(Boolean);
        still = Math.min(still, ...pinned.filter((one) => one.stays).map((one) => one.top));
        const next = Math.min(line, ...pinned.map((one) => one.top));
        if (next > line - 1) break;
        line = next;
      }
      return { line, still };
    },

    // Where these would stand now, over what is pinned. Null while that can't be seen.
    _stand(set) {
      // What comes or goes down there moves no notice from under the pointer.
      const held = this._pointed() ? this._at : null;
      if (!held && this._changing()) return null;
      const frame = this._frame.getBoundingClientRect();
      const { left, right, top, bottom: high } = frame;
      const root = window.getComputedStyle(document.documentElement);
      const rem = parseFloat(root.fontSize) || 16;
      // They take seven tenths of the height there is at most, and a longer text scrolls.
      const most = (line) => Math.min(line - top - 8, Math.max(7 * rem, (line - top) * 0.7));
      const tall = set.reduce((sum, n) => sum + n.tall + 8, -8);
      const reach = Math.min(tall, most(high));
      const { line, still } = held ? { line: high - held.foot, still: high - held.still } : this._foot(reach, frame);
      this._span = Math.max(this._span, high - line + reach + 8);
      // A device's own bar is at the foot too.
      const own = parseFloat(root.getPropertyValue('--app-dock-safe-bottom')) || 0;
      const bottom = high - Math.max(high - line, own) - 8;
      const height = Math.min(tall, most(line));
      return {
        left, right, bottom, height, top: bottom - height, line, free: line - top, most: most(line),
        foot: high - line,
        still: high - still,
        // At the page's end all of it is above that much. What rises with it takes none.
        room: Math.max(high - still, own) + reach + 16,
        // Anywhere else, such as in a pane with a save bar, they stand above that too.
        clear: Math.max(high - line, own) + reach + 16,
      };
    },

    // Which notices show, and where: the newest two, or one in a low window. They wait while
    // a dialog is open, as its buttons are down there, and while they would stand over what
    // the keyboard is in. The page moves for them only when one comes, or when the focus
    // does. A look now and then can only take them away: moving the page then would take it
    // from the owner.
    _place() {
      const drawn = this._stack.filter((n) => this._card(n.id));
      if (!this._stack.length || !this._measures()) {
        this._was = null;
        this._at = null;
        this._giveRoom(null);
        this._show(this._order().slice(0, 2), null);
        return;
      }
      // There they are inert, and one of them can get the focus back when it closes, so they
      // are only out of sight. The page keeps the room it had.
      if (this._dialogOpen()) {
        this._show(drawn, 'dialog');
        return;
      }
      this._sizes();
      this._span = 0;
      const field = document.activeElement;
      const typing = Boolean(field && (field.isContentEditable || field.tagName === 'TEXTAREA'
        || (field.tagName === 'INPUT' && !/^(button|checkbox|color|file|image|radio|range|reset|submit)$/.test(field.type))));
      const used = Boolean(field && field !== document.body && !this._container.contains(field) && (typing || field.matches(':focus-visible')));
      const view = window.visualViewport;
      const use = { field, typing, used, from: view ? view.offsetTop : 0 };
      // After a dialog or a keyboard, the control is looked at afresh.
      if (this._waits === 'dialog' || this._waits === 'keyboard') this._was = null;
      const [first, second] = this._order();
      const sets = [[first]];
      if (second) {
        sets.unshift([first, second]);
        // Where the newest has no place, the other may have one.
        sets.push([second]);
      }
      let why = null;
      let at = null;
      let set = null;
      let makesWay = false;
      for (set of sets) {
        at = this._stand(set);
        // What is pinned can't be seen while a view changes, so all stays as it was.
        if (!at) {
          this._show(this._showing.filter((n) => this._stack.includes(n)), this._waits);
          return;
        }
        if (set.length > 1 && at.free < 560) continue;
        if (typing && view && use.from + view.height < at.line - 1) why = 'keyboard';
        else if (at.line - use.from < 96 || (typing && at.top - use.from < 112)) why = 'low';
        else {
          const fits = this._fits(set, at, use);
          why = fits ? null : 'control';
          at = fits || at;
        }
        if (!why) break;
        makesWay = true;
      }
      this._came = false;
      this._was = used ? { el: field, top: field.getBoundingClientRect().top, under: why === 'control' || this._isUnder(field, at) } : null;
      if (!why) {
        this._at = at;
        const { style } = document.documentElement;
        style.setProperty('--notice-foot', `${Math.max(0, Math.round(at.foot))}px`);
        style.setProperty('--notice-most', `${Math.floor(at.most)}px`);
      }
      this._giveRoom(why ? null : at);
      this._show(why ? drawn : set, why, makesWay);
    },

    // Whether they can stand there: not over what the keyboard is in, a field or a control
    // it has reached. Where they are then, or null. If one has just come, or the focus is new
    // there, the page is moved. What the owner scrolled under them stays there.
    _fits(set, at, use) {
      const { field, typing, from } = use;
      if (!use.used || !this._isUnder(field, at)) return at;
      const { top, height } = field.getBoundingClientRect();
      // The view itself, or a list with things to press in it or that scrolls. No place is
      // clear of that. Anything else is a control too tall for the window, with its words
      // under them, and they wait.
      if (height > at.top - from) {
        const list = field.querySelector('a[href], button, input, select, textarea, [tabindex]')
          || (field.scrollHeight > field.clientHeight && /auto|scroll/.test(window.getComputedStyle(field).overflowY));
        return typing || height <= 112 || !list ? null : at;
      }
      const was = this._was?.el === field ? this._was : null;
      const moved = Boolean(was) && Math.abs(top - was.top) >= 1;
      if (!was || (this._came && !moved && (!was.under || this._waits))) return this._bringClear(set, at, use);
      // Not what they type in, though, nor what something else at the foot has pushed them over.
      return typing || this._waits || !(was.under || moved) ? null : at;
    },

    // Scrolls the page until the control is clear of them. Where nothing does that, all is
    // where it was.
    _bringClear(set, at, { field, typing, from }) {
      // Room first, or the last things on the page couldn't be scrolled clear.
      this._giveRoom(at);
      const page = document.scrollingElement;
      const around = [];
      for (let el = field.parentElement; el; el = el.parentElement) if (el !== page) around.push(el);
      const panes = around.filter((el) => /auto|scroll/.test(window.getComputedStyle(el).overflowY));
      const places = [...around, page].filter(Boolean).map((el) => [el, el.scrollTop]);
      let heard = page?.scrollTop;
      let over = true;
      const see = () => {
        // A pane can size itself by the page's scroll. It hears of it now, not a frame
        // later, when it would take the control back under them.
        if (page && page.scrollTop !== heard) {
          heard = page.scrollTop;
          window.dispatchEvent(new Event('scroll'));
        }
        at = this._stand(set) || at;
        const { top } = field.getBoundingClientRect();
        over = this._isUnder(field, at) || top < from || panes.some((el) => top < el.getBoundingClientRect().top);
      };
      const back = () => {
        places.forEach(([el, top]) => { if (el.scrollTop !== top) el.scrollTop = top; });
        see();
      };
      field.scrollIntoView({ block: 'nearest', behavior: 'instant' });
      see();
      // A browser can count the room above them a moment late, or take a pane to its end
      // where the page would do. The page again, as a save bar can have come with it. One
      // that rises as the page does gets no nearer: that would take somebody who is
      // typing a long way.
      if (over) back();
      let last = Infinity;
      for (const el of [page, ...panes.slice().reverse(), page]) {
        if (!over || !el) continue;
        const by = Math.ceil(field.getBoundingClientRect().bottom - at.top + 8);
        if (typing && el === page && by >= last) break;
        if (el === page) last = by;
        el.scrollTop += by;
        see();
      }
      if (!over) return at;
      back();
      return null;
    },

    // These, or why none: a dialog, a phone's keyboard, too little height, or the control in
    // use. The ones that are drawn stay on the page then, out of sight.
    _show(set, why, makesWay = false) {
      const away = Boolean(this._waits);
      this._showing = set;
      this._container.querySelectorAll('.notification-card').forEach((card) => {
        const id = Number(card.getAttribute('data-id'));
        if (card.classList.contains('notification-card--dismissing') || set.some((n) => n.id === id)) return;
        // One that nobody sees, or that makes way for the control in use, goes at once.
        if (away || (makesWay && this._stack.some((n) => n.id === id))) this._releaseCard(card);
        else this._leave(card);
      });
      this._waits = why;
      if (Boolean(why) !== away) {
        // A card is read out when it comes into a region that is there already. So one that
        // had to wait is drawn a moment after the others can be seen again.
        clearTimeout(this._settles);
        this._settles = why ? null : setTimeout(() => { this._settles = null; }, 100);
        if (why) this._holdAll();
      }
      this._container.classList.toggle('notification-center--waits', why === 'dialog');
      this._container.classList.toggle('notification-center--away', Boolean(why) && why !== 'dialog');
    },

    // How much of the window's foot the page's end and the keyboard's focus stay clear of,
    // and how much of a panel that scrolls by itself they cover. Where the owner has scrolled
    // into that, taking it away would move everything under the pointer. There it stays until
    // they have scrolled back, or left.
    _giveRoom(at) {
      const { style } = document.documentElement || {};
      // Behind the lock's screen nothing has a place. The owner comes back to where they were.
      if (!style?.setProperty || isDashboardCovered(document, window)) return;
      // What is scrolled into view stops above them. That moves nothing by itself.
      style.setProperty('--notice-clear', `${Math.ceil(at?.clear || 0)}px`);
      const moves = (el, less) => el && el.scrollTop > 0 && el.scrollHeight - el.clientHeight - el.scrollTop < less;
      this._panels = 0;
      document.querySelectorAll('.notice-room').forEach((el) => {
        const had = parseFloat(el.style.getPropertyValue('--notice-over')) || 0;
        const over = at && this._isUnder(el, at) ? Math.ceil(el.getBoundingClientRect().bottom - at.top + 8) : 0;
        // A panel that is closed can still be scrolled to its end. It is hidden, or can't be seen.
        const stays = moves(el, had - over) && (el.checkVisibility?.({ visibilityProperty: true, opacityProperty: true }) ?? true);
        if (!stays && over !== had) el.style.setProperty('--notice-over', `${over}px`);
        this._panels += stays ? had : over;
      });
      const room = Math.ceil(at?.room || 0);
      const had = this._room || 0;
      if (room === had || moves(document.scrollingElement, had - room)) return;
      this._room = room;
      style.setProperty('--notice-room', `${room}px`);
    },

    // The height of the ones on their way out. It comes on top of what the others may take
    // (app.css), or those would get lower for as long as it lasts.
    _leaving() {
      const px = Array.from(this._container.querySelectorAll('.notification-card--dismissing')).reduce((sum, card) => sum + card.offsetHeight + 8, 0);
      document.documentElement?.style?.setProperty?.('--notice-leaving', `${px}px`);
      return px;
    },

    _isUnder(el, box) {
      const at = el.getBoundingClientRect();
      return at.bottom > box.top && at.top < box.bottom && at.right > box.left && at.left < box.right;
    },

    _card(id) {
      return Array.from(this._container?.querySelectorAll(`.notification-card[data-id="${id}"]`) || [])
        .find((card) => !card.classList.contains('notification-card--dismissing')) || null;
    },

    // The pointer is on it, or a finger is down on it. A finger that has gone leaves no
    // pointer behind, though the browser can say it is still there.
    _pointedAt(card) {
      if (!card) return false;
      const finger = this._finger ?? Boolean(window.matchMedia?.('(hover: none)')?.matches);
      return this._pressed === card || (!finger && card.matches(':hover'));
    },

    _pointed() {
      return this._stack.some((n) => this._pointedAt(this._card(n.id)));
    },

    // The one the owner is in comes first, then one under the pointer. While the pointer is on
    // one, the other stays too: what a press reaches there has to be what the owner saw.
    _claim(n) {
      const card = this._card(n.id);
      if (!card) return 0;
      if (card.matches(':focus-within')) return 3;
      if (this._pointedAt(card)) return 2;
      return this._pointed() ? 1 : 0;
    },

    _order() {
      return this._stack.map((n) => [this._claim(n), n])
        .sort(([a, one], [b, other]) => b - a || other.at - one.at).map(([, n]) => n);
    },

    // Where a new card goes: in the order they came, the newest at the foot. While the
    // pointer is on one it goes above them all, because they stand at the foot and one
    // that comes below pushes the others up.
    _before(n) {
      const cards = Array.from(this._container.querySelectorAll('.notification-card'));
      if (this._pointed()) return cards[0];
      return cards.find((card) => card._at > n.at) || null;
    },

    // All that decides where they stand, at a few points only. As long as it reads the same,
    // there is nothing to do.
    _glance() {
      const { left, right, top, bottom: high } = this._frame.getBoundingClientRect();
      const pinned = [];
      for (let up = 2; up <= this._span; up += 40) {
        // Their edges too: a move notice can reach under one of them, and no further.
        for (const part of [0.02, 0.5, 0.98]) pinned.push(this._pinnedAt(left + (right - left) * part, high - up, high, up <= 62)?.top);
      }
      const field = document.activeElement;
      const at = field?.getBoundingClientRect();
      const view = window.visualViewport;
      const page = document.scrollingElement;
      const panels = Array.from(document.querySelectorAll('.notice-room'), (el) => { const box = el.getBoundingClientRect(); return [box.top, box.bottom, box.left, box.right]; });
      return [pinned, panels, left, right, top, high, at?.top, at?.bottom, field?.matches?.(':focus-visible'), view?.offsetTop, view?.height,
        page?.scrollTop, page?.scrollHeight, this._container.getBoundingClientRect().height, this._pointed(), this._waits, this._changing()].join();
    },

    _look() {
      if (!this._container) return;
      const settled = this._seen && this._stack.length > 0 && !this._dialogOpen() && this._waits !== 'dialog' && !this._showing.some((n) => n.news || !this._card(n.id));
      if (settled && this._field === document.activeElement && this._glance() === this._seen && (this._same += 1) % 10) return;
      this._place();
      this._draw();
      this._same = 0;
      this._field = this._stack.length ? document.activeElement : null;
      this._seen = this._stack.length > 0 && this._frame && !this._came ? this._glance() : null;
    },

    // What is pinned changes with no word of it here: a view opens, an edit begins.
    // So it is looked at again for as long as a notice or its room is there, and only then.
    _watchFoot() {
      if (this._stack.length) this._watchDialogs();
      else this._field = null;
      const on = this._measures() && (this._stack.length > 0 || Boolean(this._room || this._panels));
      if (on === Boolean(this._footWatch)) return;
      if (!on) {
        clearInterval(this._footWatch);
        this._from = null;
      }
      this._footWatch = on ? setInterval(() => this._look(), 400) : null;
      const up = (event) => {
        // The browser takes the pointer of a finger that scrolls. Its touch goes on.
        if (event.type === 'pointercancel' && event.pointerType === 'touch') return;
        if (event.touches?.length) return;
        // After the click that follows. A finger's comes later, and lands on what is there by then.
        clearTimeout(this._lifts);
        if (this._pressed) this._lifts = setTimeout(() => { this._pressed = null; this._look(); }, event.pointerType === 'touch' || event.touches ? 400 : 0);
      };
      this._heard ||= Object.entries({
        keydown: (event) => {
          const was = document.activeElement;
          // The space bar presses until it is let go.
          if (event.key === ' ') this._pressed = was?.closest?.('.notification-card') || null;
          // A key in a field can scroll it, or make it longer.
          requestAnimationFrame(() => {
            const el = document.activeElement;
            if (el !== was || (el && this._container && this._isUnder(el, this._container.getBoundingClientRect()))) this._look();
          });
        },
        pointermove: (event) => {
          this._finger = event.pointerType === 'touch';
          // A mouse let go where the page didn't hear of it: outside the window, over a menu.
          if (event.buttons === 0) this._pressed = null;
        },
        pointerdown: (event) => {
          this._finger = event.pointerType === 'touch';
          clearTimeout(this._lifts);
          this._pressed = event.button > 0 ? null : event.target.closest?.('.notification-card') || null;
        },
        keyup: up,
        pointerup: up,
        pointercancel: up,
        touchend: up,
        touchcancel: up,
      });
      this._heard.forEach(([type, fn]) => (on ? document.addEventListener(type, fn, true) : document.removeEventListener(type, fn, true)));
    },

    // A button that is taken away leaves the focus on nothing. After a key it goes to the
    // next notice, or back to where the owner came from.
    _passFocus(card) {
      if (!card.contains(document.activeElement) || !document.activeElement.matches(':focus-visible')) return;
      const next = this._order().map((n) => this._card(n.id)).find(Boolean)?.querySelector('.notification-close')
        || (this._from?.isConnected ? this._from : document.getElementById('main-content'));
      next?.focus({ preventScroll: true });
    },

    _hold(id) {
      this._pauseDismissTimer(id);
      this._held.add(id);
    },

    _holdAll() {
      Object.keys(this._dismissTimers).forEach(id => this._hold(Number(id)));
    },

    // The last dialog has closed, or a card has been drawn: each waiting notice starts again
    // as a hover or focus ending starts it. While the pointer or focus is in it, it waits on.
    _releaseHeld() {
      Array.from(this._held).forEach(id => {
        const notif = this._stack.find(n => n.id === id);
        const card = this._card(id);
        if (!notif?.autoDismiss) this._held.delete(id);
        else if (!this._pointedAt(card) && !card?.matches(':focus-within')) this._startDismissTimer(notif);
      });
    },

    _startDismissTimer(notif) {
      this._watchDialogs();
      const card = this._card(notif.id);
      if (this._dialogOpen() || this._waits || !this._showing.includes(notif) || !card || notif.news) {
        this._hold(notif.id);
        return;
      }
      this._held.delete(notif.id);
      // Clear any existing timer for this notification
      if (this._dismissTimers[notif.id]) {
        clearTimeout(this._dismissTimers[notif.id]);
      }
      this._dismissTimers[notif.id] = setTimeout(() => {
        delete this._dismissTimers[notif.id];
        // Going would move the one under the pointer, so it has its time again.
        if (this._pointed()) this._startDismissTimer(notif);
        else this.dismiss(notif.id);
      }, notif.autoDismiss);

      // Reset the progress bar animation
      const bar = card.querySelector('.notification-countdown');
      if (bar) {
        bar.style.animation = 'none';
        // Force reflow to restart animation
        bar.offsetHeight;
        bar.style.animation = '';
        bar.style.animationDuration = notif.autoDismiss + 'ms';
      }
    },

    _pauseDismissTimer(id) {
      if (this._dismissTimers[id]) {
        clearTimeout(this._dismissTimers[id]);
        delete this._dismissTimers[id];
      }
      const bar = this._card(id)?.querySelector('.notification-countdown');
      if (bar) bar.style.animationPlayState = 'paused';
    },

    _clearDismissTimer(id) {
      if (this._dismissTimers[id]) {
        clearTimeout(this._dismissTimers[id]);
        delete this._dismissTimers[id];
      }
    },

    _normalizeButtons(buttons) {
      return Array.isArray(buttons)
        ? buttons
            .filter(button => button && button.label)
            .map(button => ({
              label: String(button.label),
              onClick: typeof button.onClick === 'function' ? button.onClick : null,
              dismiss: button.dismiss !== false
            }))
        : [];
    },

    _describeCopyId(notice) {
      const prefix = 'observe.describe:';
      if (notice?.app !== 'thinking' || notice.action !== '/app/thinking'
          || typeof notice.key !== 'string' || !notice.key.startsWith(prefix)) return null;
      const code = notice.key.slice(prefix.length);
      const messages = {
        provider_key_invalid: 'journal.window.describe.notification.blocked.provider.key.invalid',
        provider_key_missing: 'journal.window.describe.notification.blocked.provider.key.missing',
        chatgpt_sign_in_required: 'journal.window.describe.notification.blocked.chatgpt.sign.in.required',
        chatgpt_not_eligible: 'journal.window.describe.notification.blocked.chatgpt.not.eligible',
        confidential_access_ended: 'journal.window.describe.notification.blocked.confidential.access.ended',
      };
      return Object.hasOwn(messages, code) ? messages[code] : null;
    },

    // A copy, so that what a card does stays what it says when the notice changes.
    _windowCopy(notice) {
      const { _workKeys, ...copy } = notice;
      const message = this._describeCopyId(notice);
      return message ? {
        ...copy,
        title: window.JournalI18n.render('journal.window.describe.notification.blocked.title'),
        message: window.JournalI18n.render(message),
      } : copy;
    },

    _countBadge(count) {
      return count > 1 ? window.JournalI18n.render('journal.window.shared.app.notification.segments', [['count', String(count)]]) : null;
    },

    /**
     * Get count of active notifications
     * @returns {number}
     */
    count() {
      // Keyed notifications are deduped in _stack, so length is active groups
      // plus non-keyed cards rather than raw repeated events.
      return this._stack.length;
    },

    /**
     * Update existing notification
     * @param {number} id - Notification ID
     * @param {object} options - Fields to update
     */
    update(id, options) {
      const notif = this._stack.find(n => n.id === id);
      if (!notif) return;

      Object.assign(notif, options);
      notif.action = window.AppServices.sameOriginPath(notif.action);
      if (!Number.isFinite(notif.autoDismiss) || notif.autoDismiss <= 0) notif.autoDismiss = null;
      this._say(notif);
      this._render();
    },

    /**
     * Get notification history (most recent first)
     * @returns {Array} Array of notification objects
     */
    getHistory() {
      return this._history.map(notice => this._windowCopy(notice)).reverse();
    },

    /**
     * Add notification to history and persist
     * @private
     */
    _addToHistory(notif) {
      // Store minimal data for history (exclude runtime fields)
      const historyEntry = {
        app: notif.app,
        icon: notif.icon,
        title: notif.title,
        message: notif.message,
        action: notif.action,
        timestamp: notif.timestamp
      };

      if (this._describeCopyId(notif)) historyEntry.key = notif.key;
      this._history.push(historyEntry);

      // Cap at 10 items
      if (this._history.length > 10) {
        this._history = this._history.slice(-10);
      }

      writeSessionList(SESSION_NOTIFICATION_HISTORY_KEY, this._history);
    },

    // The card's own listeners are what keep it after it has left the page.
    _listen(card, type, fn, options) {
      card.addEventListener(type, fn, options);
      if (!card._handlers) card._handlers = [];
      card._handlers.push([type, fn, options]);
    },

    // The card's listeners close over the card. Take the references off before
    // it leaves, or the card stays in memory after it has gone.
    _releaseCard(card) {
      if (!card || card._released) return;
      card._released = true;
      const handlers = card._handlers;
      card._handlers = null;
      card._buttons = null;
      card._notice = null;
      if (handlers) handlers.forEach(([type, fn, options]) => card.removeEventListener(type, fn, options));
      card.onclick = null;
      // The close control's handler is an attribute, so clearing the property
      // is not enough. An attribute handler left on the card keeps the card.
      card.querySelectorAll('button').forEach((button) => {
        button.onclick = null;
        button.removeAttribute('onclick');
      });
      card.remove();
    },

    /**
     * Render notification cards
     * @private
     */
    _render() {
      if (!this._container) {
        this._container = document.getElementById('notification-center');
        if (!this._container) return;
        this._container.addEventListener('focusin', (event) => {
          if (event.relatedTarget && !this._container.contains(event.relatedTarget)) this._from = event.relatedTarget;
        });
      }
      this._seen = null;
      this._place();
      this._draw();
    },

    // Closed on the page: what it said goes. If the notice has said something new since that
    // press began, nobody has seen that yet, and it comes after it.
    _close(card, said) {
      const n = this._stack.find((one) => one.id === said.id);
      if (!n || n.at === said.at) {
        this.dismiss(said.id);
        return;
      }
      if (this._card(n.id) === card) this._leave(card);
      this._render();
    },

    // One that leaves goes where it stands. A key reaches nothing in it, but it still takes a
    // press: the second one of a double click would go to the page under it.
    _leave(card) {
      card.style.height = `${card.offsetHeight}px`;
      card.classList.add('notification-card--dismissing');
      this._passFocus(card);
      Array.from(card.children).forEach((part) => { part.inert = true; });
      ['href', 'tabindex'].forEach((name) => card.removeAttribute(name));
      card.onclick = null;
      this._leaving();
      let timer = 0;
      const leave = () => {
        clearTimeout(timer);
        // They stand at the foot, so its place carries only the ones above it.
        const cards = Array.from(this._container.querySelectorAll('.notification-card'));
        const above = cards.slice(0, Math.max(0, cards.indexOf(card)));
        if (!this._stack.some((n) => above.includes(this._card(n.id)) && this._pointedAt(this._card(n.id)))) {
          this._releaseCard(card);
          this._leaving();
          return;
        }
        // Its place closes up once that moves none from under the pointer.
        card.style.pointerEvents = 'none';
        timer = setTimeout(leave, 400);
      };
      // By the clock alone: the end of a button's own change of colour comes sooner, and
      // with less motion the fade is over at once.
      timer = setTimeout(leave, 250);
    },

    // Draws the ones that show and aren't there yet, and what the others say now.
    _draw() {
      this._showing.forEach((n) => {
        const card = this._container.querySelector(`.notification-card[data-id="${n.id}"]`);
        if (!card && !this._settles) {
          const made = this._createCard(this._windowCopy(n));
          made._at = n.at;
          this._container.insertBefore(made, this._before(n));
          n.news = false;
        } else if (card && n.news && card === this._card(n.id) && card !== this._pressed) {
          // Not under a press: that does what the notice said as the press began.
          this._updateCard(card, this._windowCopy(n));
          n.news = false;
        }
      });

      // Start timestamp updater if not already running
      if (this._showing.length > 0 && !this._updateInterval) {
        this._updateInterval = setInterval(() => this._updateTimestamps(), 60000);
      } else if (this._showing.length === 0 && this._updateInterval) {
        clearInterval(this._updateInterval);
        this._updateInterval = null;
      }
      this._watchFoot();
      this._stack.forEach((n) => {
        if (n.autoDismiss && !this._showing.includes(n)) this._hold(n.id);
      });
      if (!this._waits && !this._dialogOpen()) this._releaseHeld();
    },

    /**
     * Attach click handler to notification card
     * @private
     */
	    _attachClickHandler(card, n) {
	      if (!n.action) return;

	      card.onclick = (e) => {
	        // Ignore clicks on controls inside the card
	        if (e.target.closest('.notification-close, .notification-action')) {
	          return;
	        }

        // Prevent default for anchor tags
        if (card.tagName === 'A') {
          e.preventDefault();
        }

        // Navigate to the path
        if (!window.solRouter.navigate(n.action)) window.location.href = n.action;
	      };
	    },

	    _syncButtons(card, n) {
	      const footer = card.querySelector('.notification-footer');
	      // Drawn again only when they change: one of them can have the focus.
	      if (!footer || card._buttons === n.buttons) return;
	      const says = (list) => (list || []).map((button) => button.label).join('\n');
	      const same = card._buttons && says(card._buttons) === says(n.buttons);
	      card._buttons = n.buttons;
	      if (same) return;

	      let actionsEl = footer.querySelector('.notification-actions');
	      if (!n.buttons || n.buttons.length === 0) {
	        if (actionsEl) actionsEl.remove();
	        return;
	      }

	      if (!actionsEl) {
	        actionsEl = document.createElement('div');
	        actionsEl.className = 'notification-actions';
	        footer.appendChild(actionsEl);
	      }

	      actionsEl.replaceChildren();
	      n.buttons.forEach((button, idx) => {
	        const buttonEl = document.createElement('button');
	        buttonEl.type = 'button';
	        buttonEl.className = 'notification-action';
	        buttonEl.dataset.btn = String(idx);
	        buttonEl.textContent = button.label;
	        actionsEl.appendChild(buttonEl);
	      });

	      actionsEl.querySelectorAll('.notification-action').forEach((buttonEl) => {
	        buttonEl.onclick = (event) => {
	          event.preventDefault();
	          event.stopPropagation();
	          const said = card._notice;
	          const button = said?.buttons?.[Number(buttonEl.dataset.btn)];
	          if (!button) return;
	          if (button.onClick) {
	            button.onClick(said);
	          }
	          if (button.dismiss !== false) this._close(card, said);
	        };
	      });
	    },

	    /**
	     * Create a new notification card element
	     * @private
     */
    _createCard(n) {
      // Use anchor tag for semantic HTML when action exists
      const card = document.createElement(n.action ? 'a' : 'div');
      card.className = n.whole ? 'notification-card notification-card--whole' : 'notification-card';
      card.setAttribute('data-id', n.id);
      card.setAttribute('data-app', n.app);
      card._notice = n;

      if (n.action) {
        card.href = n.action;
      }

      const relativeTime = this._getRelativeTime(n.lastSeen || n.timestamp);
      card.innerHTML = `
        <div class="notification-header">
          <span class="notification-app-icon icon-slot" aria-hidden="true">${this._resolveIcon(n.icon)}</span>
          <span class="notification-app-name">${window.AppServices.escapeHtml(n.app)}</span>
          ${n.dismissible ? `<button type="button" class="notification-close" id="notification-close-${n.id}" aria-label="${window.AppServices.escapeHtml(window.JournalI18n.render('journal.window.chrome.console.action.close'))}" aria-labelledby="notification-close-${n.id} notification-title-${n.id}">×</button>` : ''}
        </div>
        <div class="notification-body">
          <div class="notification-title" id="notification-title-${n.id}">${window.AppServices.escapeHtml(n.title)}</div>
          ${n.message ? `<div class="notification-message">${window.AppServices.escapeHtml(n.message)}</div>` : ''}
          ${n.badge ? `<span class="notification-badge">${window.AppServices.escapeHtml(n.badge)}</span>` : ''}
	        </div>
	        <div class="notification-footer">
	          <span class="notification-time">${window.AppServices.escapeHtml(relativeTime)}</span>
	        </div>
	      `;
	      this._syncButtons(card, n);
	      this._syncTime(card, n);

	      // Attach click handler
	      this._attachClickHandler(card, n);
	      this._listen(card, 'click', (event) => {
	        if (!event.target.closest('.notification-close')) return;
	        // A card that links somewhere stays where it is.
	        event.preventDefault();
	        event.stopPropagation();
	        this._close(card, card._notice);
	      });

      // A later message under the same key can have a time where the first had none.
      const goOn = () => {
        const notif = this._stack.find((one) => one.id === n.id);
        if (notif?.autoDismiss) this._startDismissTimer(notif);
      };
      this._listen(card, 'mouseenter', () => this._pauseDismissTimer(n.id));
      this._listen(card, 'focusin', () => this._pauseDismissTimer(n.id));
      this._listen(card, 'mouseleave', () => { if (!card.matches(':focus-within')) goOn(); });
      this._listen(card, 'focusout', (e) => { if (!card.contains(e.relatedTarget) && !card.matches(':hover')) goOn(); });

      return card;
    },

    // One that goes by itself shows its time, and can be reached by Tab, which stops it.
    _syncTime(card, n) {
      const bar = card.querySelector('.notification-countdown');
      if (!n.autoDismiss) {
        bar?.remove();
        return;
      }
      card.setAttribute('tabindex', '0');
      if (bar) return;
      const made = document.createElement('div');
      made.className = 'notification-countdown';
      made.style.animationDuration = `${n.autoDismiss}ms`;
      if (this._held.has(n.id)) made.style.animationPlayState = 'paused';
      card.appendChild(made);
    },

    /**
     * Update existing notification card content
     * @private
     */
    _updateCard(card, n) {
      card._notice = n;
      const iconEl = card.querySelector('.notification-app-icon');
      if (iconEl) {
        iconEl.innerHTML = this._resolveIcon(n.icon);
      }

      // Update title
      const titleEl = card.querySelector('.notification-title');
      if (titleEl) {
        titleEl.textContent = n.title;
      }

      // Update message
      const messageEl = card.querySelector('.notification-message');
      if (n.message) {
        if (messageEl) {
          messageEl.textContent = n.message;
        } else {
          const bodyEl = card.querySelector('.notification-body');
          const newMessage = document.createElement('div');
          newMessage.className = 'notification-message';
          newMessage.textContent = n.message;
          bodyEl.insertBefore(newMessage, bodyEl.querySelector('.notification-badge'));
        }
      } else if (messageEl) {
        messageEl.remove();
      }

      // Update badge
      const badgeEl = card.querySelector('.notification-badge');
      if (n.badge) {
        if (badgeEl) {
          badgeEl.textContent = n.badge;
        } else {
          const bodyEl = card.querySelector('.notification-body');
          const newBadge = document.createElement('span');
          newBadge.className = 'notification-badge';
          newBadge.textContent = n.badge;
          bodyEl.appendChild(newBadge);
        }
      } else if (badgeEl) {
        badgeEl.remove();
      }

      // Update time
	      const timeEl = card.querySelector('.notification-time');
	      if (timeEl) {
	        timeEl.textContent = this._getRelativeTime(n.lastSeen || n.timestamp);
	      }
	      this._syncButtons(card, n);
	      this._syncTime(card, n);

      // Update action.
	      if (n.action) {
        if (card.tagName === 'A') {
          card.href = n.action;
        }

        // Recreate click handler with the new action.
        this._attachClickHandler(card, n);
      } else {
        card.style.cursor = 'default';
        card.removeAttribute('href');
        card.onclick = null;
      }
    },

    /**
     * Update timestamps on visible notifications
     * @private
     */
    _updateTimestamps() {
      const cards = this._container?.querySelectorAll('.notification-card');
      if (!cards) return;

      cards.forEach(card => {
        const id = parseInt(card.getAttribute('data-id'));
        const notif = this._stack.find(n => n.id === id);
        if (notif) {
          const timeEl = card.querySelector('.notification-time');
          if (timeEl) {
            timeEl.textContent = this._getRelativeTime(notif.timestamp);
          }
        }
      });
    },

    /**
     * Get relative time string
     * @private
     */
    _getRelativeTime(timestamp) {
      const seconds = Math.floor((Date.now() - timestamp) / 1000);
      if (seconds < 60) return window.JournalI18n.render('journal.window.transcripts.visible.text.now');
      const minutes = Math.floor(seconds / 60);
      if (minutes < 60) return window.JournalI18n.render('journal.window.transcripts.notice.age.minutes', [['count', String(minutes)]]);
      const hours = Math.floor(minutes / 60);
      if (hours < 24) return window.JournalI18n.render('journal.window.transcripts.notice.age.hours', [['count', String(hours)]]);
      const days = Math.floor(hours / 24);
      return window.JournalI18n.render('journal.window.transcripts.notice.age.days', [['count', String(days)]]);
    }
  },

  quietNotifs: (() => {
    const stored = readSessionList(SESSION_QUIET_NOTIFS_KEY);
    return {
      _notifs: stored,
      _unviewed: stored.length,
      _nextId: stored.length ? Math.max(...stored.map(n => n.id || 0)) + 1 : 1,

      add({ source, message, ts }) {
        const notif = { id: this._nextId++, source, message: message || '', ts: ts || Date.now() };
        this._notifs.push(notif);
        if (this._notifs.length > 20) this._notifs.shift();
        this._unviewed++;
        this._persist();
        this._updateBadge();
      },

      markViewed() {
        this._unviewed = 0;
        this._updateBadge();
      },

      unviewedCount() {
        return this._unviewed;
      },

      getAll() {
        return [...this._notifs].reverse();
      },

      _persist() {
        writeSessionList(SESSION_QUIET_NOTIFS_KEY, this._notifs);
      },

      _updateBadge() {
        window.refreshStatusLabel?.();
        window.updateStatusLabel?.();
        const badge = document.getElementById('quiet-notif-badge');
        if (!badge) return;
        if (this._unviewed > 0) {
          badge.textContent = String(this._unviewed);
          badge.style.display = 'flex';
        } else {
          badge.style.display = 'none';
        }
      }
    };
  })(),

  /**
   * Request browser notification permission
   * @returns {Promise<string>} Permission state
   */
  async requestNotificationPermission() {
    if (!('Notification' in window)) return 'denied';
    if (Notification.permission === 'granted') {
      try { installNoticeController(); } catch (_) {}
      return 'granted';
    }
    if (Notification.permission !== 'default') return Notification.permission;
    if (!noticePermissionRequest) {
      noticePermissionRequest = Promise.resolve(Notification.requestPermission()).finally(function () {
        noticePermissionRequest = null;
      });
    }
    const state = await noticePermissionRequest;
    if (state === 'granted') {
      try { installNoticeController(); } catch (_) {}
    }
    return state;
  },

  sameOriginPath(value) {
    if (typeof value !== 'string' || !value.startsWith('/')) return null;
    try {
      const url = new URL(value, window.location.origin);
      return url.origin === window.location.origin && !url.pathname.startsWith('//')
        ? url.pathname + url.search + url.hash : null;
    } catch (_) {
      return null;
    }
  },

  /**
   * Escape a value for HTML text or quoted attributes. Nullish values become ''.
   */
  escapeHtml(value) {
    return String(value ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;')
      .replace(/'/g, '&#39;');
  },

  /**
   * Render user-supplied markdown into sanitized HTML. Calls marked + DOMPurify.
   * Throws if `marked` or `DOMPurify` isn't loaded (shell is broken; fail loudly).
   */
  renderMarkdown(raw, { literalValues = false } = {}) {
    configureMarkdownSanitizer();
    const container = document.createElement('div');
    container.innerHTML = DOMPurify.sanitize(
      markdownParser.parse(String(raw || ''), { gfm: !literalValues }),
      { FORBID_TAGS: MARKDOWN_FORBIDDEN_TAGS }
    );

    // Code-built screen text keeps literal source-address text as evidence.
    if (literalValues) return container.innerHTML;

    // Replace autolink text with classified labels while keeping custom text
    const existingLinks = container.querySelectorAll ? container.querySelectorAll('a') : [];
    for (const link of existingLinks) {
      let text = (link.textContent || '').trim().replace(/%5C/gi, '\\');
      if (/^sol:\/\//i.test(text)) {
        const kind = classifySolReference(text) || 'source';
        link.textContent = kind;
      }
    }

    // Resolve supported journal references after sanitizing. Never rewrite code,
    // existing links, or unsupported references into guessed destinations.
    const walker = document.createTreeWalker(container, NodeFilter.SHOW_TEXT);
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    for (const node of nodes) {
      if (node.parentElement && node.parentElement.closest('a, code, pre')) continue;
      const text = node.textContent;
      const spans = findSolSourceSpans(text);
      if (spans.length === 0) continue;

      const classified = spans.map((s) => ({
        ...s,
        kind: classifySolReference(s.reference) || 'source'
      }));

      // Split classified spans into runs based on whether the gap between adjacent spans contains letters/digits
      const runs = [];
      let currentRun = [];
      for (let i = 0; i < classified.length; i++) {
        const item = classified[i];
        if (i === 0) {
          currentRun.push(item);
        } else {
          const gap = text.slice(classified[i - 1].end, item.start);
          if (/[a-zA-Z0-9]/.test(gap)) {
            runs.push(currentRun);
            currentRun = [item];
          } else {
            currentRun.push(item);
          }
        }
      }
      if (currentRun.length > 0) {
        runs.push(currentRun);
      }

      // For each run, determine the label for each item
      for (const run of runs) {
        const runCounts = {};
        for (const item of run) {
          runCounts[item.kind] = (runCounts[item.kind] || 0) + 1;
        }
        const runIndices = {};
        for (const item of run) {
          if (runCounts[item.kind] > 1) {
            runIndices[item.kind] = (runIndices[item.kind] || 0) + 1;
            item.label = `${item.kind} ${runIndices[item.kind]}`;
          } else {
            item.label = item.kind;
          }
        }
      }

      let cursor = 0;
      const fragment = document.createDocumentFragment();
      for (const item of classified) {
        if (item.start > cursor) {
          fragment.append(document.createTextNode(text.slice(cursor, item.start)));
        }
        const link = document.createElement('a');
        link.href = buildSolSourceHref(item.reference);
        link.textContent = item.label;
        fragment.append(link);
        cursor = item.end;
      }
      if (cursor < text.length) {
        fragment.append(document.createTextNode(text.slice(cursor)));
      }
      node.replaceWith(fragment);
    }
    return container.innerHTML;
  },

  findSolSourceSpans,
  buildSolSourceHref,
  classifySolReference,

  noticeAlerts: {
    create: function (env) { return createNoticeController(env); },
    install: function () { installNoticeController(); }
  },
};

// How long the trash keeps things, in every confirm that moves something there.
window.TrashDays = {
  /**
   * Ends `line`, the confirm's own sentence about the trash, with the owner's
   * setting. The line is true without it, so nothing is said when the setting
   * can't be read.
   */
  async sayIn(line) {
    const said = await this.said();
    if (line && said) line.append(` ${said}`);
  },
  async said() {
    const days = (await window.apiJson('/app/settings/api/trash/backups').catch(() => null))?.erase_after_days;
    return Number.isInteger(days) ? window.JournalI18n.render('journal.window.shared.app.trash.days', [
      ['quantity', window.JournalI18n.cardinalQuantity(days)], ['days', String(days)],
    ]) : '';
  },
};

// The owner's choice, in every confirm that erases now, to also remove what it
// erases from their backups. Shown only while backup is set up on this journal
// (on, paused or unreachable); unticked unless the trash setting ticks it.
window.BackupErase = {
  COPY: {
    labelOne: window.JournalI18n.render('journal.window.shared.app.window.explanation.also.remove.it.from.your.backups'),
    labelMany: window.JournalI18n.render('journal.window.shared.app.window.explanation.also.remove.them.from.your.backups'),
    hintOne: window.JournalI18n.render('journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a'),
    hintMany: window.JournalI18n.render('journal.window.shared.app.window.explanation.then.restoring.your.journal.from.a.variant2'),
    paused: window.JournalI18n.render('journal.window.shared.app.window.explanation.backup.is.paused.so.this.happens'),
    nextOne: window.JournalI18n.render('journal.window.shared.app.window.explanation.removing.it.from.your.backups.next'),
    nextMany: window.JournalI18n.render('journal.window.shared.app.window.explanation.removing.them.from.your.backups.next'),
    pausedOne: window.JournalI18n.render('journal.window.shared.app.window.explanation.removing.it.from.your.backups.once'),
    pausedMany: window.JournalI18n.render('journal.window.shared.app.window.explanation.removing.them.from.your.backups.once'),
    uncheckedOne: window.JournalI18n.render('journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your'),
    uncheckedMany: window.JournalI18n.render('journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your.many'),
  },
  _state: null,
  _at: 0,
  _seq: 0,
  _failed: false,

  /** Backup's state for the choice: { set_up, paused, setting }, or null. */
  async state() {
    if (this._state && Date.now() - this._at < 15000) return this._state;
    try {
      this._state = await window.apiJson('/app/settings/api/trash/backups');
      this._at = Date.now();
      this._failed = false;
    } catch (_) {
      // Not known is not "not set up": the confirm says so rather than
      // dropping the choice without a word. The next confirm asks again.
      this._state = null;
      this._failed = true;
    }
    return this._state;
  },

  /**
   * The checkbox row for a confirm erasing `count` things, or null when backup
   * isn't set up. Its starting value is the setting's. When backup's state
   * couldn't be read, a note saying this erase leaves the backups as they are.
   */
  async row(count) {
    const state = await this.state();
    if (!state && this._failed) {
      const note = document.createElement('p');
      note.className = 'backup-erase-choice-hint backup-erase-unchecked';
      note.textContent = count !== 1 ? this.COPY.uncheckedMany : this.COPY.uncheckedOne;
      return note;
    }
    if (!state || state.set_up !== true || state.available !== true) return null;
    const many = count !== 1;
    const C = this.COPY;
    const id = `backupEraseChoice${++this._seq}`;
    const label = document.createElement('label');
    label.className = 'backup-erase-choice';
    label.htmlFor = id;
    const box = document.createElement('input');
    box.type = 'checkbox';
    box.id = id;
    box.checked = state.setting === true;
    box.setAttribute('aria-describedby', `${id}Hint`);
    const words = document.createElement('span');
    const name = document.createElement('span');
    name.className = 'backup-erase-choice-label';
    name.textContent = many ? C.labelMany : C.labelOne;
    const hint = document.createElement('small');
    hint.className = 'backup-erase-choice-hint';
    hint.id = `${id}Hint`;
    hint.textContent = (many ? C.hintMany : C.hintOne) + (state.paused === true ? ` ${C.paused}` : '');
    // Said as the box is ticked: see warn().
    const warning = document.createElement('small');
    warning.className = 'backup-erase-choice-hint backup-erase-choice-warning';
    warning.setAttribute('role', 'status');
    words.append(name, hint, warning);
    label.append(box, words);
    label._backupErase = { box, warning, paused: state.paused === true, many, changed: false, leads: false, originals: null };
    box.addEventListener('change', () => {
      label._backupErase.changed = true;
      this.warn(label, label._backupErase.originals);
    });
    return label;
  },

  /**
   * What a row from row() adds, while it is ticked, about `originals`, the
   * confirm's EraseOriginals question or null.
   */
  warn(row, originals) {
    const held = row && row._backupErase;
    if (!held) return;
    held.originals = originals;
    const text = (held.box.checked && originals?.warns) || '';
    const appears = text && !held.warning.textContent;
    held.warning.textContent = text;
    // Ticked by the setting, the row can be out of sight below what the owner
    // is reading, so the question says it too until they change the box.
    if (held.leads) originals?.lead(held.box.checked && !held.changed);
    if (appears && held.changed) held.warning.scrollIntoView({ block: 'nearest' });
  },

  /** Whether a row from row() is ticked; false for no row. */
  chosen(row) {
    return Boolean(row && row._backupErase && row._backupErase.box.checked);
  },

  /** The receipt's clause when the choice was ticked, else ''. */
  receipt(row, count) {
    if (!this.chosen(row)) return '';
    const C = this.COPY;
    const many = count !== 1;
    if (row._backupErase.paused) return many ? C.pausedMany : C.pausedOne;
    return many ? C.nextMany : C.nextOne;
  },

  /**
   * Put the row at the end of `container` for a confirm erasing `count`
   * things; nothing when backup isn't set up. A confirm drawn again before
   * detach() keeps its box, with what the owner chose, and asks again when
   * backup's state couldn't be read.
   */
  async attach(container, count) {
    if (!container) return;
    const shown = container._backupEraseRow;
    if (shown && shown._backupErase) {
      container.append(shown);
      return;
    }
    const turn = (container._backupEraseTurn || 0) + 1;
    container._backupEraseTurn = turn;
    if (shown) shown.remove();
    container._backupEraseRow = null;
    const row = await this.row(count);
    if (!row || container._backupEraseTurn !== turn || !container.isConnected) return;
    container._backupEraseRow = row;
    if (row._backupErase) row._backupErase.leads = true;
    this.warn(row, container._backupEraseOriginals);
    container.append(row);
  },

  /** Forget the row `container` holds, when its step leaves erase. */
  detach(container) {
    if (!container) return;
    container._backupEraseTurn = (container._backupEraseTurn || 0) + 1;
    if (container._backupEraseRow) container._backupEraseRow.remove();
    container._backupEraseRow = null;
    container._backupEraseOriginals?.lead(false);
    container._backupEraseOriginals = null;
  },

  /** warn(), for the row `container` holds or is about to. */
  warnIn(container, originals) {
    if (!container) return;
    container._backupEraseOriginals = originals;
    this.warn(container._backupEraseRow, originals);
  },

  /** Whether the row `container` holds is ticked. */
  chosenIn(container) {
    return this.chosen(container && container._backupEraseRow);
  },

  /** The receipt's clause for the row `container` holds, else ''. */
  receiptIn(container, count) {
    return this.receipt(container && container._backupEraseRow, count);
  },

  /** Forget the cached state, after a change to backup or the setting. */
  forget() {
    this._state = null;
  },
};

// Original files already in the trash, for a confirm erasing what they came
// from: some are erased with it and some stay. The journal says which, asked
// for exactly what the confirm would erase, and the erase waits for its answer.
window.EraseOriginals = {
  COPY: {
    checking: window.JournalI18n.render('journal.window.shared.app.window.explanation.checking.the.trash.for.originals'),
    failed: window.JournalI18n.render('journal.window.shared.app.window.explanation.couldn.t.check.the.trash.for'),
    goesOne: window.JournalI18n.render('journal.window.settings.consent.trash.copy.originalsgoone.its.original.media.in.the.trash'),
    goesMany: window.JournalI18n.render('journal.window.settings.consent.trash.copy.originalsgomany.their.original.media.in.the.trash'),
    stays: window.JournalI18n.render('journal.window.shared.app.window.explanation.the.damaged.originals.stay.in.the.trash'),
    backups: window.JournalI18n.render('journal.window.shared.app.window.explanation.removal.from.your.backups.also.includes'),
    help: window.JournalI18n.render('journal.window.health.link.label.get.help'),
  },

  /**
   * Ask `url` about `body`, for a confirm erasing `count` things. Returns the
   * question: `node`, its place in the confirm, which it keeps up to date;
   * `ready`, whether the erase can go; `failed`; `warns`, what the backups
   * choice adds; lead(), whether `node` says that too; again(), to ask once
   * more; and drop(), when the confirm closes or asks another. `changed` is
   * called as any of these change. `words` replaces lines of COPY that wouldn't
   * be plain about what the confirm erases.
   */
  ask(url, body, count, changed = () => {}, words = {}) {
    const C = { ...this.COPY, ...words };
    const node = document.createElement('div');
    node.className = 'erase-originals';
    node.setAttribute('role', 'status');
    node.tabIndex = -1;
    // The request out now. One that is no longer the latest says nothing.
    let request = null;
    let ahead = null;
    const line = (text) => {
      const p = document.createElement('p');
      p.textContent = text;
      return p;
    };
    // What it says next can take the button the owner was on.
    const show = (...nodes) => {
      const held = node.contains(document.activeElement);
      node.replaceChildren(...nodes);
      ahead = null;
      if (held) node.focus();
    };
    const question = {
      node,
      ready: false,
      failed: false,
      warns: '',
      async again() {
        request?.abort();
        const asked = request = new AbortController();
        Object.assign(question, { ready: false, failed: false, warns: '' });
        show(line(C.checking));
        changed();
        try {
          const answer = await window.apiJson(url, {
            method: 'POST',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify(body),
            signal: asked.signal,
            // It changes nothing, so it can be given up on as a read is.
            bounds: window.READ_BOUNDS?.read,
          });
          if (typeof answer?.goes !== 'boolean' || typeof answer?.stays !== 'boolean') throw new Error('no answer about the originals');
          if (asked !== request) return;
          question.ready = true;
          question.warns = answer.stays ? C.backups : '';
          show(
            ...(answer.goes ? [line(count === 1 ? C.goesOne : C.goesMany)] : []),
            ...(answer.stays ? [line(C.stays)] : []),
          );
        } catch (error) {
          if (asked !== request) return;
          question.failed = true;
          show();
          node.innerHTML = window.SurfaceState.error({
            heading: C.failed,
            headingLevel: 'h4',
            retry: true,
            detail: error?.serverMessage !== undefined ? error : { rawDetail: error?.message, timestamp: Date.now() },
            // With reports off, help is still one press away.
            secondary: reportingEnabled() ? null : { label: C.help, href: 'https://support.solstone.app/' },
          });
          // `node` already says what changes in it.
          node.querySelector('[role="alert"]')?.removeAttribute('role');
          node.querySelector('.surface-state-retry').addEventListener('click', () => question.again());
          const help = node.querySelector('a.surface-state-secondary');
          if (help) {
            help.target = '_blank';
            help.rel = 'noopener noreferrer';
            help.setAttribute('data-solstone-outside', '');
          }
        }
        // They may have read past its place while it was asking.
        if (node.firstChild) node.scrollIntoView({ block: 'nearest' });
        changed();
      },
      lead(on) {
        const says = Boolean(on && question.warns);
        if (says === Boolean(ahead)) return;
        ahead?.remove();
        ahead = says ? line(question.warns) : null;
        if (!ahead) return;
        node.append(ahead);
        ahead.scrollIntoView({ block: 'nearest' });
      },
      drop() {
        request?.abort();
        request = null;
      },
    };
    question.again();
    return question;
  },
};

/**
 * Shared renderer for a facet's mark (chosen icon SVG, chosen emoji, or color
 * dot fallback) inside a soft facet-color chip. Used across Settings,
 * Activities, Home, Entities, and Agents.
 */
window.ConveyFacetMark = Object.freeze({
  kind(facet) {
    if (!facet || typeof facet !== 'object') return 'none';
    const svg = typeof facet.icon_svg === 'string' ? facet.icon_svg.trim() : '';
    if (svg.startsWith('<svg')) return 'icon';
    const emoji = typeof facet.emoji === 'string' ? facet.emoji.trim() : '';
    if (emoji) return 'emoji';
    const color = typeof facet.color === 'string' ? facet.color.trim() : '';
    if (color) return 'dot';
    return 'none';
  },

  apply(el, facet, size = 'sm', extraClass = '') {
    if (!el) return false;
    const k = this.kind(facet);
    const sz = size === 'lg' || size === 'md' ? size : 'sm';
    const extra = extraClass ? ` ${extraClass}` : '';
    el.setAttribute('aria-hidden', 'true');
    if (k === 'none') {
      el.className = `facet-mark facet-mark--${sz}${extra}`;
      el.textContent = '';
      el.hidden = true;
      return false;
    }
    const color = (facet.color || '').trim() || 'var(--orange)';
    el.hidden = false;
    el.className = `facet-mark facet-mark--${sz} facet-mark--${k}${extra}`;
    if (el.style && typeof el.style.setProperty === 'function') {
      el.style.setProperty('--fc', color);
    } else if (el.style) {
      el.style['--fc'] = color;
    }
    if (k === 'icon') {
      el.innerHTML = facet.icon_svg;
      const svgEl = el.querySelector && el.querySelector('svg');
      if (svgEl) {
        svgEl.setAttribute('aria-hidden', 'true');
        svgEl.removeAttribute('width');
        svgEl.removeAttribute('height');
      }
    } else if (k === 'emoji') {
      el.textContent = facet.emoji.trim();
    } else {
      el.textContent = '';
    }
    return true;
  },

  node(facet, size = 'sm', extraClass = '') {
    if (this.kind(facet) === 'none') return null;
    const el = document.createElement('span');
    this.apply(el, facet, size, extraClass);
    return el;
  },

  html(facet, size = 'sm', extraClass = '') {
    const k = this.kind(facet);
    if (k === 'none') return '';
    const esc = (v) => window.AppServices.escapeHtml(v);
    const sz = size === 'lg' || size === 'md' ? size : 'sm';
    const extra = extraClass ? ` ${esc(extraClass)}` : '';
    const color = esc((facet.color || '').trim() || 'var(--orange)');
    const cls = `facet-mark facet-mark--${sz} facet-mark--${k}${extra}`;
    if (k === 'icon') {
      const svg = facet.icon_svg.trim().replace(
        /^<svg\b([^>]*)>/i,
        (_, attrs) => `<svg${attrs.replace(/\s+(?:width|height)="[^"]*"/gi, '')}>`
      );
      return `<span class="${cls}" aria-hidden="true" style="--fc:${color}">${svg}</span>`;
    }
    if (k === 'emoji') {
      return `<span class="${cls}" aria-hidden="true" style="--fc:${color}">${esc(facet.emoji.trim())}</span>`;
    }
    return `<span class="${cls}" aria-hidden="true" style="--fc:${color}"></span>`;
  },
});

function installHostDropController() {
  const contract = window.solstoneImportContract;
  if (!contract || !contract.drop || !contract.event || !contract.pick || !contract.capability) return;
  if (typeof window.addEventListener !== 'function') return;

  const HANDOFF_VALID_ID = /^[0-9]{8}_[0-9]{6}$/;
  const HANDOFF_DEVICE_NOUNS = new Set(['iphone', 'ipad', 'phone', 'mac', 'PC', 'computer']);
  const MAX_REFUSED_LINES = 6;
  const DELIVERED_DISMISS_MS = 8000;
  const trackedItems = new Map();
  const batches = new Map();

  function t(id, args) {
    if (!window.JournalI18n || typeof window.JournalI18n.render !== 'function') return id;
    return window.JournalI18n.render(id, args || []);
  }

  function cardinal(count) {
    if (window.JournalI18n && typeof window.JournalI18n.cardinalQuantity === 'function') {
      return window.JournalI18n.cardinalQuantity(count);
    }
    return count === 1 ? 'one' : 'other';
  }

  function importHost() {
    const host = window[contract.capability];
    if (!host || typeof host.send !== 'function') return null;
    if (host.version !== contract.version) return null;
    if (!Array.isArray(host.types) || !host.types.includes(contract.pick)) return null;
    return host;
  }

  function navigateTo(path) {
    const safe = window.AppServices.sameOriginPath(path) || '/app/import/';
    if (!window.solRouter || typeof window.solRouter.navigate !== 'function' || !window.solRouter.navigate(safe)) {
      window.location.href = safe;
    }
  }

  function importsAppName() {
    return t('journal.window.import.strings.imports.imports');
  }

  function fileCountLabel(count) {
    return t('journal.window.import.detail.count.files', [
      ['quantity', cardinal(count)],
      ['count', String(count)],
    ]);
  }

  function validImportId(value) {
    return typeof value === 'string' && HANDOFF_VALID_ID.test(value) ? value : null;
  }

  function isReviewRequired(detail, importId) {
    return detail.state === 'attention' && Boolean(importId) && (
      detail.review_required === true
      || (detail.reason_code === 'import_preview_required'
        && typeof detail.kind === 'string'
        && (detail.kind === 'body_confirmation_required'
          || detail.kind === 'confirmation_required'
          || detail.kind.endsWith('_confirmation_required')))
    );
  }

  function sendingMessage(deviceNoun) {
    if (typeof deviceNoun === 'string' && HANDOFF_DEVICE_NOUNS.has(deviceNoun)) {
      return t('journal.window.import.ox.tray.sending.device', [['device', deviceNoun]]);
    }
    return t('journal.window.import.ox.tray.sending.generic');
  }

  function importViewActive() {
    const tray = document.getElementById('handoffStatus');
    if (!tray) return false;
    const listView = document.getElementById('importListView');
    if (listView && (listView.hidden || listView.style?.display === 'none')) return false;
    return true;
  }

  function addTileModalActive() {
    return Boolean(document.querySelector('[data-modal-kind="add"]'));
  }

  function newRequestId() {
    if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
      return crypto.randomUUID();
    }
    return `drop-${Date.now()}-${Math.random().toString(36).slice(2)}`;
  }

  function dismissNotif(id) {
    if (id != null && window.AppServices?.notifications?.dismiss) {
      window.AppServices.notifications.dismiss(id);
    }
  }

  function isNotifOpen(id) {
    return id != null && Boolean(window.AppServices?.notifications?.isOpen?.(id));
  }

  function showItemCard(entry, forceOpen) {
    const notifications = window.AppServices && window.AppServices.notifications;
    if (!notifications || typeof notifications.show !== 'function') return;
    if (!forceOpen && entry.notifId != null && !isNotifOpen(entry.notifId)) return;

    const app = importsAppName();
    const key = `host-drop-item:${entry.item}`;
    const name = entry.name ? String(entry.name) : '';

    if (entry.state === 'attention' && entry.reviewRequired && entry.importId) {
      const target = `/app/import/${encodeURIComponent(entry.importId)}`;
      const detail = t('journal.window.import.ox.tray.review.detail');
      entry.notifId = notifications.show({
        app,
        key,
        icon: 'mailbox',
        title: t('journal.window.import.ox.tray.review.heading'),
        message: name ? `${name}\n${detail}` : detail,
        action: target,
        buttons: [{ label: t('journal.window.import.ox.tray.review.action'), onClick: () => navigateTo(target) }],
        dismissible: true,
        autoDismiss: null,
        whole: true,
      });
      return;
    }

    if (entry.state === 'attention') {
      const reason = (entry.reason && String(entry.reason).trim()) || t('journal.window.import.handoff.refused');
      const hint = t(
        entry.retryable === false
          ? 'journal.window.import.ox.tray.attention.remove'
          : 'journal.window.import.ox.tray.attention.retryable'
      );
      entry.notifId = notifications.show({
        app,
        key,
        icon: 'triangle-alert',
        title: name || t('journal.window.import.ox.tray.attention.badge'),
        message: `${reason}\n${hint}`,
        action: '/app/import/',
        buttons: [{ label: t('journal.window.import.ox.tray.view.import'), onClick: () => navigateTo('/app/import/') }],
        dismissible: true,
        autoDismiss: null,
        whole: true,
      });
      return;
    }

    if (entry.state === 'delivered') {
      const target = entry.importId ? `/app/import/${encodeURIComponent(entry.importId)}` : '/app/import/';
      entry.notifId = notifications.show({
        app,
        key,
        icon: 'circle-check',
        title: name
          ? t('journal.window.import.handoff.delivered', [['name', name]])
          : t('journal.window.import.ox.tray.in.journal'),
        message: t('journal.window.import.ox.tray.in.journal'),
        action: target,
        buttons: [{ label: t('journal.window.import.ox.tray.view.import'), onClick: () => navigateTo(target) }],
        dismissible: true,
        autoDismiss: DELIVERED_DISMISS_MS,
        whole: true,
      });
      return;
    }

    const isSending = entry.state === 'uploading';
    entry.notifId = notifications.show({
      app,
      key,
      icon: isSending ? 'refresh-cw' : 'mailbox',
      title: name
        ? t(isSending ? 'journal.window.import.handoff.sending' : 'journal.window.import.handoff.waiting', [['name', name]])
        : t('journal.window.import.ox.tray.heading'),
      message: isSending ? sendingMessage(entry.deviceNoun) : t('journal.window.import.ox.tray.waiting'),
      action: '/app/import/',
      buttons: [{ label: t('journal.window.import.ox.tray.view.import'), onClick: () => navigateTo('/app/import/') }],
      dismissible: true,
      autoDismiss: null,
      whole: true,
    });
  }

  function finishBatchIfSettled(batch) {
    const entries = batch.itemIds.map((id) => trackedItems.get(id)).filter(Boolean);
    const hasInFlight = entries.some((entry) => entry.state === 'waiting' || entry.state === 'uploading');
    if (hasInFlight) return;
    for (const entry of entries) {
      if (entry.state === 'delivered' || (entry.state === 'attention' && !entry.reviewRequired)) {
        trackedItems.delete(entry.item);
      }
    }
    batches.delete(batch.id);
  }

  function showBatchCard(batch, forceOpen) {
    const notifications = window.AppServices && window.AppServices.notifications;
    if (!notifications || typeof notifications.show !== 'function') return;

    const entries = batch.itemIds.map((id) => trackedItems.get(id)).filter(Boolean);
    const inFlight = entries.filter((entry) => entry.state === 'waiting' || entry.state === 'uploading');
    const delivered = entries.filter((entry) => entry.state === 'delivered');
    const app = importsAppName();
    const key = `host-drop-batch:${batch.id}`;

    if (inFlight.length > 0) {
      if (!forceOpen && batch.notifId != null && !isNotifOpen(batch.notifId)) return;
      const uploading = inFlight.find((entry) => entry.state === 'uploading');
      batch.notifId = notifications.show({
        app,
        key,
        icon: uploading ? 'refresh-cw' : 'mailbox',
        title: fileCountLabel(entries.length),
        message: uploading ? sendingMessage(uploading.deviceNoun) : t('journal.window.import.ox.tray.waiting'),
        action: '/app/import/',
        buttons: [{ label: t('journal.window.import.ox.tray.view.import'), onClick: () => navigateTo('/app/import/') }],
        dismissible: true,
        autoDismiss: null,
        whole: true,
      });
      return;
    }

    if (delivered.length > 0) {
      const target = delivered.length === 1 && delivered[0].importId
        ? `/app/import/${encodeURIComponent(delivered[0].importId)}`
        : '/app/import/';
      batch.notifId = notifications.show({
        app,
        key,
        icon: 'circle-check',
        title: fileCountLabel(delivered.length),
        message: t('journal.window.import.ox.tray.in.journal'),
        action: target,
        buttons: [{ label: t('journal.window.import.ox.tray.view.import'), onClick: () => navigateTo(target) }],
        dismissible: true,
        autoDismiss: DELIVERED_DISMISS_MS,
        whole: true,
      });
      finishBatchIfSettled(batch);
      return;
    }

    dismissNotif(batch.notifId);
    batch.notifId = null;
    finishBatchIfSettled(batch);
  }

  function showRefusedCard(refusedList) {
    const notifications = window.AppServices && window.AppServices.notifications;
    if (!notifications || typeof notifications.show !== 'function' || !refusedList.length) return;

    const app = importsAppName();
    if (refusedList.length === 1) {
      const one = refusedList[0] || {};
      const name = typeof one.name === 'string' ? one.name.trim() : '';
      const reason = typeof one.reason === 'string' && one.reason.trim()
        ? one.reason.trim()
        : t('journal.window.import.handoff.refused');
      notifications.show({
        app,
        icon: 'triangle-alert',
        title: name || t('journal.window.import.ox.tray.attention.badge'),
        message: reason,
        dismissible: true,
        autoDismiss: null,
        whole: true,
      });
      return;
    }

    const shown = refusedList.slice(0, MAX_REFUSED_LINES);
    const lines = shown.map((item) => {
      const name = typeof item?.name === 'string' ? item.name.trim() : '';
      const reason = typeof item?.reason === 'string' && item.reason.trim()
        ? item.reason.trim()
        : t('journal.window.import.handoff.refused');
      return name ? `${name}: ${reason}` : reason;
    });
    const extra = refusedList.length - shown.length;
    if (extra > 0) {
      lines.push(t('journal.window.home.status.import.more.count', [
        ['quantity', cardinal(extra)],
        ['count', String(extra)],
      ]));
    }
    notifications.show({
      app,
      icon: 'triangle-alert',
      title: `${t('journal.window.import.ox.tray.attention.badge')} · ${fileCountLabel(refusedList.length)}`,
      message: lines.join('\n'),
      dismissible: true,
      autoDismiss: null,
      whole: true,
    });
  }

  function showOutcomeNotice(outcome, reasonText) {
    const notifications = window.AppServices && window.AppServices.notifications;
    if (!notifications || typeof notifications.show !== 'function') return;

    let fallbackId = 'journal.window.import.handoff.refused';
    if (outcome === 'busy') fallbackId = 'journal.window.import.handoff.busy';
    else if (outcome === 'cancelled') fallbackId = 'journal.window.import.handoff.cancelled';
    const message = (typeof reasonText === 'string' && reasonText.trim()) || t(fallbackId);
    notifications.show({
      app: importsAppName(),
      icon: 'triangle-alert',
      title: t('journal.window.import.ox.tray.attention.badge'),
      message,
      dismissible: true,
      autoDismiss: null,
      whole: true,
    });
  }

  function handlePickReply(id, reply) {
    if (!reply || reply.id !== id) {
      showOutcomeNotice('refused', '');
      return;
    }
    const items = Array.isArray(reply.items) ? reply.items.filter((item) => item && item.item) : [];
    const refused = Array.isArray(reply.refused) ? reply.refused : [];

    if (items.length === 1) {
      const raw = items[0];
      const key = String(raw.item);
      const entry = {
        item: key,
        name: typeof raw.name === 'string' ? raw.name : '',
        state: 'waiting',
        importId: null,
        reviewRequired: false,
        reason: '',
        retryable: true,
        deviceNoun: null,
        batchId: null,
        notifId: null,
      };
      trackedItems.set(key, entry);
      if (!importViewActive()) showItemCard(entry, true);
    } else if (items.length > 1) {
      const batch = { id, itemIds: [], notifId: null };
      for (const raw of items) {
        const key = String(raw.item);
        batch.itemIds.push(key);
        trackedItems.set(key, {
          item: key,
          name: typeof raw.name === 'string' ? raw.name : '',
          state: 'waiting',
          importId: null,
          reviewRequired: false,
          reason: '',
          retryable: true,
          deviceNoun: null,
          batchId: id,
          notifId: null,
        });
      }
      batches.set(id, batch);
      if (!importViewActive()) showBatchCard(batch, true);
    }

    // Refusals are posted after accepted items so they stay on top in small viewports.
    if (refused.length > 0) showRefusedCard(refused);

    if (reply.outcome !== 'queued') {
      const hasReason = typeof reply.reason === 'string' && reply.reason.trim().length > 0;
      if (reply.outcome === 'busy' || refused.length === 0 || hasReason) {
        showOutcomeNotice(reply.outcome, reply.reason);
      }
    }
  }

  window.addEventListener(contract.drop, (event) => {
    if (!event || event.defaultPrevented) return;
    if (isDashboardCovered(document, window)) {
      if (typeof event.preventDefault === 'function') event.preventDefault();
      if (typeof event.stopImmediatePropagation === 'function') event.stopImmediatePropagation();
      return;
    }
    if (importViewActive() || addTileModalActive()) return;
    const host = importHost();
    if (!host) return;
    const token = event.detail && typeof event.detail.token === 'string' ? event.detail.token : '';
    if (!token) return;
    if (typeof event.preventDefault === 'function') event.preventDefault();
    if (typeof event.stopImmediatePropagation === 'function') event.stopImmediatePropagation();

    const id = newRequestId();
    (async () => {
      let reply;
      try {
        reply = await host.send({
          type: contract.pick,
          id,
          area: 'quick',
          accept: [],
          multiple: true,
          context: {},
          drop: token,
        });
      } catch (error) {
        showOutcomeNotice('refused', error && error.message);
        return;
      }
      handlePickReply(id, reply);
    })();
  });

  window.addEventListener(contract.event, (event) => {
    const detail = event && event.detail;
    if (!detail || !detail.item) return;
    const key = String(detail.item);
    const entry = trackedItems.get(key);
    if (!entry) return;

    const batch = entry.batchId ? batches.get(entry.batchId) : null;
    if (detail.state === 'gone') {
      trackedItems.delete(key);
      dismissNotif(entry.notifId);
      entry.notifId = null;
      if (batch) {
        if (importViewActive()) {
          dismissNotif(batch.notifId);
          batch.notifId = null;
          finishBatchIfSettled(batch);
        } else {
          showBatchCard(batch, false);
        }
      }
      return;
    }

    const importId = validImportId(detail.import_id) || entry.importId || null;
    const reviewRequired = isReviewRequired(detail, importId);
    entry.state = detail.state || entry.state || 'waiting';
    if (typeof detail.name === 'string' && detail.name) entry.name = detail.name;
    if (typeof detail.device_noun === 'string') entry.deviceNoun = detail.device_noun;
    entry.importId = importId;
    entry.reviewRequired = reviewRequired;
    entry.reason = entry.state === 'attention' ? (detail.reason || '') : '';
    if (typeof detail.retryable === 'boolean') entry.retryable = detail.retryable;

    if (importViewActive()) {
      dismissNotif(entry.notifId);
      entry.notifId = null;
      if (batch) {
        dismissNotif(batch.notifId);
        batch.notifId = null;
        finishBatchIfSettled(batch);
      } else if (entry.state === 'delivered' || (entry.state === 'attention' && !entry.reviewRequired)) {
        trackedItems.delete(key);
      }
      return;
    }

    if (batch) {
      if (entry.state === 'attention') {
        showItemCard(entry, true);
      } else if (entry.notifId != null) {
        dismissNotif(entry.notifId);
        entry.notifId = null;
      }
      showBatchCard(batch, false);
      return;
    }

    const forceOpen = entry.state === 'delivered' || entry.state === 'attention';
    showItemCard(entry, forceOpen);
    if (entry.state === 'delivered' || (entry.state === 'attention' && !entry.reviewRequired)) {
      trackedItems.delete(key);
    }
  });
}

try {
  if (typeof Notification === 'function') installNoticeController();
} catch (_) {}

try {
  installHostDropController();
} catch (_) {}
