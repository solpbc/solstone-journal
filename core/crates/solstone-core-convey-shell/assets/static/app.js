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
    return date.toLocaleString();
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
      return `<div class="surface-state surface-state--error" role="alert">`
        + `<div class="surface-state-icon" aria-hidden="true">${ERROR_ICON}</div>`
        + `<${tag} class="surface-state-heading">${escapeHtml(heading)}</${tag}>`
        + `<p class="surface-state-desc">${escapeHtml(desc)}</p>`
        + `${serverMessage ? `<p class="surface-state-server-message">${escapeHtml(serverMessage)}</p>` : ''}`
        + renderErrorActions({ retry, retryLabel, secondary, reportable, heading, apiError: detail })
        + renderErrorDetail(detail, serverMessage)
        + `</div>`;
    },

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

/**
 * Translate a raw browser network-failure message (e.g. "Failed to fetch",
 * "NetworkError when attempting to fetch resource", "Load failed") into a
 * plain-language reason. A background task's own errors (a real HTTP status,
 * a server-provided message) pass through unchanged.
 */
function toOwnerFacingTaskError(message) {
  if (/failed to fetch|networkerror|load failed|err_/i.test(String(message || ''))) {
    return window.JournalI18n.render('journal.window.shared.app.window.explanation.couldn.t.reach.your.journal.some');
  }
  return message;
}

/**
 * App Services Framework
 * Global API for apps to register background services, update badges, and show notifications
 */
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

// One tab holds the notification wait. The lease is rewritten to 45s on the
// turn the wait starts, so a hidden tab does not need a timer to keep it.
// One timeout wakes a follower at the recorded until, and retries a transient
// failure. A storage event on the lease does the same wake. The lock cover
// is not the history list: it does not by itself suppress an alert.
const NOTICE_LEASE_KEY = 'solstone:notice-alert-leader';
const NOTICE_CLICK_KEY = 'solstone:notice-alert-open';
const NOTICE_LEASE_MS = 45000;
const NOTICE_WAIT_S = 20;
const NOTICE_RETRY_MS = 2000;

function createNoticeController(env) {
  const tab = String(env.tab || Math.random().toString(16).slice(2));
  const AC = env.AbortController || (typeof AbortController === 'function' ? AbortController : null);
  let stopped = false;
  let storageChecked = false;
  let epoch = 0;
  let cursor = null;
  let inflight = null;
  let loopPromise = null;
  let memoryClick = null;
  let spentClick = null;
  let timer = null;
  let paused = false;
  let ticketSeq = 0;
  let resetSeq = 0;
  let snapshotDue = null;
  const handles = new Map();
  const constructed = new Set();
  const suppressed = new Set();
  const pending = new Map();
  const waiters = [];

  function now() {
    return env.now ? env.now() : Date.now();
  }
  function permission() {
    try {
      return env.permission ? env.permission() : 'denied';
    } catch (_) {
      return 'denied';
    }
  }
  const HOST_UNREADABLE = {};
  function hostObject() {
    try {
      const value = env.host ? env.host() : env.window && env.window.__solstoneNoticeHost;
      return value && typeof value === 'object' ? value : null;
    } catch (_) {
      return HOST_UNREADABLE;
    }
  }
  function hostStops() {
    const host = hostObject();
    if (host === HOST_UNREADABLE) {
      halt();
      return true;
    }
    return !!host;
  }
  function readLease() {
    let raw;
    try {
      raw = env.localStorage.getItem(NOTICE_LEASE_KEY);
    } catch (_) {
      return { error: true };
    }
    if (!raw) return null;
    try {
      const parsed = JSON.parse(raw);
      if (!parsed || typeof parsed.tab !== 'string' || typeof parsed.until !== 'number') return null;
      return parsed;
    } catch (_) {
      return null;
    }
  }
  function writeLease(until) {
    env.localStorage.setItem(NOTICE_LEASE_KEY, JSON.stringify({ tab: tab, until: until }));
    return readLease();
  }
  function releaseLease() {
    const lease = readLease();
    if (lease && !lease.error && lease.tab === tab) {
      try { env.localStorage.removeItem(NOTICE_LEASE_KEY); } catch (_) {}
    }
  }
  function stillLead() {
    const lease = readLease();
    return !!(lease && !lease.error && lease.tab === tab && now() < lease.until);
  }
  function releaseWaiters() {
    const pendingWaiters = waiters.splice(0, waiters.length);
    pendingWaiters.forEach(function (resolve) { resolve(); });
  }
  function clearTimer() {
    if (!timer) return;
    timer.live = false;
    const id = timer.id;
    timer = null;
    try {
      if (typeof env.cancel === 'function') env.cancel(id);
      else if (typeof clearTimeout === 'function') clearTimeout(id);
    } catch (_) {}
  }
  function arm(delay) {
    clearTimer();
    if (stopped || paused) return;
    const record = { live: true, id: 0 };
    const fire = function () {
      if (!record.live || timer !== record || stopped || paused) return;
      timer = null;
      wake();
    };
    try {
      const wait = delay > 0 ? delay : 0;
      record.id = typeof env.schedule === 'function' ? env.schedule(fire, wait) : setTimeout(fire, wait);
    } catch (_) {
      return;
    }
    timer = record;
  }
  function keyOf(generation, id) {
    return generation + '\n' + id;
  }
  function closeHandle(generation, id) {
    const note = handles.get(keyOf(generation, id));
    if (!note) return;
    handles.delete(keyOf(generation, id));
    try { note.close(); } catch (_) {}
  }
  function closeOwned() {
    Array.from(handles.values()).forEach(function (note) {
      try { note.close(); } catch (_) {}
    });
    handles.clear();
  }
  function dropPending() {
    pending.clear();
  }
  function halt() {
    clearTimer();
    stopped = true;
    epoch += 1;
    if (inflight) {
      try { inflight.abort(); } catch (_) {}
      inflight = null;
    }
    closeOwned();
    dropPending();
    cursor = null;
    snapshotDue = null;
    clearClick();
    spentClick = null;
    releaseLease();
    releaseWaiters();
  }
  function lapse() {
    snapshotDue = null;
    epoch += 1;
    if (inflight) {
      try { inflight.abort(); } catch (_) {}
      inflight = null;
    }
    closeOwned();
    dropPending();
    cursor = null;
    releaseWaiters();
    // The page calls step once. A lapse is not a stop, so this wake probes again.
    arm(0);
  }
  function covered() {
    const root = env.document && env.document.documentElement;
    if (root && typeof root.hasAttribute === 'function' && root.hasAttribute('data-dashboard-covered')) return true;
    const lock = env.window && env.window.solDashboardLock;
    return !!(lock && lock.covered === true);
  }
  function normalizedPath() {
    const raw = env.location && typeof env.location.pathname === 'string' ? env.location.pathname : '';
    const stripped = raw.replace(/\/+$/, '');
    return stripped || '/';
  }
  function visibleNoticeId() {
    const read = env.window && env.window.__solstoneVisibleNoticeId;
    if (typeof read !== 'function') return null;
    try {
      const value = read();
      return hexId(value) ? value : null;
    } catch (_) {
      return null;
    }
  }
  function eligibility(id) {
    const hidden = !!(env.document && env.document.hidden);
    if (hidden || covered()) return 'show';
    const path = normalizedPath();
    if (path === '/app/notifications') return 'suppress';
    if (visibleNoticeId() === id) return 'suppress';
    return 'show';
  }
  function hexId(id) {
    return typeof id === 'string' && /^[0-9a-f]{32}$/.test(id);
  }
  function sameClick(left, right) {
    return !!(left && right && left.id === right.id && left.generation === right.generation);
  }
  function clearClick() {
    memoryClick = null;
    try { env.sessionStorage.removeItem(NOTICE_CLICK_KEY); } catch (_) {}
  }
  function readClick() {
    try {
      const raw = env.sessionStorage.getItem(NOTICE_CLICK_KEY);
      if (raw) {
        const parsed = JSON.parse(raw);
        if (parsed && typeof parsed.id === 'string') return parsed;
      }
    } catch (_) {}
    return memoryClick;
  }
  function storeClick(id, generation) {
    const payload = { id: id, generation: generation };
    spentClick = null;
    try {
      env.sessionStorage.setItem(NOTICE_CLICK_KEY, JSON.stringify(payload));
      memoryClick = payload;
    } catch (_) {
      memoryClick = payload;
    }
    try { if (env.window && typeof env.window.focus === 'function') env.window.focus(); } catch (_) {}
  }
  function completeClick() {
    const payload = readClick();
    if (!payload || typeof payload.id !== 'string') return;
    if (!hexId(payload.id)) {
      clearClick();
      return;
    }
    if (sameClick(spentClick, payload)) {
      clearClick();
      return;
    }
    if (!cursor || typeof cursor.generation !== 'string') return;
    if (typeof payload.generation !== 'string' || cursor.generation !== payload.generation) {
      clearClick();
      return;
    }
    if (covered()) return;
    if (hostStops() || permission() !== 'granted') {
      if (!stopped) halt();
      return;
    }
    if (!stillLead()) return;
    spentClick = { id: payload.id, generation: payload.generation };
    clearClick();
    try {
      if (env.location && typeof env.location.assign === 'function') {
        env.location.assign('/app/notifications/' + payload.id);
      }
    } catch (_) {}
  }
  function attachClick(note, id, generation) {
    note.onclick = function () { storeClick(id, generation); completeClick(); };
    note.onclose = function () {};
  }
  function stillTicket(ticket) {
    for (const row of pending.values()) {
      if (row.ticket === ticket) return row;
    }
    return null;
  }
  async function readBody(response) {
    if (!response) return null;
    try {
      if (typeof response.json === 'function') return await response.json();
      return response.body || null;
    } catch (_) {
      return null;
    }
  }
  function requestInit(signal) {
    const init = { method: 'GET', credentials: 'same-origin', cache: 'no-store' };
    if (signal) init.signal = signal;
    return init;
  }
  function detailItem(body, id, generation) {
    if (!body || body.protocol_version !== 1) return null;
    if (typeof body.generation !== 'string' || body.generation !== generation) return null;
    const item = body.item;
    if (!item || item.id !== id) return null;
    return item;
  }
  async function loadDetail(row) {
    let response;
    try {
      response = await env.fetch('/api/notifications/' + row.id, requestInit());
    } catch (_) {
      row.inflight = false;
      return;
    }
    const current = stillTicket(row.ticket);
    if (!current || accessStopped()) return;
    if (response && response.status === 404) {
      pending.delete(keyOf(row.generation, row.id));
      closeHandle(row.generation, row.id);
      return;
    }
    if (!response || response.status !== 200) {
      current.inflight = false;
      return;
    }
    const body = await readBody(response);
    if (!stillTicket(row.ticket) || accessStopped()) return;
    const item = detailItem(body, row.id, row.generation);
    if (!item) {
      current.inflight = false;
      return;
    }
    if (row.purpose === 'close') {
      pending.delete(keyOf(row.generation, row.id));
      if (clearsPresentation(item)) closeHandle(row.generation, row.id);
      return;
    }
    pending.delete(keyOf(row.generation, row.id));
    if (clearsPresentation(item) || typeof item.title !== 'string') return;
    if (row.eligibility === 'suppress' || constructed.has(keyOf(row.generation, row.id))) return;
    // A cover or embedded host that appears while this detail is in flight
    // vetoes the new interruption. A cover already present when the upsert
    // was accepted is the lock veil, and still rings.
    if (accessStopped()) return;
    if (covered() && row.coveredAtAccept !== true) return;
    if (!stillLead()) return;
    if (!cursor || cursor.generation !== row.generation) return;
    // The address is not evidence. One read of the rendered id, after the detail returns.
    if (visibleNoticeId() === row.id) return;
    let note;
    try {
      note = new env.Notification(item.title, {
        body: typeof item.body === 'string' ? item.body : '',
        tag: 'solstone-notice:' + encodeURIComponent(row.generation) + ':' + row.id
      });
    } catch (_) {
      return;
    }
    attachClick(note, row.id, row.generation);
    handles.set(keyOf(row.generation, row.id), note);
    constructed.add(keyOf(row.generation, row.id));
  }
  function pump() {
    if (stopped) return;
    for (const row of pending.values()) {
      if (row.inflight || row.purpose !== 'show') continue;
      row.inflight = true;
      void loadDetail(row);
    }
  }
  function beginShow(generation, id) {
    const mapKey = keyOf(generation, id);
    if (constructed.has(mapKey) || suppressed.has(mapKey) || pending.has(mapKey)) return;
    const decision = eligibility(id);
    if (decision === 'suppress') {
      suppressed.add(mapKey);
      return;
    }
    pending.set(mapKey, {
      ticket: ++ticketSeq,
      id: id,
      generation: generation,
      purpose: 'show',
      eligibility: decision,
      coveredAtAccept: covered(),
      inflight: false
    });
  }
  function beginClose(generation, id) {
    if (!handles.has(keyOf(generation, id))) return;
    const mapKey = keyOf(generation, id);
    pending.set(mapKey, {
      ticket: ++ticketSeq,
      id: id,
      generation: generation,
      purpose: 'close',
      inflight: true
    });
    void loadDetail(pending.get(mapKey));
  }
  function dropShow(generation, id) {
    const mapKey = keyOf(generation, id);
    const row = pending.get(mapKey);
    if (row && row.purpose === 'show') pending.delete(mapKey);
  }
  function applyItem(generation, item) {
    if (!item || !hexId(item.id)) return;
    if (item.op === 'cancel') {
      closeHandle(generation, item.id);
      dropShow(generation, item.id);
      return;
    }
    if (item.op !== 'upsert') return;
    if (item.alert !== true) {
      dropShow(generation, item.id);
      beginClose(generation, item.id);
      return;
    }
    beginShow(generation, item.id);
  }
  function cursorPair(body) {
    return typeof body.generation === 'string'
      && typeof body.revision === 'number'
      && Number.isFinite(body.revision);
  }
  function invalidateScope() {
    closeOwned();
    dropPending();
    constructed.clear();
    suppressed.clear();
    clearClick();
    spentClick = null;
  }
  function accessStopped() {
    if (stopped) return true;
    if (hostStops() || permission() !== 'granted') {
      halt();
      return true;
    }
    return false;
  }
  async function reconcileSameGeneration(generation, seq) {
    const turn = epoch;
    const floor = cursor && cursor.generation === generation && typeof cursor.since === 'number'
      ? cursor.since
      : null;
    let response;
    try {
      response = await env.fetch('/api/notifications?limit=1', requestInit());
    } catch (_) {
      if (seq !== resetSeq || turn !== epoch || stopped) return 'stop';
      if (accessStopped()) return 'stop';
      if (!stillLead()) return 'lapse';
      return 'retry';
    }
    if (seq !== resetSeq || turn !== epoch || stopped) return 'stop';
    if (accessStopped()) return 'stop';
    const kind = responseKind(response);
    if (kind === 'reject') {
      halt();
      return 'stop';
    }
    if (!stillLead()) return 'lapse';
    if (kind !== 'ok') return 'retry';
    const listBody = await readBody(response);
    if (seq !== resetSeq || turn !== epoch || stopped) return 'stop';
    if (accessStopped()) return 'stop';
    if (!stillLead()) return 'lapse';
    if (!listBody || listBody.protocol_version !== 1 || typeof listBody.generation !== 'string') return 'retry';
    if (typeof listBody.revision !== 'number' || !Number.isFinite(listBody.revision)) return 'retry';
    if (listBody.generation !== generation) {
      if (inflight) {
        try { inflight.abort(); } catch (_) {}
        inflight = null;
      }
      cursor = { generation: listBody.generation, since: listBody.revision };
      invalidateScope();
      return 'ok';
    }
    // A page behind the reset cursor is not adopted, so the next wait cannot rewind.
    if (floor !== null && listBody.revision < floor) return 'retry';
    cursor = { generation: listBody.generation, since: listBody.revision };
    await reconcileSnapshot(listBody, turn);
    if (seq !== resetSeq || turn !== epoch || stopped) return 'stop';
    if (accessStopped()) return 'stop';
    if (!stillLead()) return 'lapse';
    if (!cursor || cursor.generation !== listBody.generation || cursor.since < listBody.revision) {
      cursor = { generation: listBody.generation, since: listBody.revision };
    }
    completeClick();
    return 'ok';
  }
  async function finishSnapshot(due) {
    const settled = await reconcileSameGeneration(due.generation, due.seq);
    if (settled === 'ok') {
      snapshotDue = null;
      return 'continue';
    }
    if (settled === 'lapse') {
      snapshotDue = null;
      return 'lapse';
    }
    if (settled === 'retry') {
      arm(NOTICE_RETRY_MS);
      return 'idle';
    }
    snapshotDue = null;
    return 'stop';
  }
  function applyBody(body) {
    if (!body || body.protocol_version !== 1 || !cursorPair(body)) return false;
    if (body.reset === true) {
      resetSeq += 1;
      const previous = cursor ? cursor.generation : null;
      cursor = { generation: body.generation, since: body.revision };
      if (previous !== body.generation) {
        snapshotDue = null;
        invalidateScope();
        return true;
      }
      // Detail started before the gap must not post after this reset. Owned notices and a stored click stay.
      dropPending();
      snapshotDue = { generation: body.generation, seq: resetSeq };
      return true;
    }
    snapshotDue = null;
    cursor = { generation: body.generation, since: body.revision };
    const items = Array.isArray(body.items) ? body.items : [];
    items.forEach(function (item) { applyItem(cursor.generation, item); });
    pump();
    completeClick();
    return true;
  }
  function responseKind(response) {
    if (!response) return 'transient';
    if (response.status === 401 || response.status === 403 || response.status === 404) return 'reject';
    if (response.status !== 200) return 'transient';
    return 'ok';
  }
  async function probe(turn) {
    let ready;
    try {
      ready = await env.fetch('/app/notifications/ready.json', requestInit());
    } catch (_) {
      return 'transient';
    }
    if (turn !== epoch || stopped) return 'stopped';
    if (accessStopped()) return 'stopped';
    const readyKind = responseKind(ready);
    if (readyKind === 'reject') return 'reject';
    if (readyKind !== 'ok') return 'transient';
    const readyBody = await readBody(ready);
    if (turn !== epoch || stopped) return 'stopped';
    if (accessStopped()) return 'stopped';
    if (!readyBody || readyBody.protocol_version !== 1) return 'unsupported';
    if (!stillLead()) return 'lapse';
    let list;
    try {
      list = await env.fetch('/api/notifications?limit=1', requestInit());
    } catch (_) {
      return 'transient';
    }
    if (turn !== epoch || stopped) return 'stopped';
    if (accessStopped()) return 'stopped';
    const listKind = responseKind(list);
    if (listKind === 'reject') return 'reject';
    if (listKind !== 'ok') return 'transient';
    const listBody = await readBody(list);
    if (turn !== epoch || stopped) return 'stopped';
    if (accessStopped()) return 'stopped';
    if (!stillLead()) return 'lapse';
    if (!listBody || listBody.protocol_version !== 1 || typeof listBody.generation !== 'string'
        || typeof listBody.revision !== 'number' || !Number.isFinite(listBody.revision)) {
      return 'unsupported';
    }
    const generation = listBody.generation;
    const since = listBody.revision;
    cursor = { generation: generation, since: since };
    completeClick();
    await reconcileSnapshot(listBody, turn);
    if (turn !== epoch || stopped) return 'stopped';
    if (accessStopped()) return 'stopped';
    if (!stillLead()) return 'lapse';
    cursor = { generation: generation, since: since };
    return 'ok';
  }
  function clearsPresentation(row) {
    if (!row) return false;
    if (row.read === true) return true;
    return row.state === 'withdrawn' || row.state === 'resolved';
  }
  async function reconcileSnapshot(listBody, turn) {
    const generation = listBody.generation;
    const items = Array.isArray(listBody.items) ? listBody.items : [];
    const onPage = new Map();
    items.forEach(function (row) {
      if (row && hexId(row.id)) onPage.set(row.id, row);
    });
    const owned = [];
    handles.forEach(function (_note, key) {
      const split = key.split('\n');
      owned.push({ generation: split[0], id: split.slice(1).join('\n') });
    });
    for (let i = 0; i < owned.length; i += 1) {
      if (turn !== epoch || accessStopped() || !stillLead()) return;
      const row = owned[i];
      if (row.generation !== generation) {
        closeHandle(row.generation, row.id);
        continue;
      }
      if (onPage.has(row.id)) {
        if (clearsPresentation(onPage.get(row.id))) closeHandle(generation, row.id);
        continue;
      }
      let response;
      try {
        response = await env.fetch('/api/notifications/' + row.id, requestInit());
      } catch (_) {
        continue;
      }
      if (turn !== epoch || accessStopped() || !stillLead()) return;
      if (response && response.status === 404) {
        closeHandle(generation, row.id);
        continue;
      }
      if (!response || response.status !== 200) continue;
      const body = await readBody(response);
      if (turn !== epoch || accessStopped() || !stillLead()) return;
      const item = detailItem(body, row.id, generation);
      if (item && clearsPresentation(item)) closeHandle(generation, row.id);
    }
  }
  function clearActiveLeadership() {
    closeOwned();
    dropPending();
    cursor = null;
    snapshotDue = null;
    epoch += 1;
  }
  function claim() {
    const lease = readLease();
    if (lease && lease.error) {
      halt();
      return 'stop';
    }
    if (lease && lease.tab !== tab && now() < lease.until) {
      if (handles.size || pending.size || cursor || snapshotDue) clearActiveLeadership();
      arm(lease.until - now());
      return 'idle';
    }
    if (!lease || now() >= lease.until) {
      if (cursor || pending.size || snapshotDue) clearActiveLeadership();
      let again;
      try {
        again = writeLease(now() + NOTICE_LEASE_MS);
      } catch (_) {
        halt();
        return 'stop';
      }
      if (!again || again.error || again.tab !== tab || now() >= again.until) {
        if (handles.size || pending.size || cursor || snapshotDue) clearActiveLeadership();
        if (again && !again.error && again.tab !== tab && now() < again.until) {
          arm(again.until - now());
        }
        return 'idle';
      }
    }
    return 'lead';
  }
  async function oneWait() {
    if (stopped || hostStops() || permission() !== 'granted') {
      if (!stopped) halt();
      return 'stop';
    }
    if (!storageChecked) {
      try {
        env.localStorage.setItem('solstone:notice-alert-probe', '1');
        env.localStorage.removeItem('solstone:notice-alert-probe');
        env.sessionStorage.setItem('solstone:notice-alert-probe', '1');
        env.sessionStorage.removeItem('solstone:notice-alert-probe');
      } catch (_) {
        halt();
        return 'stop';
      }
      storageChecked = true;
    }
    const claimed = claim();
    if (claimed !== 'lead') return claimed;
    clearTimer();
    if (!cursor) {
      const turn = epoch;
      const probed = await probe(turn);
      if (turn !== epoch || stopped || probed === 'stopped') return 'stop';
      if (probed === 'reject') {
        halt();
        return 'stop';
      }
      if (accessStopped()) return 'stop';
      if (probed === 'lapse' || !stillLead()) return 'lapse';
      if (probed !== 'ok') {
        releaseLease();
        cursor = null;
        if (probed === 'transient') arm(NOTICE_RETRY_MS);
        return 'idle';
      }
      completeClick();
    }
    if (snapshotDue) {
      const settled = await finishSnapshot(snapshotDue);
      if (settled !== 'continue') return settled;
    }
    if (accessStopped()) return 'stop';
    if (!stillLead()) return 'lapse';
    try {
      writeLease(now() + NOTICE_LEASE_MS);
    } catch (_) {
      halt();
      return 'stop';
    }
    if (!stillLead()) return 'lapse';
    const started = epoch;
    const controller = AC ? new AC() : null;
    inflight = controller;
    const url = '/api/notifications/changes?generation=' + encodeURIComponent(cursor.generation)
      + '&since=' + encodeURIComponent(String(cursor.since))
      + '&wait=' + NOTICE_WAIT_S;
    releaseWaiters();
    let response;
    try {
      response = await env.fetch(url, requestInit(controller && controller.signal));
    } catch (_) {
      if (inflight === controller) inflight = null;
      if (started !== epoch || stopped) return 'stop';
      if (accessStopped()) return 'stop';
      if (!stillLead()) return 'lapse';
      arm(NOTICE_RETRY_MS);
      return 'idle';
    }
    if (inflight === controller) inflight = null;
    if (started !== epoch || stopped) return 'stop';
    if (accessStopped()) return 'stop';
    if (response && (response.status === 401 || response.status === 403 || response.status === 404)) {
      halt();
      return 'stop';
    }
    if (!stillLead()) return 'lapse';
    if (!response || response.status !== 200) {
      arm(NOTICE_RETRY_MS);
      return 'idle';
    }
    const body = await readBody(response);
    if (started !== epoch || stopped) return 'stop';
    if (accessStopped()) return 'stop';
    if (!stillLead()) return 'lapse';
    if (!body || body.protocol_version !== 1 || !applyBody(body)) {
      arm(NOTICE_RETRY_MS);
      return 'idle';
    }
    if (snapshotDue) {
      const settled = await finishSnapshot(snapshotDue);
      if (settled !== 'continue') return settled;
    }
    if (accessStopped()) return 'stop';
    if (!stillLead()) return 'lapse';
    return 'continue';
  }
  async function runLoop() {
    let outcome = 'continue';
    while (outcome === 'continue' && !stopped) {
      outcome = await oneWait();
      if (outcome === 'lapse') lapse();
    }
    releaseWaiters();
  }
  function step() {
    if (!stopped && (hostStops() || permission() !== 'granted')) {
      if (!stopped) halt();
      return Promise.resolve();
    }
    if (stillLead()) pump();
    if (stopped || inflight) return Promise.resolve();
    const parked = new Promise(function (resolve) { waiters.push(resolve); });
    if (!loopPromise) loopPromise = runLoop().finally(function () { loopPromise = null; });
    return parked;
  }
  function pagehide(event) {
    paused = true;
    clearTimer();
    epoch += 1;
    if (inflight) {
      try { inflight.abort(); } catch (_) {}
      inflight = null;
    }
    if (!event || event.persisted !== true) closeOwned();
    dropPending();
    cursor = null;
    snapshotDue = null;
    releaseLease();
    releaseWaiters();
  }
  function wake() {
    if (!stopped && !paused && !inflight && !loopPromise) void step();
  }
  function onStorage(event) {
    if (stopped || paused || inflight || loopPromise || !event || event.key !== NOTICE_LEASE_KEY) return;
    clearTimer();
    wake();
  }
  function pageshow(event) {
    if (!event || event.persisted !== true || stopped || inflight) return;
    paused = false;
    const start = function () {
      if (!stopped && !paused && !inflight) void step();
    };
    if (loopPromise) loopPromise.then(start);
    else start();
  }
  if (env.window && typeof env.window.addEventListener === 'function') {
    env.window.addEventListener('pagehide', pagehide);
    env.window.addEventListener('pageshow', pageshow);
    env.window.addEventListener('storage', onStorage);
  }
  if (env.MutationObserver && env.document && env.document.documentElement) {
    try {
      const observer = new env.MutationObserver(function () { completeClick(); });
      observer.observe(env.document.documentElement, { attributes: true, attributeFilter: ['data-dashboard-covered'] });
    } catch (_) {}
  }
  return { step: step, pagehide: pagehide, pageshow: pageshow };
}

let noticeControllerInstalled = false;
let noticePermissionRequest = null;

function installNoticeController() {
  if (noticeControllerInstalled) return;
  if (typeof Notification !== 'function' || Notification.permission !== 'granted') return;
  if (window.__solstoneNoticeHost && typeof window.__solstoneNoticeHost === 'object') return;
  try {
    const probe = 'solstone:notice-alert-probe';
    window.localStorage.setItem(probe, '1');
    window.localStorage.removeItem(probe);
    window.sessionStorage.setItem(probe, '1');
    window.sessionStorage.removeItem(probe);
  } catch (_) {
    return;
  }
  noticeControllerInstalled = true;
  const controller = createNoticeController({
    tab: Math.random().toString(16).slice(2) + Date.now().toString(16),
    fetch: function (url, init) { return window.fetch(url, init); },
    localStorage: window.localStorage,
    sessionStorage: window.sessionStorage,
    now: function () { return Date.now(); },
    document: document,
    location: window.location,
    window: window,
    Notification: Notification,
    MutationObserver: window.MutationObserver,
    AbortController: window.AbortController,
    permission: function () { return Notification.permission; },
    host: function () { return window.__solstoneNoticeHost; }
  });
  void controller.step();
}

window.AppServices = {
  services: {},
  _tasks: {},

  /**
   * Register an app background service
   * @param {string} appName - Name of the app
   * @param {object} service - Service object with initialize() method
   */
  register(appName, service) {
    this.services[appName] = service;
    if (service.initialize) {
      try {
        service.initialize();
      } catch (err) {
        console.error(`[AppServices] Failed to initialize ${appName} service:`, err);
      }
    }
  },

  markBackgroundFailing(_appName, _error) {},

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
   * Run fn every ms while the page is in view. It stops while the page is
   * hidden, runs once when the page comes back, and carries on from there.
   * Returns a function that stops it for good.
   */
  visibleInterval(fn, ms) {
    let timer = null;
    let stopped = false;
    const tick = () => {
      try {
        fn();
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

  registerTask(appName, taskName, {
    run,
    intervalMs,
    onSuccess,
    onError,
    failuresBeforeFailing = 3
  }) {
    if (typeof run !== 'function') {
      throw new Error('AppServices.registerTask requires a run() function');
    }

    if (!this._tasks[appName]) {
      this._tasks[appName] = {};
    }

    const health = {
      disabled: false,
      failing: false,
      lastError: '',
      lastRunAt: null,
      lastSuccessAt: null,
      consecutiveFailures: 0,
      intervalId: null
    };
    this._tasks[appName][taskName] = health;

    const apiJsonForTask = (url, opts) => window.apiJson(url, { ...(opts || {}), noAuthRedirect: true, scope: 'shell' });

    const runTask = async () => {
      health.lastRunAt = Date.now();

      try {
        const result = await run({ apiJson: apiJsonForTask });
        health.disabled = false;
        health.lastError = '';
        health.lastSuccessAt = Date.now();
        health.consecutiveFailures = 0;
        if (health.failing) {
          health.failing = false;
        }
        if (typeof onSuccess === 'function') {
          onSuccess(result);
        }
        return result;
      } catch (error) {
        const message = error?.message || window.JournalI18n.render('journal.window.shared.app.request.failed');
        health.lastError = message;

        if (error instanceof window.ApiError && error.status === 403) {
          health.disabled = true;
          health.failing = false;
          if (health.intervalId) {
            window.clearInterval(health.intervalId);
            health.intervalId = null;
          }
          if (typeof onError === 'function') {
            onError(error);
          }
          return undefined;
        }

        health.disabled = false;
        health.consecutiveFailures += 1;
        if (typeof onError === 'function') {
          onError(error);
        }

        if (health.consecutiveFailures >= failuresBeforeFailing && !health.failing) {
          health.failing = true;
          this.notifications.show({
            app: 'system',
            title: window.JournalI18n.render('journal.window.shared.app.notice.background.task', [['app_name', String(String(appName).toLowerCase())]]),
            message: toOwnerFacingTaskError(message),
            dismissible: true,
            autoDismiss: false,
            buttons: [
              {
                label: window.JournalI18n.render('journal.window.shared.app.label.try.now'),
                onClick: () => runNow(),
                dismiss: false
              },
              {
                label: 'Disable',
                onClick: () => {
                  health.disabled = true;
                  if (health.intervalId) {
                    window.clearInterval(health.intervalId);
                    health.intervalId = null;
                  }
                }
              }
            ]
          });
        }

        throw error;
      }
    };

    const stop = () => {
      if (health.intervalId) {
        window.clearInterval(health.intervalId);
        health.intervalId = null;
      }
    };

    const runNow = () => runTask();
    const ignoreTaskRejection = () => {
      // runTask already updates task health and owner-visible failure state.
    };

    if (Number.isFinite(intervalMs) && intervalMs > 0) {
      health.intervalId = window.setInterval(() => {
        runTask().catch(ignoreTaskRejection);
      }, intervalMs);
    }

    runTask().catch(ignoreTaskRejection);

    return {
      stop,
      runNow,
      getHealth() {
        return { ...health };
      }
    };
  },

  getTaskHealth(appName) {
    return { ...(this._tasks[appName] || {}) };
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
    // Notices whose countdown is waiting for the last dialog to close.
    _dialogHeld: new Set(),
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
      'eye': window.ConveyIcons.svg('eye')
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
     * @param {object} options - {app, icon, title, message, action, dismissible, badge, autoDismiss, buttons, key, work_key}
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
        buttons
      };

      if (key) {
        notif.key = key;
        notif._workKeys = new Set(workKey ? [workKey] : []);
        notif.count = notif._workKeys.size || 1;
        notif.badge = options.badge || this._countBadge(notif.count);
      }

      this._stack.push(notif);
      this._addToHistory(notif);
      this._render();

      // A blocked screen description keeps this in-page card and its Thinking
      // action. That key must not also raise an operating-system banner.
      // Any other card still does.
      const quietDescribe = key != null && key.startsWith('observe.describe:');
      if (!quietDescribe && !window.solDashboardLock?.covered && 'Notification' in window && Notification.permission === 'granted') {
        const display = this._windowCopy(notif);
        new Notification(display.title, {
          body: display.message,
          tag: `${notif.app}-${notif.id}`
        });
      }

      // Auto-dismiss timer
      if (notif.autoDismiss) {
        this._startDismissTimer(notif);
      }

      return notif.id;
    },

    // One local banner for a saved test row. Permission must already be granted.
    // One read of that item, no second attempt, and no view write.
    async presentTest(record) {
      const id = record && record.id;
      if (typeof id !== 'string' || !/^[0-9a-f]{32}$/.test(id)) return;
      const isBlocked = () => {
        if (window.__solstoneNoticeHost && typeof window.__solstoneNoticeHost === 'object') return true;
        if (window.solDashboardLock?.covered) return true;
        if (window.document && window.document.documentElement
            && typeof window.document.documentElement.hasAttribute === 'function'
            && window.document.documentElement.hasAttribute('data-dashboard-covered')) return true;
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
        if (window.location && typeof window.location.assign === 'function') {
          window.location.assign('/app/notifications/' + id);
        }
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
    _dialogOpen() {
      return Boolean(document.body && document.body.classList.contains('has-managed-dialog'));
    },

    _watchDialogs() {
      if (this._dialogWatch || !document.body || typeof MutationObserver !== 'function') return;
      // Both answers are safe to give again, so any change to the classes
      // can be answered with the mark as it stands.
      this._dialogWatch = new MutationObserver(() => {
        if (this._dialogOpen()) this._holdAll();
        else this._releaseHeld();
      });
      this._dialogWatch.observe(document.body, { attributes: true, attributeFilter: ['class'] });
    },

    _holdForDialog(id) {
      this._pauseDismissTimer(id);
      this._dialogHeld.add(id);
    },

    _holdAll() {
      Object.keys(this._dismissTimers).forEach(id => this._holdForDialog(Number(id)));
    },

    // The last dialog has closed: each waiting notice starts again as a hover
    // or focus ending starts it, unless the pointer or focus is in it now.
    _releaseHeld() {
      const held = Array.from(this._dialogHeld);
      this._dialogHeld.clear();
      held.forEach(id => {
        const notif = this._stack.find(n => n.id === id);
        if (!notif || !notif.autoDismiss) return;
        const card = this._container && this._container.querySelector(`.notification-card[data-id="${id}"]`);
        if (card && (card.matches(':hover') || card.matches(':focus-within'))) return;
        this._startDismissTimer(notif);
      });
    },

    _startDismissTimer(notif) {
      this._watchDialogs();
      if (this._dialogOpen()) {
        this._holdForDialog(notif.id);
        return;
      }
      // Clear any existing timer for this notification
      if (this._dismissTimers[notif.id]) {
        clearTimeout(this._dismissTimers[notif.id]);
      }
      this._dismissTimers[notif.id] = setTimeout(() => {
        delete this._dismissTimers[notif.id];
        this.dismiss(notif.id);
      }, notif.autoDismiss);

      // Reset the progress bar animation
      const card = this._container && this._container.querySelector(`.notification-card[data-id="${notif.id}"]`);
      if (card) {
        const bar = card.querySelector('.notification-countdown');
        if (bar) {
          bar.style.animation = 'none';
          // Force reflow to restart animation
          bar.offsetHeight;
          bar.style.animation = '';
          bar.style.animationDuration = notif.autoDismiss + 'ms';
        }
      }
    },

    _pauseDismissTimer(id) {
      if (this._dismissTimers[id]) {
        clearTimeout(this._dismissTimers[id]);
        delete this._dismissTimers[id];
      }
      const card = this._container && this._container.querySelector(`.notification-card[data-id="${id}"]`);
      if (card) {
        const bar = card.querySelector('.notification-countdown');
        if (bar) {
          bar.style.animationPlayState = 'paused';
        }
      }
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

    _windowCopy(notice) {
      const message = this._describeCopyId(notice);
      return message ? {
        ...notice,
        title: window.JournalI18n.render('journal.window.describe.notification.blocked.title'),
        message: window.JournalI18n.render(message),
      } : notice;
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
      }

      // Limit to 5 most recent
      const visible = this._stack.slice(-5);
      const visibleIds = visible.map(n => n.id);

      // Get existing card IDs
      const existingCards = Array.from(this._container.querySelectorAll('.notification-card'));
      const existingIds = existingCards.map(card => parseInt(card.getAttribute('data-id')));

      // Remove cards that are no longer in visible stack
      existingCards.forEach(card => {
        const id = parseInt(card.getAttribute('data-id'));
        if (!visibleIds.includes(id) && !card.classList.contains('notification-card--dismissing')) {
          card.classList.add('notification-card--dismissing');
          let timer = 0;
          const onEnd = () => {
            clearTimeout(timer);
            this._releaseCard(card);
          };
          timer = setTimeout(onEnd, 250);
          this._listen(card, 'transitionend', onEnd, { once: true });
        }
      });

      // Add or update cards
      visible.forEach(n => {
        let card = this._container.querySelector(`.notification-card[data-id="${n.id}"]`);

        if (!card) {
          // New card - create and animate
          card = this._createCard(this._windowCopy(n));
          this._container.appendChild(card);
        } else {
          // Existing card - update content (no animation)
          this._updateCard(card, this._windowCopy(n));
        }
      });

      // Start timestamp updater if not already running
      if (visible.length > 0 && !this._updateInterval) {
        this._updateInterval = setInterval(() => this._updateTimestamps(), 60000);
      } else if (visible.length === 0 && this._updateInterval) {
        clearInterval(this._updateInterval);
        this._updateInterval = null;
      }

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
        window.location.href = n.action;
	      };
	    },

	    _syncButtons(card, n) {
	      const footer = card.querySelector('.notification-footer');
	      if (!footer) return;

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
	          const button = n.buttons[Number(buttonEl.dataset.btn)];
	          if (!button) return;
	          if (button.onClick) {
	            button.onClick(n);
	          }
	          if (button.dismiss !== false) {
	            this.dismiss(n.id);
	          }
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
      card.className = 'notification-card';
      card.setAttribute('data-id', n.id);
      card.setAttribute('data-app', n.app);

      if (n.action) {
        card.href = n.action;
      }

      if (n.autoDismiss) {
        card.setAttribute('tabindex', '0');
      }

      const relativeTime = this._getRelativeTime(n.lastSeen || n.timestamp);
      card.innerHTML = `
        <div class="notification-header">
          <span class="notification-app-icon icon-slot" aria-hidden="true">${this._resolveIcon(n.icon)}</span>
          <span class="notification-app-name">${window.AppServices.escapeHtml(n.app)}</span>
          ${n.dismissible ? `<button class="notification-close" onclick="event.preventDefault(); event.stopPropagation(); window.AppServices.notifications.dismiss(${n.id});">×</button>` : ''}
        </div>
        <div class="notification-body">
          <div class="notification-title">${window.AppServices.escapeHtml(n.title)}</div>
          ${n.message ? `<div class="notification-message">${window.AppServices.escapeHtml(n.message)}</div>` : ''}
          ${n.badge ? `<span class="notification-badge">${window.AppServices.escapeHtml(n.badge)}</span>` : ''}
	        </div>
	        <div class="notification-footer">
	          <span class="notification-time">${window.AppServices.escapeHtml(relativeTime)}</span>
	        </div>
	        ${n.autoDismiss ? `<div class="notification-countdown" style="animation-duration: ${n.autoDismiss}ms"></div>` : ''}
	      `;
	      this._syncButtons(card, n);

	      // Attach click handler
	      this._attachClickHandler(card, n);

      if (n.autoDismiss) {
        const self = this;
        this._listen(card, 'mouseenter', () => self._pauseDismissTimer(n.id));
        this._listen(card, 'focusin', () => self._pauseDismissTimer(n.id));
        this._listen(card, 'mouseleave', () => {
          if (card.matches(':focus-within')) return;
          const notif = self._stack.find(s => s.id === n.id);
          if (notif) self._startDismissTimer(notif);
        });
        this._listen(card, 'focusout', (e) => {
          if (!card.contains(e.relatedTarget) && !card.matches(':hover')) {
            const notif = self._stack.find(s => s.id === n.id);
            if (notif) self._startDismissTimer(notif);
          }
        });
      }

      return card;
    },

    /**
     * Update existing notification card content
     * @private
     */
    _updateCard(card, n) {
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
        window.renderStatusMark?.();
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

  /**
   * Badge system for apps.
   */
  badges: {
    /**
     * App badge state for background producers.
     */
    app: {
      _data: {},  // {appName: count}

      /**
       * Set badge count for an app
       * @param {string} appName - Name of the app
       * @param {number} count - Badge count (0 or falsy to hide)
       */
      set(appName, count) {
        if (count && count > 0) {
          this._data[appName] = count;
        } else {
          delete this._data[appName];
        }
      },

      /**
       * Clear badge for an app
       * @param {string} appName - Name of the app
       */
      clear(appName) {
        delete this._data[appName];
      },

      /**
       * Get badge count for an app
       * @param {string} appName - Name of the app
       * @returns {number} Badge count (0 if not set)
       */
      get(appName) {
        return this._data[appName] || 0;
      },
    }
  },
  findSolSourceSpans,
  buildSolSourceHref,
  classifySolReference,

  noticeAlerts: {
    create: function (env) { return createNoticeController(env); },
    install: function () { installNoticeController(); }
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
    unchecked: window.JournalI18n.render('journal.window.shared.app.window.explanation.your.journal.couldn.t.check.your'),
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
      note.textContent = this.COPY.unchecked;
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
    words.append(name, hint);
    label.append(box, words);
    label._backupErase = { box, paused: state.paused === true, many };
    return label;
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
   * things, replacing any earlier one; nothing when backup isn't set up.
   */
  async attach(container, count) {
    if (!container) return;
    const turn = (container._backupEraseTurn || 0) + 1;
    container._backupEraseTurn = turn;
    if (container._backupEraseRow) container._backupEraseRow.remove();
    container._backupEraseRow = null;
    const row = await this.row(count);
    if (!row || container._backupEraseTurn !== turn || !container.isConnected) return;
    container._backupEraseRow = row;
    container.append(row);
  },

  /** Forget the row `container` holds, when its step leaves erase. */
  detach(container) {
    if (!container) return;
    container._backupEraseTurn = (container._backupEraseTurn || 0) + 1;
    if (container._backupEraseRow) container._backupEraseRow.remove();
    container._backupEraseRow = null;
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

try {
  if (typeof Notification === 'function') installNoticeController();
} catch (_) {}
