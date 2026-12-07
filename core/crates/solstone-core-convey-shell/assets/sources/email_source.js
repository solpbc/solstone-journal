// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// `/app/sources/email` detail view on the shared selective-sync frame
// (`SolSelectiveSync`). Handles connect, whole-mailbox header scan,
// choice before sync, bringing in, steady state + AC 5 accounting,
// widening, per-run Trash + recovery, split needs-attention, and disconnect.

(function (global) {
  'use strict';

  const EMAIL_API = '/app/sources/api/email';
  const DISCOVER_API = '/app/sources/api/email/discover';
  const OAUTH_START_API = '/app/sources/api/email/oauth/start';
  const OAUTH_STATUS_API = '/app/sources/api/email/oauth/status/';
  const OAUTH_FINISH_API = '/app/sources/api/email/oauth/finish/';
  const OAUTH_CANCEL_API = '/app/sources/api/email/oauth/cancel';
  const GMAIL_START_API = '/app/sources/api/email/gmail/start';
  const GMAIL_STATUS_API = '/app/sources/api/email/gmail/status/';
  const GMAIL_FINISH_API = '/app/sources/api/email/gmail/finish/';
  const GMAIL_CANCEL_API = '/app/sources/api/email/gmail/cancel';
  const OAUTH_ENDPOINTS = Object.freeze({
    start: OAUTH_START_API,
    status: OAUTH_STATUS_API,
    finish: OAUTH_FINISH_API,
    cancel: OAUTH_CANCEL_API,
  });
  const GMAIL_ENDPOINTS = Object.freeze({
    start: GMAIL_START_API,
    status: GMAIL_STATUS_API,
    finish: GMAIL_FINISH_API,
    cancel: GMAIL_CANCEL_API,
  });
  const CHOICE_PREVIEW_API = '/app/sources/api/email/choice-preview';
  const CONNECT_API = '/app/sources/api/email/connect';
  const SCAN_RESUME_API = '/app/sources/api/email/scan/resume';
  const SCAN_CANCEL_API = '/app/sources/api/email/scan/cancel';
  const CHOICE_API = '/app/sources/api/email/choice';
  const SYNC_API = '/app/sources/api/email/sync';
  const PASSWORD_API = '/app/sources/api/email/password';
  const TRASH_RECOVER_API = '/app/settings/api/trash/recover';
  const HEALTH_HREF = '/app/health/';
  const TRASH_HREF = '/app/settings/#trash';
  const GOOGLE_APP_PASSWORDS_URL = 'https://myaccount.google.com/apppasswords';
  const POLL_MS = 2000;
  const OAUTH_POLL_MS = 1200;
  const EMAIL_BROKER_PREFERENCES = Object.freeze([
    Object.freeze({ mode: 'loopback', host: '127.0.0.1', path: '/callback', port: 0 }),
    Object.freeze({ mode: 'custom_scheme', uri: 'app.solstone:/callback' }),
  ]);
  // Google's desktop sign-in returns only to a loopback address.
  const GMAIL_BROKER_PREFERENCES = Object.freeze([
    Object.freeze({ mode: 'loopback', host: '127.0.0.1', path: '/callback', port: 0 }),
  ]);
  // The name the Google sign-in waiting line gives the provider.
  const GOOGLE_PROVIDER_NAME = 'Google';

  const RANGE_ORDER = ['30d', '6m', '1y', 'all', 'none'];
  const TYPE_ORDER = ['replies', 'new_messages', 'forwards'];
  const FILES_ORDER = ['names', 'sent', 'both'];
  const FILES_NEW_DEFAULT = 'sent';
  const FILES_SAVED_DEFAULT = 'names';
  const FILE_COUNT_FIELDS = ['files', 'encoded_bytes', 'unsupported', 'too_large', 'uncertain', 'images', 'pdfs', 'already_synced'];

  function t(key, args) {
    return global.JournalI18n.render(key, args || []);
  }

  function rangeLabel(range) {
    switch (range) {
      case '30d': return t('journal.window.sources.selective.range.thirty.days');
      case '6m': return t('journal.window.sources.selective.range.six.months');
      case '1y': return t('journal.window.sources.selective.range.one.year');
      case 'all': return t('journal.window.sources.selective.range.all');
      case 'none': return t('journal.window.sources.selective.range.none');
      default: return String(range || '');
    }
  }

  function outsideSubLabel(range) {
    switch (range) {
      case '30d': return t('journal.window.sources.email.steady.fact.outside.thirty.days');
      case '6m': return t('journal.window.sources.email.steady.fact.outside.six.months');
      case '1y': return t('journal.window.sources.email.steady.fact.outside.one.year');
      case 'none': return t('journal.window.sources.email.steady.fact.outside.none');
      default: return '';
    }
  }

  function typeLabel(type) {
    switch (type) {
      case 'replies': return t('journal.window.sources.email.type.replies');
      case 'new_messages': return t('journal.window.sources.email.type.new');
      case 'forwards': return t('journal.window.sources.email.type.forwards');
      default: return String(type || '');
    }
  }

  function typeDesc(type) {
    switch (type) {
      case 'replies': return t('journal.window.sources.email.type.replies.desc');
      case 'new_messages': return t('journal.window.sources.email.type.new.desc');
      case 'forwards': return t('journal.window.sources.email.type.forwards.desc');
      default: return '';
    }
  }

  function filesLabel(scope) {
    switch (scope) {
      case 'names': return t('journal.window.sources.email.files.option.names');
      case 'sent': return t('journal.window.sources.email.files.option.sent');
      case 'both': return t('journal.window.sources.email.files.option.both');
      default: return String(scope || '');
    }
  }

  function filesDesc(scope) {
    switch (scope) {
      case 'names': return t('journal.window.sources.email.files.option.names.desc');
      case 'sent': return t('journal.window.sources.email.files.option.sent.desc');
      case 'both': return t('journal.window.sources.email.files.option.both.desc');
      default: return '';
    }
  }

  function normalizeFiles(scope) {
    return FILES_ORDER.indexOf(scope) === -1 ? FILES_SAVED_DEFAULT : scope;
  }

  function sidesFor(scope) {
    if (scope === 'sent') return ['sent'];
    if (scope === 'both') return ['sent', 'answered'];
    return [];
  }

  function zeroCounts() {
    const out = {};
    FILE_COUNT_FIELDS.forEach((k) => { out[k] = 0; });
    return out;
  }

  function sideCounts(files, side) {
    const src = (files && files[side]) || {};
    const out = {};
    FILE_COUNT_FIELDS.forEach((k) => { out[k] = Number(src[k] || 0); });
    return out;
  }

  // Files read without the owner picking them: the rest stay names.
  function readableCount(c) {
    return Math.max(0, c.files - c.unsupported - c.too_large - c.uncertain);
  }

  // Header-derived candidates for a scope. The preview's remaining counts are
  // what is not yet read; older previews without them fall back to an estimate
  // where a side the saved choice already covered adds only newly selected mail.
  function fileWork(files, scope, savedScope) {
    const total = zeroCounts();
    let newFiles = 0;
    let newImages = 0;
    const savedSides = savedScope ? sidesFor(savedScope) : [];
    sidesFor(scope).forEach((side) => {
      const c = sideCounts(files, side);
      FILE_COUNT_FIELDS.forEach((k) => { total[k] += c[k]; });
      const raw = (files && files[side]) || {};
      if (typeof raw.remaining_files === 'number') {
        newFiles += Math.max(0, raw.remaining_files);
        newImages += Math.max(0, Number(raw.remaining_images || 0));
        return;
      }
      const readable = readableCount(c);
      if (savedSides.indexOf(side) === -1) {
        newFiles += readable;
        newImages += c.images;
      } else if (c.files > 0) {
        const share = Math.max(0, c.files - c.already_synced) / c.files;
        newFiles += Math.ceil(readable * share);
        newImages += Math.ceil(c.images * share);
      }
    });
    return { total, newFiles, newImages };
  }

  function formatBytes(bytes) {
    const n = Number(bytes);
    if (!Number.isFinite(n) || n <= 0) return '0 MB';
    const mb = n / 1e6;
    let digits = 0;
    if (mb < 10) digits = 1;
    try {
      return new Intl.NumberFormat('en-US', {
        style: 'unit',
        unit: 'megabyte',
        unitDisplay: 'short',
        maximumFractionDigits: digits,
        minimumFractionDigits: 0,
      }).format(mb < 0.1 ? 0.1 : mb);
    } catch (_) {
      return (mb < 0.1 ? 0.1 : mb).toFixed(digits) + ' MB';
    }
  }

  function isImapProvider(provider) {
    return String(provider || '').toLowerCase() === 'imap';
  }

  function isSafeHttpsUrl(raw) {
    return typeof raw === 'string' && raw.startsWith('https://');
  }

  function isOAuthStatus(snap) {
    return Boolean(snap && String(snap.auth_mode || '').toLowerCase() === 'oauth');
  }

  function isGmailApiStatus(snap) {
    return Boolean(snap && String(snap.auth_mode || '').toLowerCase() === 'gmail_api');
  }

  function gmailSignInOffered(snap) {
    return Boolean(snap && snap.gmail_sign_in_offered === true);
  }

  function isGmailMailbox(snap) {
    return Boolean(snap && String(snap.provider || '').toLowerCase() === 'gmail');
  }

  function isPasswordAuth(snap) {
    return Boolean(snap && String(snap.auth_mode || '').toLowerCase() === 'password');
  }

  // Copy branches on the custody tier only, never on the mechanism behind it.
  function signInTier(snap) {
    const custody = snap && snap.sign_in_custody;
    const tier = custody && typeof custody.tier === 'string' ? custody.tier : '';
    return tier === 'hardware' || tier === 'os_store' || tier === 'memory_only' ? tier : '';
  }

  function isMemoryOnlyCustody(snap) {
    return signInTier(snap) === 'memory_only';
  }

  function gmailStorageKey(snap) {
    switch (signInTier(snap)) {
      case 'hardware': return 'journal.window.sources.email.gmail.fold.storage.hardware';
      case 'os_store': return 'journal.window.sources.email.gmail.fold.storage.osstore';
      case 'memory_only': return 'journal.window.sources.email.gmail.fold.storage.memory';
      default: return '';
    }
  }

  function gmailNeededAlertKey(snap) {
    const offered = gmailSignInOffered(snap);
    if (isMemoryOnlyCustody(snap)) {
      return offered
        ? 'journal.window.sources.email.gmail.needed.memory.alert'
        : 'journal.window.sources.email.gmail.needed.memory.alert.nooffer';
    }
    return offered
      ? 'journal.window.sources.email.gmail.needed.alert'
      : 'journal.window.sources.email.gmail.needed.alert.nooffer';
  }

  // Sign in with Google failures, worded for where the owner started it:
  // `connect` (new mailbox), `switch` (app password stays) or `reconnect`.
  function mapGmailSignInError(purpose, code, detail) {
    if (code === 'cancelled') return '';
    const expected = detail && typeof detail.expected === 'string' ? detail.expected : '';
    const actual = detail && typeof detail.actual === 'string' ? detail.actual : '';
    if (purpose === 'switch') {
      switch (code) {
        case 'account_mismatch':
          return expected && actual
            ? t('journal.window.sources.email.gmail.switch.error.account', [['actual', actual], ['expected', expected]])
            : t('journal.window.sources.email.gmail.switch.error.failed');
        case 'denied':
          return t('journal.window.sources.email.gmail.switch.error.denied');
        case 'gmail_scope_refused':
          return t('journal.window.sources.email.gmail.switch.error.scope');
        case 'callback_invalid':
          return t('journal.window.sources.email.oauth.error.callback');
        default:
          return t('journal.window.sources.email.gmail.switch.error.failed');
      }
    }
    switch (code) {
      case 'account_mismatch':
        return purpose === 'reconnect' && expected && actual
          ? t('journal.window.sources.email.gmail.reconnect.error.account', [['actual', actual], ['expected', expected]])
          : t('journal.window.sources.email.gmail.error.exchange');
      case 'denied':
        return t('journal.window.sources.email.gmail.error.denied');
      case 'expired':
        return t('journal.window.sources.email.gmail.error.expired');
      case 'callback_invalid':
        return t('journal.window.sources.email.oauth.error.callback');
      case 'gmail_scope_refused':
        return t('journal.window.sources.email.gmail.error.scope');
      case 'gmail_sign_in_unavailable':
        return t('journal.window.sources.email.gmail.error.unavailable');
      case 'unreachable':
        return t('journal.window.sources.email.gmail.error.network');
      default:
        return t('journal.window.sources.email.gmail.error.exchange');
    }
  }

  // Codes after which an attempt cannot continue; anything else keeps the
  // waiting box so the owner can paste the address again.
  function isTerminalSignInCode(code) {
    return code === 'expired'
      || code === 'denied'
      || code === 'exchange_failed'
      || code === 'imap_failed'
      || code === 'account_mismatch'
      || code === 'gmail_scope_refused'
      || code === 'gmail_sign_in_unavailable';
  }

  function oauthProviderDisplayName(providerId, host) {
    switch (String(providerId || '').toLowerCase()) {
      case 'fastmail': return 'Fastmail';
      case 'soverin': return 'Soverin';
      case 'stalwart': return 'Stalwart';
      default: return host || t('journal.window.sources.email.provider.imap');
    }
  }

  function mapHintCode(code) {
    switch (code) {
      case 'icloud_app_password': return t('journal.window.sources.email.discover.hint.icloud.app.password');
      case 'icloud_custom_domain': return t('journal.window.sources.email.discover.hint.icloud.custom.domain');
      case 'yahoo_app_password': return t('journal.window.sources.email.discover.hint.yahoo.app.password');
      case 'aol_app_password': return t('journal.window.sources.email.discover.hint.aol.app.password');
      case 'att_secure_mail_key': return t('journal.window.sources.email.discover.hint.att.secure.mail.key');
      case 'comcast_split': return t('journal.window.sources.email.discover.hint.comcast.split');
      case 'comcast_xfinity': return t('journal.window.sources.email.discover.hint.comcast.xfinity');
      case 'fastmail_plan_and_scope': return t('journal.window.sources.email.discover.hint.fastmail.plan');
      case 'fastmail_custom_domain': return t('journal.window.sources.email.discover.hint.fastmail.custom');
      case 'zoho_imap_and_plan': return t('journal.window.sources.email.discover.hint.zoho');
      case 'gmx_webde_toggle': return t('journal.window.sources.email.discover.hint.gmx.webde');
      case 'mail_com_premium': return t('journal.window.sources.email.discover.hint.mail.com');
      case 'proton_bridge': return t('journal.window.sources.email.discover.hint.proton.bridge');
      case 'yandex_wait': return t('journal.window.sources.email.discover.hint.yandex');
      case 'open_oauth': return t('journal.window.sources.email.discover.hint.open.oauth');
      case 'optional_2fa_app_password': return t('journal.window.sources.email.discover.hint.optional.twofa');
      case 'per_device_password': return t('journal.window.sources.email.discover.hint.per.device');
      case 'paid_imap_plan': return t('journal.window.sources.email.discover.hint.paid.imap');
      case 'infomaniak_device_password': return t('journal.window.sources.email.discover.hint.infomaniak');
      case 'imap_toggle_and_app_password': return t('journal.window.sources.email.discover.hint.imap.toggle.app.pw');
      case 'generic_app_password': return t('journal.window.sources.email.discover.hint.generic.app.pw');
      case 'titan_enable_apps': return t('journal.window.sources.email.discover.hint.titan');
      case 'forwardemail_split': return t('journal.window.sources.email.discover.hint.forwardemail.split');
      case 'forwardemail_paid': return t('journal.window.sources.email.discover.hint.forwardemail.paid');
      default: return '';
    }
  }

  function mapUnsupportedReason(reason) {
    switch (reason) {
      case 'microsoft_oauth_required': return t('journal.window.sources.email.discover.unsupported.microsoft');
      case 'spectrum_legacy_tls': return t('journal.window.sources.email.discover.unsupported.spectrum');
      case 'rogers_no_app_passwords': return t('journal.window.sources.email.discover.unsupported.rogers');
      case 'tuta_no_imap': return t('journal.window.sources.email.discover.unsupported.tuta');
      case 'hey_no_imap': return t('journal.window.sources.email.discover.unsupported.hey');
      case 'rediffmail_free_no_imap': return t('journal.window.sources.email.discover.unsupported.rediffmail');
      default: return t('journal.window.sources.email.error.action');
    }
  }

  function mapOAuthErrorCode(code) {
    switch (code) {
      case 'cancelled':
        return '';
      case 'denied':
        return t('journal.window.sources.email.oauth.error.denied');
      case 'expired':
        return t('journal.window.sources.email.oauth.error.expired');
      case 'callback_invalid':
        return t('journal.window.sources.email.oauth.error.callback');
      case 'exchange_failed':
        return t('journal.window.sources.email.oauth.error.exchange');
      case 'imap_failed':
        return t('journal.window.sources.email.oauth.error.imap');
      case 'oauth_unavailable':
      case 'unavailable':
      case 'unsupported_provider':
      case 'oauth_resource_refused':
      case 'resource_not_permitted':
        return t('journal.window.sources.email.oauth.error.unavailable');
      default:
        return mapErrorCode(code, true);
    }
  }

  function mapErrorCode(code, imapMode) {
    switch (code) {
      case 'auth_failed':
      case 'password_rejected':
        return imapMode
          ? t('journal.window.sources.email.error.imap.auth')
          : t('journal.window.sources.email.error.auth');
      case 'auth_app_password_required':
      case 'app_password_required':
        return t('journal.window.sources.email.error.app.password.required');
      case 'auth_web_login_required':
      case 'web_login_required':
        return t('journal.window.sources.email.error.web.login.required');
      case 'auth_password_expired':
      case 'password_expired':
        return t('journal.window.sources.email.error.password.expired');
      case 'auth_oauth_required':
      case 'oauth_required':
        return t('journal.window.sources.email.error.oauth.required');
      case 'all_mail_hidden':
        return t('journal.window.sources.email.error.imap');
      case 'imap_disabled':
        return imapMode
          ? t('journal.window.sources.email.error.imap.disabled')
          : t('journal.window.sources.email.error.imap');
      case 'rate_limited':
        return t('journal.window.sources.email.error.rate.limited');
      case 'tls_untrusted_cert':
        return t('journal.window.sources.email.error.tls.untrusted');
      case 'tls_failed':
        return t('journal.window.sources.email.error.tls.failed');
      case 'unreachable':
        return imapMode
          ? t('journal.window.sources.email.error.imap.unreachable')
          : t('journal.window.sources.email.error.unreachable');
      case 'sync_incomplete':
        return t('journal.window.sources.email.error.sync.incomplete');
      case 'gmail_sign_in_stopped':
        return t('journal.window.sources.email.gmail.stopped.alert');
      case 'invalid_input':
        return t('journal.window.sources.email.error.invalid.input');
      case 'busy':
        return t('journal.window.sources.email.error.busy');
      default:
        return t('journal.window.sources.email.error.action');
    }
  }

  function leftOutItems(lo) {
    if (!lo) return [];
    return [
      { label: t('journal.window.sources.email.reason.calendar'), count: lo.calendar_responses || 0 },
      { label: t('journal.window.sources.email.reason.auto'), count: lo.automatic_replies || 0 },
      { label: t('journal.window.sources.email.reason.drafts'), count: lo.drafts || 0 },
      { label: t('journal.window.sources.email.reason.bounces'), count: lo.delivery_reports || 0 },
    ];
  }

  function leftOutInlineSummary(lo, frame) {
    return leftOutItems(lo)
      .map((item) => item.label + ': ' + frame.formatCount(item.count))
      .join(' \u00b7 ');
  }

  function providerLabel(provider) {
    if (!provider || String(provider).toLowerCase() === 'gmail') {
      return t('journal.window.sources.email.provider.gmail');
    }
    if (isImapProvider(provider)) {
      return t('journal.window.sources.email.provider.imap');
    }
    return String(provider);
  }

  function accountSubtitle(snap) {
    if (!snap || !snap.account) return '';
    if (isImapProvider(snap.provider) && snap.host) {
      return snap.account + ' \u00b7 ' + snap.host;
    }
    return snap.account + ' \u00b7 ' + providerLabel(snap.provider);
  }

  function parseJsonSafe(response) {
    if (!response || typeof response.json !== 'function') return Promise.resolve(null);
    return response.json().catch(() => null);
  }

  function mount(ctx, root, frame) {
    const doc = global.document;
    const ended = () => !!ctx.disposed;
    const nowFn = typeof ctx.now === 'function' ? ctx.now : () => Date.now();
    const timeZone = ctx.timeZone || Intl.DateTimeFormat().resolvedOptions().timeZone;

    const state = {
      status: null,
      loadFailed: false,
      reported: false,
      busy: false,
      errorMsg: '',
      errorFocusPw: false,
      noticeTone: '',
      noticeText: '',
      // Connect form inputs (preserved across redraws)
      selectedProvider: 'gmail',
      emailInput: '',
      passwordInput: '',
      showPassword: false,
      hostInput: '',
      portInput: '993',
      portTouched: false,
      tlsModeInput: 'implicit_tls',
      usernameInput: '',
      sentFolderInput: '',
      aliasesInput: '',
      pendingCertFingerprint: '',
      reconnectMode: false,
      // Discovery & open-OAuth state
      discovering: false,
      discovery: null,
      discoveryError: '',
      promptPrimaryUsername: false,
      oauthBusy: false,
      oauthAttemptId: '',
      oauthAuthorizeUrl: '',
      oauthProviderName: '',
      oauthWaiting: false,
      oauthPasteMode: false,
      oauthPasteInput: '',
      oauthPasteResolver: null,
      oauthError: '',
      oauthPollTimer: 0,
      oauthAbortController: null,
      // Which browser sign-in the oauth* fields belong to: an open-provider
      // sign-in (`oauth`) or Sign in with Google (`gmail`), and for Google
      // whether it connects, switches or reconnects the mailbox.
      oauthKind: 'oauth',
      gmailPurpose: '',
      gmailUnavailable: false,
      gmailPasswordFoldOpen: false,
      // Password replacement (steady or needs_attention)
      replacePwOpen: false,
      newPasswordInput: '',
      showNewPassword: false,
      // Choice & widen selection state
      widenMode: false,
      selectedRange: '30d',
      selectedTypes: ['replies', 'new_messages', 'forwards'],
      selectedFiles: FILES_NEW_DEFAULT,
      keepOriginals: false,
      preview: null,
      previewSeq: 0,
      previewError: '',
      // Past syncs trash receipt
      runReceipt: null, // { messages, trashIds, recovered, recoverError }
      // Polling handle
      pollTimer: 0,
      activeModal: null,
    };

    function reportReady(kind) {
      if (state.reported || typeof ctx.ready !== 'function') return;
      state.reported = true;
      ctx.ready(kind);
    }

    function clearPoll() {
      if (state.pollTimer) {
        ctx.clearTimeout(state.pollTimer);
        state.pollTimer = 0;
      }
    }

    function clearOAuthPoll() {
      if (state.oauthPollTimer) {
        ctx.clearTimeout(state.oauthPollTimer);
        state.oauthPollTimer = 0;
      }
    }

    function resetOAuthUi(keepError) {
      clearOAuthPoll();
      state.oauthBusy = false;
      state.oauthAttemptId = '';
      state.oauthAuthorizeUrl = '';
      state.oauthWaiting = false;
      state.oauthPasteMode = false;
      state.oauthPasteInput = '';
      state.oauthPasteResolver = null;
      state.oauthAbortController = null;
      if (!keepError) state.oauthError = '';
    }

    function closeModal() {
      if (state.activeModal) {
        state.activeModal.close(false);
        state.activeModal = null;
      }
    }

    function schedulePollIfNeeded() {
      clearPoll();
      if (ended() || !state.status) return;
      const phase = state.status.phase;
      if (phase === 'scanning' || phase === 'fetching') {
        state.pollTimer = ctx.setTimeout(() => {
          state.pollTimer = 0;
          fetchStatus(true);
        }, POLL_MS);
      }
    }

    async function apiRequest(url, method, bodyObj) {
      const init = { method: method || 'GET', credentials: 'same-origin' };
      if (method === 'GET') {
        init.cache = 'no-store';
      }
      if (bodyObj !== undefined) {
        init.headers = { 'Content-Type': 'application/json' };
        init.body = JSON.stringify(bodyObj);
      }
      try {
        const res = await ctx.fetch(url, init);
        if (ended()) return null;
        const body = await parseJsonSafe(res);
        if (ended()) return null;
        return { ok: !!(res && res.ok), status: res ? res.status : 0, body };
      } catch (_) {
        if (ended()) return null;
        return { ok: false, status: 0, body: null };
      }
    }

    async function fetchPreview() {
      const seq = ++state.previewSeq;
      state.previewError = '';
      const qs = '?range=' + encodeURIComponent(state.selectedRange) +
        '&types=' + encodeURIComponent(state.selectedTypes.join(','));
      const res = await apiRequest(CHOICE_PREVIEW_API + qs, 'GET');
      if (ended() || !res || seq !== state.previewSeq) return;
      if (res.ok && res.body && typeof res.body === 'object') {
        state.preview = res.body;
        state.previewError = '';
      } else {
        state.previewError = t('journal.window.sources.email.error.preview');
      }
      paint();
    }

    function applyStatus(snap, fromPoll) {
      const prevPhase = state.status ? state.status.phase : null;
      state.status = snap;
      state.loadFailed = false;
      if (snap && snap.account && !state.emailInput) {
        state.emailInput = snap.account;
      }
      if (snap && snap.provider && !prevPhase) {
        state.selectedProvider = isImapProvider(snap.provider) ? 'imap' : 'gmail';
      }
      if (snap && isImapProvider(snap.provider) && !state.hostInput) {
        if (snap.host) state.hostInput = snap.host;
        if (snap.tls_mode) state.tlsModeInput = snap.tls_mode;
        if (snap.port) state.portInput = String(snap.port);
        if (snap.username && snap.username !== snap.account) state.usernameInput = snap.username;
        if (snap.sent_folder_override) state.sentFolderInput = snap.sent_folder_override;
        if (Array.isArray(snap.extra_owner_aliases) && snap.extra_owner_aliases.length > 0) {
          state.aliasesInput = snap.extra_owner_aliases.join(', ');
        }
      }
      if (snap && snap.phase === 'awaiting_choice' && prevPhase !== 'awaiting_choice') {
        state.selectedRange = '30d';
        state.selectedTypes = ['replies', 'new_messages', 'forwards'];
        state.selectedFiles = FILES_NEW_DEFAULT;
        state.keepOriginals = false;
        state.widenMode = false;
        state.reconnectMode = false;
        fetchPreview();
      } else if (snap && snap.phase === 'steady' && prevPhase !== 'steady') {
        state.widenMode = false;
        state.reconnectMode = false;
      }
      if (!fromPoll && snap && snap.state === 'needs_attention') {
        state.widenMode = false;
        state.reconnectMode = false;
      }
      paint();
      schedulePollIfNeeded();
    }

    async function fetchStatus(fromPoll) {
      const res = await apiRequest(EMAIL_API, 'GET');
      if (ended() || !res) return;
      if (!res.ok || !res.body || typeof res.body !== 'object' || typeof res.body.phase !== 'string') {
        if (!fromPoll) {
          state.loadFailed = true;
          paint();
          reportReady('error');
        } else {
          schedulePollIfNeeded();
        }
        return;
      }
      applyStatus(res.body, fromPoll);
      reportReady('content');
    }

    // ---- Actions ----

    function applyImapSuggestion(imap) {
      if (!imap || typeof imap !== 'object') return;
      if (imap.host) state.hostInput = imap.host;
      state.tlsModeInput = imap.tls_mode === 'starttls' ? 'starttls' : 'implicit_tls';
      if (imap.port) {
        state.portInput = String(imap.port);
        state.portTouched = true;
      } else {
        state.portInput = state.tlsModeInput === 'starttls' ? '143' : '993';
      }
      state.pendingCertFingerprint = '';
      if (imap.username_required_override) {
        state.promptPrimaryUsername = true;
        state.usernameInput = '';
      } else {
        state.promptPrimaryUsername = false;
        const emailLower = state.emailInput.trim().toLowerCase();
        if (imap.username && imap.username.trim().toLowerCase() !== emailLower) {
          state.usernameInput = imap.username;
        } else {
          state.usernameInput = '';
        }
      }
    }

    async function runDiscovery() {
      const email = state.emailInput.trim();
      if (!email) {
        state.errorMsg = t('journal.window.sources.email.error.imap.missing.email');
        state.errorFocusPw = false;
        paint();
        return;
      }
      state.discovering = true;
      state.discoveryError = '';
      state.errorMsg = '';
      state.oauthError = '';
      paint();
      const res = await apiRequest(DISCOVER_API, 'POST', { email });
      if (ended() || !res) return;
      state.discovering = false;
      if (!res.ok || !res.body || typeof res.body.kind !== 'string') {
        state.discovery = null;
        state.discoveryError = t('journal.window.sources.email.discover.error');
        paint();
        return;
      }
      state.discovery = res.body;
      state.discoveryError = '';
      if (res.body.imap) {
        applyImapSuggestion(res.body.imap);
      } else {
        state.promptPrimaryUsername = false;
      }
      paint();
    }

    function selectSplitChoice(choice) {
      if (!choice || !state.discovery) return;
      state.discovery = Object.assign({}, state.discovery, {
        kind: choice.kind,
        provider_name: choice.provider_name || state.discovery.provider_name,
        imap: choice.imap || null,
        help_url: choice.help_url || null,
        hint_code: choice.hint_code || null,
        choices: [],
      });
      if (choice.imap) {
        applyImapSuggestion(choice.imap);
      } else {
        state.promptPrimaryUsername = false;
      }
      state.errorMsg = '';
      paint();
    }

    function signInEndpoints() {
      return state.oauthKind === 'gmail' ? GMAIL_ENDPOINTS : OAUTH_ENDPOINTS;
    }

    // True while this kind (and, for Google, this purpose) owns the oauth* fields.
    function signInOwns(kind, purpose) {
      if (state.oauthKind !== kind) return false;
      return kind !== 'gmail' || state.gmailPurpose === purpose;
    }

    function signInFailed(code, detail) {
      if (state.oauthKind === 'gmail' && code === 'gmail_sign_in_unavailable' && state.gmailPurpose !== 'switch') {
        state.gmailUnavailable = true;
        state.oauthError = '';
        return;
      }
      state.oauthError = state.oauthKind === 'gmail'
        ? mapGmailSignInError(state.gmailPurpose, code, detail)
        : mapOAuthErrorCode(code);
    }

    function cancelEmailOAuth(silent) {
      clearOAuthPoll();
      const ctrl = state.oauthAbortController;
      if (ctrl && typeof ctrl.abort === 'function') {
        try { ctrl.abort(); } catch (_) {}
      }
      const resolver = state.oauthPasteResolver;
      state.oauthPasteResolver = null;
      if (typeof resolver === 'function') {
        resolver({ outcome: 'cancelled' });
      }
      const broker = global.solstoneOAuthBroker;
      if (broker && typeof broker.cancelActive === 'function') {
        Promise.resolve(broker.cancelActive()).catch(() => {});
      }
      if (state.oauthAttemptId) {
        apiRequest(signInEndpoints().cancel, 'POST', {}).catch(() => {});
      }
      resetOAuthUi(false);
      if (!silent) paint();
    }

    function pollEmailOAuthStatus(attemptId) {
      const statusApi = signInEndpoints().status;
      return new Promise((resolve) => {
        const tick = async () => {
          if (ended() || !state.oauthWaiting || state.oauthAttemptId !== attemptId) {
            resolve({ ok: false, reason: 'cancelled' });
            return;
          }
          const res = await apiRequest(statusApi + encodeURIComponent(attemptId), 'GET');
          if (ended() || !state.oauthWaiting || state.oauthAttemptId !== attemptId) {
            resolve({ ok: false, reason: 'cancelled' });
            return;
          }
          if (res && res.ok && res.body) {
            if (res.body.state === 'signed_in') {
              resolve({ ok: true, status: res.body.status || null });
              return;
            }
            if (res.body.state === 'failed' || res.body.state === 'expired') {
              resolve({ ok: false, reason: res.body.reason || res.body.state, detail: res.body });
              return;
            }
          }
          if (res && (res.status === 403 || res.status === 404)) {
            resolve({ ok: false, reason: (res.body && (res.body.code || res.body.reason)) || 'denied', detail: res.body || null });
            return;
          }
          state.oauthPollTimer = ctx.setTimeout(() => {
            state.oauthPollTimer = 0;
            tick();
          }, OAUTH_POLL_MS);
        };
        tick();
      });
    }

    function finishSignIn(status) {
      resetOAuthUi(false);
      state.discovery = null;
      state.reconnectMode = false;
      if (state.oauthKind === 'gmail') {
        state.gmailUnavailable = false;
        state.errorMsg = '';
      }
      applyStatus(status, false);
    }

    async function submitOAuthPaste() {
      const rawUrl = state.oauthPasteInput.trim();
      if (!rawUrl || !state.oauthAttemptId) return;
      if (typeof state.oauthPasteResolver === 'function') {
        const resolver = state.oauthPasteResolver;
        state.oauthPasteResolver = null;
        state.oauthBusy = true;
        state.oauthError = '';
        paint();
        resolver({ callbackUrl: rawUrl });
        return;
      }
      // Loopback wait screen with manual paste fallback
      const attemptId = state.oauthAttemptId;
      state.oauthBusy = true;
      state.oauthError = '';
      paint();
      const res = await apiRequest(signInEndpoints().finish + encodeURIComponent(attemptId), 'POST', {
        callback_url: rawUrl,
      });
      if (ended() || !res) return;
      if (res.ok && res.body && res.body.status) {
        finishSignIn(res.body.status);
        return;
      }
      state.oauthBusy = false;
      const code = res.body && typeof res.body.code === 'string' ? res.body.code : 'callback_invalid';
      if (isTerminalSignInCode(code)) {
        resetOAuthUi(true);
      }
      signInFailed(code, res.body);
      paint();
    }

    // One browser sign-in at a time: an open provider's OAuth (`oauth`) or
    // Sign in with Google (`gmail`). Native broker where the app offers one,
    // else the journal's own wait with a paste fallback.
    async function runBrowserSignIn(opts) {
      cancelEmailOAuth(true);
      state.oauthKind = opts.kind;
      state.gmailPurpose = opts.kind === 'gmail' ? opts.purpose : '';
      const endpoints = signInEndpoints();
      const fallbackCode = opts.kind === 'gmail' ? 'exchange_failed' : 'oauth_unavailable';

      const controller = typeof global.AbortController === 'function' ? new global.AbortController() : null;
      state.oauthAbortController = controller;
      state.oauthBusy = true;
      state.oauthError = '';
      state.errorMsg = '';
      state.oauthProviderName = opts.providerName;
      paint();

      const startAttempt = async (brokerRedirectUri) => {
        const res = await apiRequest(endpoints.start, 'POST', opts.buildPayload(brokerRedirectUri));
        if (ended() || !res) return { available: false, reason: 'cancelled' };
        if (!res.ok || !res.body || !res.body.attempt_id || !res.body.authorize_url) {
          const code = res.body && typeof res.body.code === 'string' ? res.body.code : fallbackCode;
          signInFailed(code, res.body);
          return { available: false, reason: code };
        }
        state.oauthAttemptId = res.body.attempt_id;
        state.oauthAuthorizeUrl = res.body.authorize_url;
        return {
          available: true,
          attemptId: res.body.attempt_id,
          authorizeUrl: res.body.authorize_url,
          expectedState: res.body.expected_state || '',
          redirectUri: res.body.redirect_uri || '',
        };
      };

      const broker = global.solstoneOAuthBroker;
      if (broker && typeof broker.run === 'function') {
        let out;
        try {
          out = await broker.run({
            preferences: opts.preferences,
            signal: controller ? controller.signal : undefined,
            allowDeviceCode: false,
            start: async ({ redirectUri }) => startAttempt(redirectUri || null),
            finish: async ({ attemptId, callbackUrl }) => apiRequest(
              endpoints.finish + encodeURIComponent(attemptId),
              'POST',
              { callback_url: callbackUrl }
            ),
            waitForCompletion: async ({ attemptId }) => {
              state.oauthWaiting = true;
              state.oauthPasteMode = false;
              state.oauthBusy = false;
              paint();
              return pollEmailOAuthStatus(attemptId);
            },
            onPasteFallback: ({ attemptId, authorizeUrl }) => new Promise((resolve) => {
              state.oauthAttemptId = attemptId || state.oauthAttemptId;
              state.oauthAuthorizeUrl = authorizeUrl || state.oauthAuthorizeUrl;
              state.oauthWaiting = true;
              state.oauthPasteMode = true;
              state.oauthBusy = false;
              state.oauthPasteResolver = resolve;
              paint();
            }),
          });
        } catch (_) {
          if (ended()) return;
          resetOAuthUi(true);
          signInFailed(fallbackCode, null);
          paint();
          return;
        }
        if (ended()) return;
        const directStatus = out && out.ok && out.result && out.result.ok && out.result.body && out.result.body.status;
        const polledStatus = out && out.ok && out.result && out.result.ok && out.result.status;
        if (directStatus || polledStatus) {
          finishSignIn(directStatus || polledStatus);
          return;
        }
        const errCode = (out && out.result && out.result.body && out.result.body.code)
          || (out && out.result && out.result.reason)
          || (out && out.reason)
          || (out && out.outcome)
          || (state.oauthError ? '' : 'exchange_failed');
        if (errCode === 'cancelled') {
          resetOAuthUi(false);
          paint();
          return;
        }
        const detail = (out && out.result && (out.result.body || out.result.detail)) || null;
        const prevErr = state.oauthError;
        resetOAuthUi(true);
        if (errCode) {
          signInFailed(errCode, detail);
        } else {
          state.oauthError = prevErr;
        }
        paint();
        return;
      }

      // Direct fallback when window.solstoneOAuthBroker is absent
      const started = await startAttempt(null);
      if (ended()) return;
      if (!started.available) {
        resetOAuthUi(true);
        paint();
        return;
      }
      if (typeof global.open === 'function') {
        try { global.open(started.authorizeUrl, '_blank', 'noopener,noreferrer'); } catch (_) {}
      }
      state.oauthWaiting = true;
      state.oauthPasteMode = true;
      state.oauthBusy = false;
      paint();
      const waited = await pollEmailOAuthStatus(started.attemptId);
      if (ended() || !state.oauthWaiting || state.oauthAttemptId !== started.attemptId) return;
      if (waited && waited.ok && waited.status) {
        finishSignIn(waited.status);
        return;
      }
      if (waited && waited.reason === 'cancelled') {
        resetOAuthUi(false);
        paint();
        return;
      }
      resetOAuthUi(true);
      signInFailed((waited && waited.reason) || 'expired', waited && waited.detail);
      paint();
    }

    // purpose: `connect` a new mailbox, `switch` an app-password mailbox, or
    // `reconnect` one whose Google sign-in stopped or is needed again.
    function startGmailSignIn(purpose) {
      const snap = state.status || {};
      const email = purpose === 'connect' ? '' : String(snap.account || '');
      return runBrowserSignIn({
        kind: 'gmail',
        purpose,
        providerName: GOOGLE_PROVIDER_NAME,
        preferences: GMAIL_BROKER_PREFERENCES,
        buildPayload: (brokerRedirectUri) => {
          const payload = { purpose };
          if (email) payload.email = email;
          if (brokerRedirectUri) payload.broker_redirect_uri = brokerRedirectUri;
          return payload;
        },
      });
    }

    async function startEmailOAuth(target) {
      if (!target || !target.email || !target.issuer || !target.host) return;
      return runBrowserSignIn({
        kind: 'oauth',
        providerName: target.provider_name || target.host,
        preferences: EMAIL_BROKER_PREFERENCES,
        buildPayload: (brokerRedirectUri) => {
          const payload = {
            email: target.email,
            issuer: target.issuer,
            host: target.host,
            port: Number(target.port || 993),
            tls_mode: target.tls_mode === 'starttls' ? 'starttls' : 'implicit_tls',
          };
          if (target.username) payload.username = target.username;
          if (target.provider_id) payload.provider_id = target.provider_id;
          if (brokerRedirectUri) payload.broker_redirect_uri = brokerRedirectUri;
          if (target.sent_folder_override) payload.sent_folder_override = target.sent_folder_override;
          if (Array.isArray(target.extra_owner_aliases) && target.extra_owner_aliases.length > 0) {
            payload.extra_owner_aliases = target.extra_owner_aliases;
          }
          return payload;
        },
      });
    }

    async function submitConnect(pinnedFingerprint) {
      const imapMode = state.selectedProvider === 'imap';
      const email = state.emailInput.trim();
      const pw = imapMode ? state.passwordInput : state.passwordInput.trim();
      if (!email) {
        state.errorMsg = t(imapMode
          ? 'journal.window.sources.email.error.imap.missing.email'
          : 'journal.window.sources.email.error.missing.email');
        state.errorFocusPw = false;
        paint();
        return;
      }
      if (!pw || (imapMode && !pw.trim())) {
        state.errorMsg = t(imapMode
          ? 'journal.window.sources.email.error.imap.missing.password'
          : 'journal.window.sources.email.error.missing.password');
        state.errorFocusPw = true;
        paint();
        return;
      }
      const payload = imapMode
        ? {
          provider: 'imap',
          email: email,
          password: pw,
          host: state.hostInput.trim(),
          tls_mode: state.tlsModeInput,
        }
        : {
          provider: 'gmail',
          email: email,
          app_password: pw,
        };
      if (imapMode) {
        if (!payload.host) {
          state.errorMsg = t('journal.window.sources.email.error.imap.missing.host');
          state.errorFocusPw = false;
          paint();
          return;
        }
        const portTrim = String(state.portInput || '').trim();
        if (portTrim) {
          const parsedPort = Number(portTrim);
          if (Number.isInteger(parsedPort) && parsedPort > 0 && parsedPort <= 65535) {
            payload.port = parsedPort;
          } else {
            state.errorMsg = t('journal.window.sources.email.error.invalid.input');
            state.errorFocusPw = false;
            paint();
            return;
          }
        }
        if (state.usernameInput.trim()) payload.username = state.usernameInput.trim();
        if (state.sentFolderInput.trim()) payload.sent_folder_override = state.sentFolderInput.trim();
        if (state.aliasesInput.trim()) {
          payload.extra_owner_aliases = state.aliasesInput
            .split(/[,;\n]+/)
            .map((s) => s.trim())
            .filter(Boolean);
        }
        if (pinnedFingerprint) payload.cert_sha256 = pinnedFingerprint;
      }
      state.busy = true;
      state.errorMsg = '';
      state.errorFocusPw = false;
      if (!pinnedFingerprint) state.pendingCertFingerprint = '';
      paint();
      const res = await apiRequest(CONNECT_API, 'POST', payload);
      if (ended() || !res) return;
      state.busy = false;
      if (res.ok && res.body && res.body.status) {
        state.passwordInput = '';
        state.showPassword = false;
        state.pendingCertFingerprint = '';
        state.reconnectMode = false;
        state.errorMsg = '';
        applyStatus(res.body.status, false);
        return;
      }
      const code = res.body && typeof res.body.code === 'string' ? res.body.code : '';
      if (code === 'tls_untrusted_cert' && res.body && typeof res.body.fingerprint === 'string' && res.body.loopback) {
        state.pendingCertFingerprint = res.body.fingerprint;
        state.errorMsg = '';
        state.errorFocusPw = false;
        paint();
        return;
      }
      state.pendingCertFingerprint = '';
      state.errorMsg = mapErrorCode(code, imapMode);
      state.errorFocusPw = code === 'auth_failed'
        || code === 'password_rejected'
        || code === 'auth_app_password_required'
        || code === 'app_password_required'
        || code === 'auth_password_expired'
        || code === 'password_expired'
        || (!imapMode && code === 'invalid_input');
      paint();
      if (state.errorFocusPw) {
        const pwInput = root.querySelector('#email-app-password');
        if (pwInput && typeof pwInput.focus === 'function') pwInput.focus();
      }
    }

    async function cancelScan() {
      const imapMode = isImapProvider(state.status && state.status.provider);
      state.busy = true;
      state.errorMsg = '';
      paint();
      const res = await apiRequest(SCAN_CANCEL_API, 'POST', {});
      if (ended() || !res) return;
      state.busy = false;
      if (res.ok && res.body && res.body.status) {
        applyStatus(res.body.status, false);
      } else {
        state.errorMsg = mapErrorCode(res.body && res.body.code, imapMode);
        paint();
      }
    }

    async function resumeScan() {
      const imapMode = isImapProvider(state.status && state.status.provider);
      state.busy = true;
      state.errorMsg = '';
      paint();
      const res = await apiRequest(SCAN_RESUME_API, 'POST', {});
      if (ended() || !res) return;
      state.busy = false;
      if (res.ok && res.body && res.body.status) {
        applyStatus(res.body.status, false);
      } else {
        state.errorMsg = mapErrorCode(res.body && res.body.code, imapMode);
        paint();
      }
    }

    async function submitChoice() {
      if (state.selectedTypes.length === 0) return;
      const imapMode = isImapProvider(state.status && state.status.provider);
      state.busy = true;
      state.errorMsg = '';
      paint();
      const res = await apiRequest(CHOICE_API, 'POST', {
        range: state.selectedRange,
        types: state.selectedTypes,
        attachments: state.selectedFiles,
        keep_originals: state.keepOriginals,
      });
      if (ended() || !res) return;
      state.busy = false;
      if (res.ok && res.body && res.body.status) {
        state.widenMode = false;
        state.noticeTone = '';
        state.noticeText = '';
        applyStatus(res.body.status, false);
      } else {
        state.errorMsg = mapErrorCode(res.body && res.body.code, imapMode);
        paint();
      }
    }

    async function triggerSync() {
      const imapMode = isImapProvider(state.status && state.status.provider);
      state.busy = true;
      state.errorMsg = '';
      state.noticeText = '';
      paint();
      const res = await apiRequest(SYNC_API, 'POST', {});
      if (ended() || !res) return;
      state.busy = false;
      if (res.ok && res.body && res.body.status) {
        state.noticeTone = 'ok';
        state.noticeText = t(imapMode
          ? 'journal.window.sources.email.imap.steady.check.started'
          : 'journal.window.sources.email.steady.check.started');
        applyStatus(res.body.status, false);
      } else {
        state.errorMsg = mapErrorCode(res.body && res.body.code, imapMode);
        paint();
      }
    }

    // opts.gmailRecovery: saving an app password to resume a mailbox whose
    // Google sign-in stopped or is needed again.
    async function submitNewPassword(opts) {
      const gmailRecovery = Boolean(opts && opts.gmailRecovery);
      const imapMode = isImapProvider(state.status && state.status.provider);
      const pw = imapMode ? state.newPasswordInput : state.newPasswordInput.trim();
      if (!pw || (imapMode && !pw.trim())) {
        state.errorMsg = t(imapMode
          ? 'journal.window.sources.email.error.imap.missing.password'
          : 'journal.window.sources.email.error.missing.password');
        paint();
        return;
      }
      state.busy = true;
      state.errorMsg = '';
      paint();
      const payload = imapMode ? { password: pw } : { app_password: pw };
      const res = await apiRequest(PASSWORD_API, 'PUT', payload);
      if (ended() || !res) return;
      state.busy = false;
      if (res.ok && res.body && res.body.status) {
        state.newPasswordInput = '';
        state.showNewPassword = false;
        state.replacePwOpen = false;
        state.noticeTone = 'ok';
        if (gmailRecovery) {
          state.noticeText = t('journal.window.sources.email.gmail.recover.saved');
        } else {
          state.noticeText = t(imapMode
            ? 'journal.window.sources.email.imap.attention.password.saved'
            : 'journal.window.sources.email.attention.password.saved');
        }
        applyStatus(res.body.status, false);
      } else {
        const code = res.body && typeof res.body.code === 'string' ? res.body.code : '';
        state.errorMsg = mapErrorCode(code, imapMode);
        paint();
        const input = root.querySelector('#email-new-password');
        if (input && typeof input.focus === 'function') input.focus();
      }
    }

    function askDisconnect() {
      closeModal();
      const imapMode = isImapProvider(state.status && state.status.provider);
      const oauthMode = isOAuthStatus(state.status);
      let bodyKey;
      if (isGmailApiStatus(state.status)) {
        bodyKey = 'journal.window.sources.email.gmail.disconnect.modal.body';
      } else if (oauthMode) {
        bodyKey = 'journal.window.sources.email.oauth.disconnect.modal.body';
      } else {
        bodyKey = imapMode
          ? 'journal.window.sources.email.imap.disconnect.modal.body'
          : 'journal.window.sources.email.disconnect.modal.body';
      }
      state.activeModal = frame.openConfirmModal(doc, ctx, root, {
        id: 'disconnect-gmail',
        title: t(imapMode
          ? 'journal.window.sources.email.imap.disconnect.modal.title'
          : 'journal.window.sources.email.disconnect.modal.title'),
        body: t(bodyKey),
        cancelLabel: t('journal.window.sources.selective.action.cancel'),
        confirmLabel: t('journal.window.sources.selective.action.disconnect'),
        danger: true,
        onCancel: () => { state.activeModal = null; },
        onConfirm: async (close) => {
          const res = await apiRequest(EMAIL_API, 'DELETE');
          if (ended() || !res) return;
          close(false);
          state.activeModal = null;
          if (res.ok && res.body && res.body.status) {
            state.widenMode = false;
            state.replacePwOpen = false;
            state.reconnectMode = false;
            state.errorMsg = '';
            state.noticeText = '';
            applyStatus(res.body.status, false);
          } else {
            state.errorMsg = mapErrorCode(res.body && res.body.code, imapMode);
            paint();
          }
        },
      });
    }

    async function askTrashRun(run) {
      const imapMode = isImapProvider(state.status && state.status.provider);
      state.errorMsg = '';
      const previewRes = await apiRequest(EMAIL_API + '/runs/' + encodeURIComponent(run.id) + '/delete', 'GET');
      if (ended() || !previewRes) return;
      if (!previewRes.ok || !previewRes.body) {
        state.errorMsg = t('journal.window.sources.email.error.action');
        paint();
        return;
      }
      const info = previewRes.body;
      const msgCount = Number(info.messages || run.live_messages || run.messages || 0);
      const countStr = frame.formatCount(msgCount);
      const dateStr = frame.formatShortDate(info.synced_at || run.synced_at, timeZone);

      closeModal();
      state.activeModal = frame.openConfirmModal(doc, ctx, root, {
        id: 'trash-run',
        title: t('journal.window.sources.email.runs.modal.title'),
        body: t(imapMode
          ? 'journal.window.sources.email.imap.runs.modal.body'
          : 'journal.window.sources.email.runs.modal.body', [
          ['quantity', msgCount],
          ['count', countStr],
          ['date', dateStr],
        ]),
        cancelLabel: t('journal.window.sources.selective.action.cancel'),
        confirmLabel: t('journal.window.sources.email.runs.modal.confirm', [
          ['quantity', msgCount],
          ['count', countStr],
        ]),
        danger: true,
        onCancel: () => { state.activeModal = null; },
        onConfirm: async (close) => {
          const delRes = await apiRequest(
            EMAIL_API + '/runs/' + encodeURIComponent(run.id),
            'DELETE',
            { erase: false, backups: false }
          );
          if (ended() || !delRes) return;
          close(false);
          state.activeModal = null;
          if (delRes.ok && delRes.body) {
            const moved = Number(delRes.body.moved_messages || msgCount);
            state.runReceipt = {
              messages: moved,
              trashIds: Array.isArray(delRes.body.trash_ids) ? delRes.body.trash_ids : [],
              recovered: false,
              recoverError: false,
            };
            await fetchStatus(false);
          } else {
            state.errorMsg = t('journal.window.sources.email.error.action');
            paint();
          }
        },
      });
    }

    async function recoverRunReceipt() {
      if (!state.runReceipt || !state.runReceipt.trashIds.length) return;
      state.busy = true;
      paint();
      const res = await apiRequest(TRASH_RECOVER_API, 'POST', { ids: state.runReceipt.trashIds });
      if (ended() || !res) return;
      state.busy = false;
      const failedCount = res.body && Array.isArray(res.body.failed) ? res.body.failed.length : 0;
      if (res.ok && failedCount === 0) {
        state.runReceipt = Object.assign({}, state.runReceipt, { recovered: true, recoverError: false });
        await fetchStatus(false);
      } else {
        state.runReceipt = Object.assign({}, state.runReceipt, { recoverError: true });
        paint();
      }
    }

    // ---- Shared sub-renderers ----

    function renderPasswordBox(opts) {
      const wrap = frame.el(doc, 'div', 'ss-field-grp');
      if (opts.showGoogleLink) {
        const p = frame.el(doc, 'p', 'ss-act-hint');
        p.appendChild(frame.link(
          doc,
          'ss-inline-link',
          t('journal.window.sources.email.connect.guide.step1.link'),
          GOOGLE_APP_PASSWORDS_URL,
          { target: '_blank', rel: 'noopener noreferrer' }
        ));
        wrap.appendChild(p);
      }
      const lbl = frame.text(doc, 'label', 'ss-field-lbl', opts.label, { for: opts.id });
      wrap.appendChild(lbl);
      const row = frame.el(doc, 'div', 'ss-pw-wrap');
      const input = frame.el(doc, 'input', 'ss-input', {
        id: opts.id,
        type: opts.shown ? 'text' : 'password',
        autocomplete: 'off',
        spellcheck: 'false',
        placeholder: opts.placeholder || t('journal.window.sources.email.connect.placeholder.password'),
      });
      input.value = opts.value;
      input.addEventListener('input', (e) => opts.onInput(e.target ? e.target.value : input.value));
      row.appendChild(input);

      const toggle = frame.text(
        doc,
        'button',
        'ss-pw-toggle',
        opts.shown
          ? t('journal.window.sources.selective.action.hide')
          : t('journal.window.sources.selective.action.show'),
        { type: 'button', 'aria-pressed': opts.shown ? 'true' : 'false', 'data-pw-toggle': opts.id }
      );
      toggle.addEventListener('click', opts.onToggle);
      row.appendChild(toggle);
      wrap.appendChild(row);
      return wrap;
    }

    // Attached files: names only, files on mail the owner sent, or both sides.
    // Counts are header candidates for the selected range and types.
    function renderFileChoice(body, isWiden) {
      const snap = state.status;
      const preview = state.preview;
      const filesPreview = preview && preview.files && typeof preview.files === 'object' ? preview.files : null;
      const saved = isWiden && snap && snap.choice ? snap.choice : null;
      const savedScope = saved ? normalizeFiles(saved.attachments) : null;
      const scope = state.selectedFiles;
      const work = fileWork(filesPreview, scope, savedScope);

      const sec = frame.el(doc, 'section', 'ss-choice-sec', { 'data-files-section': 'true' });
      const heading = t('journal.window.sources.email.files.heading');
      sec.appendChild(frame.text(doc, 'h2', null, heading));
      const list = frame.el(doc, 'div', 'ss-choice-list', { role: 'radiogroup', 'aria-label': heading });
      FILES_ORDER.forEach((opt) => {
        const selected = scope === opt;
        const row = frame.el(doc, 'label', selected ? 'ss-choice-row sel' : 'ss-choice-row', { 'data-files': opt });
        const left = frame.el(doc, 'span', 'ss-choice-row-l');
        const input = frame.el(doc, 'input', null, { type: 'radio', name: 'email-files', value: opt });
        input.checked = selected;
        if (selected) input.setAttribute('checked', 'checked');
        input.addEventListener('change', () => {
          state.selectedFiles = opt;
          paint();
        });
        left.appendChild(input);
        const textWrap = frame.el(doc, 'span', null);
        textWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-t', filesLabel(opt)));
        textWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-d', filesDesc(opt)));
        left.appendChild(textWrap);
        row.appendChild(left);
        if (opt !== 'names' && filesPreview) {
          const n = fileWork(filesPreview, opt, null).total.files;
          row.appendChild(frame.text(doc, 'span', 'ss-choice-row-r', t('journal.window.sources.email.files.option.count', [
            ['quantity', n],
            ['count', frame.formatCount(n)],
          ])));
        }
        list.appendChild(row);
      });
      sec.appendChild(list);

      if (scope !== 'names' && filesPreview && work.total.files > 0) {
        const c = work.total;
        const items = [
          { label: t('journal.window.sources.email.files.names.too.large'), count: c.too_large },
          { label: t('journal.window.sources.email.files.names.uncertain'), count: c.uncertain },
          { label: t('journal.window.sources.email.files.names.unsupported'), count: c.unsupported },
        ];
        if (filesPreview.pdf_reader_available === false) {
          items.push({ label: t('journal.window.sources.email.files.pdfs.deferred'), count: c.pdfs });
        }
        if (c.already_synced > 0) {
          items.push({ label: t('journal.window.sources.email.files.already.synced'), count: c.already_synced });
        }
        const fold = frame.renderLeftOutDisclosure(doc, {
          summary: t('journal.window.sources.email.files.found', [
            ['quantity', c.files],
            ['count', frame.formatCount(c.files)],
            ['size', formatBytes(c.encoded_bytes)],
          ]),
          items: items.filter((item) => item.count > 0),
          note: t('journal.window.sources.email.files.found.note'),
        });
        fold.setAttribute('data-files-breakdown', 'true');
        sec.appendChild(fold);
      }

      if (scope !== 'names') {
        const row = frame.el(doc, 'label', state.keepOriginals ? 'ss-choice-row sel' : 'ss-choice-row', { 'data-keep-originals': 'true' });
        const left = frame.el(doc, 'span', 'ss-choice-row-l');
        const cb = frame.el(doc, 'input', null, { type: 'checkbox', name: 'email-keep-originals', value: 'keep' });
        cb.checked = state.keepOriginals;
        if (state.keepOriginals) cb.setAttribute('checked', 'checked');
        cb.addEventListener('change', () => {
          state.keepOriginals = !state.keepOriginals;
          paint();
        });
        left.appendChild(cb);
        const textWrap = frame.el(doc, 'span', null);
        textWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-t', t('journal.window.sources.email.files.originals.label')));
        textWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-d', t('journal.window.sources.email.files.originals.desc')));
        left.appendChild(textWrap);
        row.appendChild(left);
        const originals = frame.el(doc, 'div', 'ss-choice-list');
        originals.appendChild(row);
        sec.appendChild(originals);
      }

      if (saved) {
        const narrowed = FILES_ORDER.indexOf(scope) < FILES_ORDER.indexOf(savedScope);
        const originalsLater = state.keepOriginals && !saved.keep_originals && scope !== 'names';
        if (narrowed) {
          sec.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.email.files.narrow.note'), { 'data-files-note': 'narrow' }));
        } else if (originalsLater) {
          sec.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.email.files.originals.later'), { 'data-files-note': 'originals' }));
        }
      }
      body.appendChild(sec);

      return {
        scope,
        newFiles: work.newFiles,
        thoughts: work.newImages,
        known: !!filesPreview,
      };
    }

    // Extra thinking for files, kept apart from the message estimate.
    function renderFileEstimate(body, files) {
      if (!files || files.scope === 'names' || !files.known) return;
      const band = frame.renderEstimateBand(doc, {
        heading: t('journal.window.sources.email.files.estimate.heading'),
        isZero: files.newFiles === 0 && files.thoughts === 0,
        zeroLine: t('journal.window.sources.email.files.estimate.zero'),
        units: [
          t('journal.window.sources.email.files.estimate.files', [['quantity', files.newFiles], ['count', frame.formatCount(files.newFiles)]]),
          t('journal.window.sources.email.files.estimate.thoughts', [['quantity', files.thoughts], ['count', frame.formatCount(files.thoughts)]]),
        ],
        glossNodes: [frame.text(doc, 'span', null, t('journal.window.sources.email.files.estimate.gloss'))],
      });
      band.setAttribute('data-files-estimate', 'true');
      body.appendChild(band);
    }

    function renderChoiceControls(body, isWiden) {
      const snap = state.status;
      const preview = state.preview;
      const covered = (preview && Array.isArray(preview.covered_ranges))
        ? preview.covered_ranges
        : (snap && snap.choice && Array.isArray(snap.choice.covered_ranges) ? snap.choice.covered_ranges : []);
      const earliest = (preview && preview.earliest_month) || (snap && snap.scan && snap.scan.earliest_month) || '';
      const ranges = (preview && preview.ranges) || { '30d': 0, '6m': 0, '1y': 0, all: 0, none: 0 };
      const rangeDeltas = (preview && preview.range_deltas) || ranges;

      if (state.previewError) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.previewError }));
      }

      const rangeOptions = RANGE_ORDER.map((preset) => {
        const totalN = Number(ranges[preset] || 0);
        const deltaN = Number(rangeDeltas[preset] || 0);
        const isCovered = isWiden && covered.indexOf(preset) !== -1 && deltaN === 0;
        const subLabel = preset === 'all' && earliest
          ? t('journal.window.sources.selective.range.all.since', [['month', earliest]])
          : '';
        let rightPrimary = '';
        let rightSub = '';
        let rightDelta = false;
        if (preset === 'none') {
          rightPrimary = t('journal.window.sources.email.choose.range.none.count');
        } else if (isCovered) {
          rightPrimary = t('journal.window.sources.selective.range.already.brought.in');
        } else if (isWiden && deltaN > 0) {
          rightPrimary = t('journal.window.sources.email.choose.range.delta', [
            ['quantity', deltaN],
            ['count', frame.formatCount(deltaN)],
          ]);
          rightDelta = true;
        } else {
          rightPrimary = t('journal.window.sources.email.choose.range.count', [
            ['quantity', totalN],
            ['count', frame.formatCount(totalN)],
          ]);
        }
        return {
          value: preset,
          label: rangeLabel(preset),
          subLabel,
          covered: isCovered,
          rightPrimary,
          rightSub,
          rightDelta,
        };
      });

      body.appendChild(frame.renderRangeChooser(doc, {
        heading: t('journal.window.sources.selective.range.heading'),
        name: 'email-range',
        options: rangeOptions,
        selected: state.selectedRange,
        helperNote: isWiden ? '' : t('journal.window.sources.email.choose.range.helper'),
        onChange: (nextRange) => {
          state.selectedRange = nextRange;
          paint();
          fetchPreview();
        },
      }));

      // Email-specific slot: phase-1 message-type checkboxes
      const typeSec = frame.el(doc, 'section', 'ss-choice-sec');
      typeSec.appendChild(frame.text(doc, 'h2', null, t('journal.window.sources.email.choose.types.heading')));
      const typeList = frame.el(doc, 'div', 'ss-choice-list');
      const typeCounts = (preview && preview.types_in_selected_range) || { replies: 0, new_messages: 0, forwards: 0 };

      TYPE_ORDER.forEach((mt) => {
        const checked = state.selectedTypes.indexOf(mt) !== -1;
        const row = frame.el(doc, 'label', checked ? 'ss-choice-row sel' : 'ss-choice-row', { 'data-type': mt });
        const left = frame.el(doc, 'span', 'ss-choice-row-l');
        const cb = frame.el(doc, 'input', null, { type: 'checkbox', name: 'email-type', value: mt });
        cb.checked = checked;
        if (checked) cb.setAttribute('checked', 'checked');
        cb.addEventListener('change', () => {
          const idx = state.selectedTypes.indexOf(mt);
          if (idx === -1) state.selectedTypes = state.selectedTypes.concat([mt]);
          else state.selectedTypes = state.selectedTypes.filter((x) => x !== mt);
          paint();
          fetchPreview();
        });
        left.appendChild(cb);
        const textWrap = frame.el(doc, 'span', null);
        textWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-t', typeLabel(mt)));
        textWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-d', typeDesc(mt)));
        left.appendChild(textWrap);
        row.appendChild(left);
        row.appendChild(frame.text(doc, 'span', 'ss-choice-row-r', frame.formatCount(typeCounts[mt] || 0)));
        typeList.appendChild(row);
      });
      typeSec.appendChild(typeList);

      const noTypes = state.selectedTypes.length === 0;
      if (noTypes) {
        typeSec.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: t('journal.window.sources.email.choose.types.validation'),
        }));
      }

      if (isWiden && snap && snap.choice && Array.isArray(snap.choice.types)) {
        const untickedAny = snap.choice.types.some((orig) => state.selectedTypes.indexOf(orig) === -1);
        if (untickedAny) {
          typeSec.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.email.widen.untick.note'), { 'data-untick-note': 'true' }));
        }
      }
      body.appendChild(typeSec);

      const files = renderFileChoice(body, isWiden);

      // 3-unit processing estimate (solstone's own units only, never money)
      const est = isWiden
        ? ((preview && preview.delta_estimate) || { segments: 0, days: 0, thoughts: 0 })
        : ((preview && preview.estimate) || { segments: 0, days: 0, thoughts: 0 });
      const effectiveCount = isWiden
        ? Number((preview && preview.delta_messages) || 0)
        : Number((preview && preview.selected_messages) || 0);
      const isZero = noTypes || effectiveCount === 0 || (!isWiden && state.selectedRange === 'none');

      const gloss1 = frame.text(doc, 'span', null, t('journal.window.sources.email.choose.estimate.gloss1'));
      const gloss2 = frame.el(doc, 'span', null);
      gloss2.appendChild(frame.text(doc, 'span', null, t('journal.window.sources.email.choose.estimate.gloss2.before') + ' '));
      gloss2.appendChild(frame.link(doc, 'ss-inline-link', t('journal.window.sources.email.choose.estimate.gloss2.link'), HEALTH_HREF));
      gloss2.appendChild(frame.text(doc, 'span', null, '.'));

      const units = isWiden
        ? [
          t('journal.window.sources.selective.estimate.new.segments', [['quantity', est.segments], ['count', frame.formatCount(est.segments)]]),
          t('journal.window.sources.selective.estimate.more.days', [['quantity', est.days], ['count', frame.formatCount(est.days)]]),
          t('journal.window.sources.selective.estimate.thoughts', [['quantity', est.thoughts], ['count', frame.formatCount(est.thoughts)]]),
        ]
        : [
          t('journal.window.sources.selective.estimate.segments', [['quantity', est.segments], ['count', frame.formatCount(est.segments)]]),
          t('journal.window.sources.selective.estimate.days', [['quantity', est.days], ['count', frame.formatCount(est.days)]]),
          t('journal.window.sources.selective.estimate.thoughts', [['quantity', est.thoughts], ['count', frame.formatCount(est.thoughts)]]),
        ];

      body.appendChild(frame.renderEstimateBand(doc, {
        heading: isWiden
          ? t('journal.window.sources.selective.estimate.delta.heading')
          : t('journal.window.sources.selective.estimate.heading'),
        isZero,
        zeroLine: t('journal.window.sources.email.choose.estimate.zero'),
        units,
        glossNodes: [gloss1, gloss2],
      }));

      renderFileEstimate(body, files);

      if (state.errorMsg) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      }

      const actions = frame.el(doc, 'div', 'ss-act-row');
      let primaryLabel;
      if (isWiden) {
        if (effectiveCount > 0) {
          primaryLabel = t('journal.window.sources.email.widen.confirm', [['quantity', effectiveCount], ['count', frame.formatCount(effectiveCount)]]);
        } else if (files.newFiles > 0) {
          primaryLabel = t('journal.window.sources.email.files.confirm');
        } else {
          primaryLabel = t('journal.window.sources.selective.action.save.choice');
        }
      } else {
        primaryLabel = (state.selectedRange === 'none' || effectiveCount === 0)
          ? t('journal.window.sources.selective.action.start.from.today')
          : t('journal.window.sources.email.choose.confirm', [['quantity', effectiveCount], ['count', frame.formatCount(effectiveCount)]]);
      }
      const confirmBtn = frame.text(doc, 'button', 'ss-btn pri', primaryLabel, {
        type: 'button',
        'data-email-action': 'confirm-choice',
      });
      if (noTypes || state.busy) {
        confirmBtn.disabled = true;
        confirmBtn.setAttribute('disabled', 'disabled');
      }
      confirmBtn.addEventListener('click', submitChoice);
      actions.appendChild(confirmBtn);

      if (isWiden) {
        const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.cancel'), {
          type: 'button',
          'data-email-action': 'cancel-widen',
        });
        cancelBtn.addEventListener('click', () => {
          state.widenMode = false;
          state.errorMsg = '';
          paint();
        });
        actions.appendChild(cancelBtn);
      } else {
        const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
          type: 'button',
          'data-email-action': 'disconnect',
        });
        discBtn.addEventListener('click', askDisconnect);
        actions.appendChild(discBtn);
      }
      body.appendChild(actions);
    }

    // ---- Screen renderers ----

    function renderOAuthWaitingPanel(parent, kind, purpose) {
      if (!state.oauthWaiting || !signInOwns(kind, purpose)) return;
      const box = frame.el(doc, 'div', 'ss-oauth-wait', { 'data-oauth-waiting': 'true' });
      box.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.oauth.waiting', [
        ['provider', state.oauthProviderName || t('journal.window.sources.email.provider.imap')],
      ])));

      const row = frame.el(doc, 'div', 'ss-act-row');
      if (isSafeHttpsUrl(state.oauthAuthorizeUrl)) {
        row.appendChild(frame.link(
          doc,
          'ss-action-link accent',
          t('journal.window.sources.email.oauth.open.again'),
          state.oauthAuthorizeUrl,
          { target: '_blank', rel: 'noopener noreferrer', 'data-email-action': 'oauth-open-again' }
        ));
      }
      const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.email.oauth.cancel'), {
        type: 'button',
        'data-email-action': 'oauth-cancel',
      });
      cancelBtn.addEventListener('click', () => cancelEmailOAuth(false));
      row.appendChild(cancelBtn);
      box.appendChild(row);

      const renderPasteForm = (container) => {
        container.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t('journal.window.sources.email.oauth.paste.label'), {
          for: 'email-oauth-callback-url',
        }));
        const wrap = frame.el(doc, 'div', 'ss-pw-wrap');
        const input = frame.el(doc, 'input', 'ss-input', {
          id: 'email-oauth-callback-url',
          type: 'text',
          autocomplete: 'off',
          spellcheck: 'false',
          placeholder: t(kind === 'gmail'
            ? 'journal.window.sources.email.gmail.paste.placeholder'
            : 'journal.window.sources.email.oauth.paste.placeholder'),
        });
        input.value = state.oauthPasteInput;
        input.addEventListener('input', (e) => {
          state.oauthPasteInput = e.target ? e.target.value : input.value;
        });
        wrap.appendChild(input);
        const submitBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.email.oauth.paste.submit'), {
          type: 'button',
          'data-email-action': 'oauth-paste-submit',
        });
        if (state.oauthBusy) {
          submitBtn.disabled = true;
          submitBtn.setAttribute('disabled', 'disabled');
        }
        submitBtn.addEventListener('click', submitOAuthPaste);
        wrap.appendChild(submitBtn);
        container.appendChild(wrap);
      };

      if (state.oauthPasteMode) {
        renderPasteForm(box);
      } else {
        const fold = frame.el(doc, 'details', 'ss-fold', { 'data-oauth-paste-fold': 'true' });
        fold.appendChild(frame.text(doc, 'summary', null, t('journal.window.sources.email.oauth.paste.summary')));
        const foldBody = frame.el(doc, 'div', 'ss-fold-body');
        renderPasteForm(foldBody);
        fold.appendChild(foldBody);
        box.appendChild(fold);
      }
      parent.appendChild(box);
    }

    // `how this works and how to revoke it` for Sign in with Google. The
    // storage line follows the host's custody tier.
    function renderGoogleTrustFold(parent, snap) {
      const fold = frame.el(doc, 'details', 'ss-fold', { 'data-gmail-trust-fold': 'true' });
      fold.appendChild(frame.text(doc, 'summary', null, t('journal.window.sources.email.connect.trust.summary')));
      const foldBody = frame.el(doc, 'div', 'ss-fold-body');
      const bullets = frame.el(doc, 'ul', 'ss-trust-bullets');
      [
        'journal.window.sources.email.gmail.fold.scan',
        'journal.window.sources.email.connect.trust.bullet2',
        'journal.window.sources.email.gmail.fold.index',
        gmailStorageKey(snap),
        'journal.window.sources.email.gmail.fold.provider',
        'journal.window.sources.email.gmail.fold.revoke',
      ].filter(Boolean).forEach((k) => bullets.appendChild(frame.text(doc, 'li', null, t(k))));
      foldBody.appendChild(bullets);
      fold.appendChild(foldBody);
      parent.appendChild(fold);
    }

    // Error, sign-in button and the browser waiting box for one Google purpose.
    function renderGmailSignInAction(parent, purpose, labelKey, primary) {
      const owned = signInOwns('gmail', purpose);
      if (owned && state.oauthError) {
        parent.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.oauthError }));
      }
      const waiting = owned && state.oauthWaiting;
      const act = frame.el(doc, 'div', 'ss-act-row');
      const btn = frame.text(
        doc,
        'button',
        primary ? 'ss-btn pri' : 'ss-btn',
        (owned && state.oauthBusy) || waiting
          ? t('journal.window.sources.email.gmail.signin.starting')
          : t(labelKey),
        { type: 'button', 'data-email-action': 'gmail-' + purpose }
      );
      const blocked = state.oauthBusy || state.oauthWaiting || state.busy
        || (purpose !== 'switch' && state.gmailUnavailable);
      if (blocked) {
        btn.disabled = true;
        btn.setAttribute('disabled', 'disabled');
      }
      btn.addEventListener('click', () => { startGmailSignIn(purpose); });
      act.appendChild(btn);
      parent.appendChild(act);
      renderOAuthWaitingPanel(parent, 'gmail', purpose);
      return waiting;
    }

    // `needs attention` for a Gmail API mailbox: Google stopped the sign-in
    // (`gmail_sign_in_stopped`) or this journal needs a fresh one
    // (`gmail_sign_in_needed`). Sign in again when offered, then the app
    // password route, then disconnect.
    function renderGmailRecovery(body, reason) {
      const snap = state.status || {};
      const offered = gmailSignInOffered(snap);
      const needed = reason === 'gmail_sign_in_needed';
      const memory = isMemoryOnlyCustody(snap);
      let alertKey;
      if (needed) {
        alertKey = gmailNeededAlertKey(snap);
      } else {
        alertKey = offered
          ? 'journal.window.sources.email.gmail.stopped.alert'
          : 'journal.window.sources.email.gmail.stopped.alert.nooffer';
      }
      body.appendChild(frame.renderNotice(doc, { tone: 'err', text: t(alertKey) }));

      if (offered) {
        if (state.gmailUnavailable) {
          body.appendChild(frame.renderNotice(doc, {
            tone: 'warn',
            text: t('journal.window.sources.email.gmail.error.unavailable'),
          }));
        }
        const waiting = renderGmailSignInAction(
          body,
          'reconnect',
          needed ? 'journal.window.sources.email.gmail.sign.in' : 'journal.window.sources.email.gmail.stopped.signin',
          true
        );
        if (!needed && !waiting) {
          body.appendChild(frame.text(doc, 'p', 'ss-act-hint', t('journal.window.sources.email.gmail.stopped.hint')));
        }
      }

      const band = frame.el(doc, 'section', 'ss-disc-card', { 'data-gmail-password-recovery': 'true' });
      band.appendChild(frame.text(doc, 'h2', null, t(offered
        ? 'journal.window.sources.email.gmail.recover.heading'
        : 'journal.window.sources.email.gmail.recover.heading.nooffer')));
      let introKey;
      if (needed && memory) {
        introKey = 'journal.window.sources.email.gmail.needed.memory.password.intro';
      } else if (offered) {
        introKey = 'journal.window.sources.email.gmail.recover.intro';
      } else {
        introKey = 'journal.window.sources.email.gmail.recover.intro.nooffer';
      }
      band.appendChild(frame.text(doc, 'p', null, t(introKey)));
      band.appendChild(frame.text(doc, 'p', 'ss-trust-surface', t('journal.window.sources.email.gmail.recover.scope')));
      band.appendChild(frame.link(
        doc,
        'ss-inline-link',
        t('journal.window.sources.email.connect.guide.step1.link'),
        GOOGLE_APP_PASSWORDS_URL,
        { target: '_blank', rel: 'noopener noreferrer' }
      ));
      const helpFold = frame.el(doc, 'details', 'ss-fold');
      helpFold.appendChild(frame.text(doc, 'summary', null, t('journal.window.sources.email.connect.help.summary')));
      const helpBody = frame.el(doc, 'div', 'ss-fold-body');
      helpBody.appendChild(frame.text(doc, 'p', null, t(offered
        ? 'journal.window.sources.email.connect.help.body.offer'
        : 'journal.window.sources.email.connect.help.body')));
      helpFold.appendChild(helpBody);
      band.appendChild(helpFold);
      band.appendChild(renderPasswordBox({
        id: 'email-new-password',
        label: t('journal.window.sources.email.connect.field.password'),
        placeholder: t('journal.window.sources.email.connect.placeholder.password'),
        value: state.newPasswordInput,
        shown: state.showNewPassword,
        showGoogleLink: false,
        onInput: (v) => { state.newPasswordInput = v; },
        onToggle: () => { state.showNewPassword = !state.showNewPassword; paint(); },
      }));
      if (state.errorMsg) {
        band.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      }
      const pwActs = frame.el(doc, 'div', 'ss-act-row');
      const saveBtn = frame.text(
        doc,
        'button',
        offered ? 'ss-btn' : 'ss-btn pri',
        t('journal.window.sources.email.gmail.recover.submit'),
        { type: 'button', 'data-email-action': 'save-password' }
      );
      if (state.busy) { saveBtn.disabled = true; saveBtn.setAttribute('disabled', 'disabled'); }
      saveBtn.addEventListener('click', () => { submitNewPassword({ gmailRecovery: true }); });
      pwActs.appendChild(saveBtn);
      band.appendChild(pwActs);
      body.appendChild(band);

      const actions = frame.el(doc, 'div', 'ss-act-row');
      const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
        type: 'button',
        'data-email-action': 'disconnect',
      });
      discBtn.addEventListener('click', askDisconnect);
      actions.appendChild(discBtn);
      body.appendChild(actions);
    }

    function renderDiscoveryCard(parent) {
      if (state.discoveryError) {
        parent.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.discoveryError }));
        return;
      }
      const d = state.discovery;
      if (!d) return;

      const isWarn = d.kind === 'forwarder' || d.kind === 'unsupported' || d.kind === 'microsoft';
      const card = frame.el(doc, 'section', isWarn ? 'ss-disc-card warn' : 'ss-disc-card', {
        'data-discovery-card': d.kind,
        'data-discovery-provider': d.provider_id || '',
      });

      if (d.kind === 'gmail') {
        card.appendChild(frame.text(doc, 'h2', null, d.provider_name || t('journal.window.sources.email.provider.gmail')));
        card.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.discover.gmail.notice', [
          ['provider', d.provider_name || t('journal.window.sources.email.provider.gmail')],
        ])));
        const act = frame.el(doc, 'div', 'ss-act-row');
        const switchBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.email.discover.gmail.switch'), {
          type: 'button',
          'data-email-action': 'switch-to-gmail',
        });
        switchBtn.addEventListener('click', () => {
          state.selectedProvider = 'gmail';
          state.discovery = null;
          state.discoveryError = '';
          state.promptPrimaryUsername = false;
          state.errorMsg = '';
          paint();
        });
        act.appendChild(switchBtn);
        card.appendChild(act);
        parent.appendChild(card);
        return;
      }

      if (d.kind === 'forwarder') {
        card.appendChild(frame.text(doc, 'h2', null, d.provider_name || d.domain));
        card.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.discover.forwarder', [
          ['provider', d.provider_name || d.domain],
        ])));
        parent.appendChild(card);
        return;
      }

      if (d.kind === 'unsupported' || d.kind === 'microsoft') {
        card.appendChild(frame.text(doc, 'h2', null, d.provider_name || d.domain));
        card.appendChild(frame.text(doc, 'p', null, mapUnsupportedReason(d.unsupported_reason)));
        parent.appendChild(card);
        return;
      }

      if (d.kind === 'manual') {
        card.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.discover.manual', [
          ['domain', d.domain || ''],
        ])));
        parent.appendChild(card);
        return;
      }

      if (d.kind === 'split_choice') {
        card.appendChild(frame.text(doc, 'h2', null, d.provider_name || d.domain));
        const hint = mapHintCode(d.hint_code);
        if (hint) card.appendChild(frame.text(doc, 'p', null, hint));
        const choicesWrap = frame.el(doc, 'div', 'ss-disc-choices');
        (Array.isArray(d.choices) ? d.choices : []).forEach((ch) => {
          const btn = frame.text(doc, 'button', 'ss-btn', ch.provider_name || ch.id, {
            type: 'button',
            'data-split-choice': ch.id,
          });
          btn.addEventListener('click', () => selectSplitChoice(ch));
          choicesWrap.appendChild(btn);
        });
        card.appendChild(choicesWrap);
        if (isSafeHttpsUrl(d.help_url)) {
          card.appendChild(frame.link(
            doc,
            'ss-inline-link',
            t('journal.window.sources.email.discover.help.generic'),
            d.help_url,
            { target: '_blank', rel: 'noopener noreferrer' }
          ));
        }
        parent.appendChild(card);
        return;
      }

      // Detected IMAP / Proton Bridge / OAuth-and-Password card
      const headingText = d.imap && d.imap.host && d.imap.port
        ? t('journal.window.sources.email.discover.detected', [
          ['provider', d.provider_name || d.imap.host],
          ['host', d.imap.host],
          ['port', String(d.imap.port)],
        ])
        : (d.provider_name || d.domain);
      card.appendChild(frame.text(doc, 'h2', null, headingText));

      if (d.kind === 'oauth_and_password' && d.oauth && d.oauth.issuer && d.imap) {
        if (d.oauth.read_write_scope) {
          card.appendChild(frame.text(doc, 'p', 'ss-trust-surface', t('journal.window.sources.email.oauth.scope.disclosure', [
            ['provider', d.provider_name || d.imap.host],
          ]), { 'data-oauth-scope-disclosure': 'true' }));
        }
        const hint = mapHintCode(d.hint_code);
        if (hint) card.appendChild(frame.text(doc, 'p', null, hint));

        const oauthOwned = signInOwns('oauth');
        if (!(state.oauthWaiting && oauthOwned)) {
          const act = frame.el(doc, 'div', 'ss-act-row');
          const oauthBtn = frame.text(
            doc,
            'button',
            'ss-btn pri',
            state.oauthBusy && oauthOwned
              ? t('journal.window.sources.email.oauth.signin.starting')
              : t('journal.window.sources.email.oauth.signin', [['provider', d.provider_name || d.imap.host]]),
            { type: 'button', 'data-email-action': 'oauth-start' }
          );
          if (state.oauthBusy || state.oauthWaiting || state.busy) {
            oauthBtn.disabled = true;
            oauthBtn.setAttribute('disabled', 'disabled');
          }
          oauthBtn.addEventListener('click', () => {
            const aliases = state.aliasesInput.trim()
              ? state.aliasesInput.split(/[,;\n]+/).map((s) => s.trim()).filter(Boolean)
              : [];
            startEmailOAuth({
              email: state.emailInput.trim() || d.email,
              username: state.usernameInput.trim() || undefined,
              provider_id: d.provider_id || undefined,
              provider_name: d.provider_name || d.imap.host,
              issuer: d.oauth.issuer,
              host: state.hostInput.trim() || d.imap.host,
              port: Number(state.portInput || d.imap.port || 993),
              tls_mode: state.tlsModeInput || d.imap.tls_mode || 'implicit_tls',
              sent_folder_override: state.sentFolderInput.trim() || undefined,
              extra_owner_aliases: aliases,
            });
          });
          act.appendChild(oauthBtn);
          card.appendChild(act);
        }

        renderOAuthWaitingPanel(card, 'oauth');
        if (state.oauthError && oauthOwned) {
          card.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.oauthError }));
        }
        card.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.email.oauth.or.password')));
      } else {
        const hint = mapHintCode(d.hint_code);
        if (hint) card.appendChild(frame.text(doc, 'p', null, hint));
      }

      if (isSafeHttpsUrl(d.help_url)) {
        const linkText = d.kind === 'proton_bridge'
          ? t('journal.window.sources.email.discover.help.bridge')
          : t('journal.window.sources.email.discover.help.link', [
            ['provider', d.provider_name || d.domain],
          ]);
        card.appendChild(frame.link(
          doc,
          'ss-inline-link',
          linkText,
          d.help_url,
          { target: '_blank', rel: 'noopener noreferrer', 'data-discovery-help': 'true' }
        ));
      }
      parent.appendChild(card);
    }

    function renderConnectScreen(body) {
      const imapMode = state.selectedProvider === 'imap';
      // Sign in with Google sits above a collapsed app-password route; with no
      // offer, the app-password screen stands alone as before.
      const gmailOffered = !imapMode && gmailSignInOffered(state.status);

      // Provider picker: Gmail (guided) + IMAP (any IMAP server)
      const provGrp = frame.el(doc, 'div', 'ss-field-grp');
      provGrp.appendChild(frame.text(doc, 'span', 'ss-field-lbl', t('journal.window.sources.email.connect.provider.label')));
      const provRow = frame.el(doc, 'div', 'ss-prov-row');

      [
        {
          id: 'gmail',
          name: t('journal.window.sources.email.provider.gmail'),
          sub: t(gmailSignInOffered(state.status)
            ? 'journal.window.sources.email.provider.auth.kind.offer'
            : 'journal.window.sources.email.provider.auth.kind'),
        },
        {
          id: 'imap',
          name: t('journal.window.sources.email.provider.imap'),
          sub: t('journal.window.sources.email.provider.imap.kind'),
        },
      ].forEach((opt) => {
        const selected = state.selectedProvider === opt.id;
        const btn = frame.el(doc, 'button', selected ? 'ss-prov-opt sel' : 'ss-prov-opt', {
          type: 'button',
          'data-provider': opt.id,
          'aria-pressed': selected ? 'true' : 'false',
        });
        const provText = frame.el(doc, 'span', null);
        provText.appendChild(frame.text(doc, 'span', 'ss-prov-name', opt.name));
        provText.appendChild(frame.text(doc, 'span', 'ss-prov-sub', opt.sub));
        btn.appendChild(provText);
        btn.addEventListener('click', () => {
          if (state.selectedProvider === opt.id) return;
          cancelEmailOAuth(true);
          state.selectedProvider = opt.id;
          state.discovery = null;
          state.discoveryError = '';
          state.promptPrimaryUsername = false;
          state.errorMsg = '';
          state.pendingCertFingerprint = '';
          paint();
        });
        provRow.appendChild(btn);
      });
      provGrp.appendChild(provRow);
      provGrp.appendChild(frame.text(doc, 'p', 'ss-prov-note', t('journal.window.sources.email.connect.provider.note')));
      body.appendChild(provGrp);

      let routeParent = body;
      if (gmailOffered) {
        // Two-tier Trust Claim Disclosure for Sign in with Google
        const googleTrust = frame.el(doc, 'section', 'ss-trust-block', { 'data-gmail-trust': 'true' });
        googleTrust.appendChild(frame.text(doc, 'p', 'ss-trust-surface', t('journal.window.sources.email.gmail.trust.surface')));
        renderGoogleTrustFold(googleTrust, state.status);
        body.appendChild(googleTrust);
        if (state.gmailUnavailable) {
          body.appendChild(frame.renderNotice(doc, {
            tone: 'warn',
            text: t('journal.window.sources.email.gmail.error.unavailable'),
          }));
        }
        const waiting = renderGmailSignInAction(body, 'connect', 'journal.window.sources.email.gmail.sign.in', true);
        if (!waiting) {
          body.appendChild(frame.text(doc, 'p', 'ss-act-hint', t(isMemoryOnlyCustody(state.status)
            ? 'journal.window.sources.email.gmail.reassure.memory'
            : 'journal.window.sources.email.gmail.reassure')));
        }

        // The app-password route, collapsed below, with its own disclosure
        const routeAttrs = { 'data-gmail-password-route': 'true' };
        if (state.gmailPasswordFoldOpen || state.gmailUnavailable || state.errorMsg || state.busy) {
          routeAttrs.open = 'open';
        }
        const route = frame.el(doc, 'details', 'ss-fold', routeAttrs);
        route.addEventListener('toggle', () => { state.gmailPasswordFoldOpen = Boolean(route.open); });
        route.appendChild(frame.text(doc, 'summary', null, t('journal.window.sources.email.gmail.password.route')));
        routeParent = frame.el(doc, 'div', 'ss-fold-body');
        route.appendChild(routeParent);
        body.appendChild(route);
      }

      // Two-tier Trust Claim Disclosure
      const trust = frame.el(doc, 'section', 'ss-trust-block');
      trust.appendChild(frame.text(doc, 'p', 'ss-trust-surface', t(imapMode
        ? 'journal.window.sources.email.connect.imap.trust.surface'
        : 'journal.window.sources.email.connect.trust.surface')));
      const trustFold = frame.el(doc, 'details', 'ss-fold');
      trustFold.appendChild(frame.text(doc, 'summary', null, t(gmailOffered
        ? 'journal.window.sources.email.gmail.password.fold.summary'
        : 'journal.window.sources.email.connect.trust.summary')));
      const trustBody = frame.el(doc, 'div', 'ss-fold-body');
      const bullets = frame.el(doc, 'ul', 'ss-trust-bullets');
      let bulletKeys;
      if (imapMode) {
        bulletKeys = [
          'journal.window.sources.email.connect.imap.trust.bullet1',
          'journal.window.sources.email.connect.imap.trust.bullet2',
          'journal.window.sources.email.connect.imap.trust.bullet3',
          'journal.window.sources.email.connect.imap.trust.bullet4',
        ];
      } else if (gmailOffered) {
        bulletKeys = [
          'journal.window.sources.email.gmail.password.fold.scan',
          'journal.window.sources.email.connect.trust.bullet2',
          'journal.window.sources.email.gmail.password.fold.index',
          'journal.window.sources.email.gmail.password.fold.revoke',
        ];
      } else {
        bulletKeys = [
          'journal.window.sources.email.connect.trust.bullet1',
          'journal.window.sources.email.connect.trust.bullet2',
          'journal.window.sources.email.connect.trust.bullet3',
          'journal.window.sources.email.connect.trust.bullet4',
        ];
      }
      bulletKeys.forEach((k) => bullets.appendChild(frame.text(doc, 'li', null, t(k))));
      trustBody.appendChild(bullets);
      trustFold.appendChild(trustBody);
      trust.appendChild(trustFold);
      routeParent.appendChild(trust);

      if (!imapMode) {
        // 3-step Google app password guide
        const guide = frame.el(doc, 'section', 'ss-guide-box');
        guide.appendChild(frame.text(doc, 'h2', null, t('journal.window.sources.email.connect.guide.heading')));
        const steps = frame.el(doc, 'ol', 'ss-guide-steps');
        const step1 = frame.el(doc, 'li', null);
        step1.appendChild(frame.link(
          doc,
          'ss-inline-link',
          t('journal.window.sources.email.connect.guide.step1.link'),
          GOOGLE_APP_PASSWORDS_URL,
          { target: '_blank', rel: 'noopener noreferrer' }
        ));
        step1.appendChild(frame.text(doc, 'span', null, ' ' + t('journal.window.sources.email.connect.guide.step1.after')));
        steps.appendChild(step1);
        steps.appendChild(frame.text(doc, 'li', null, t('journal.window.sources.email.connect.guide.step2')));
        steps.appendChild(frame.text(doc, 'li', null, t('journal.window.sources.email.connect.guide.step3')));
        guide.appendChild(steps);

        const helpFold = frame.el(doc, 'details', 'ss-fold');
        helpFold.appendChild(frame.text(doc, 'summary', null, t('journal.window.sources.email.connect.help.summary')));
        const helpBody = frame.el(doc, 'div', 'ss-fold-body');
        helpBody.appendChild(frame.text(doc, 'p', null, t(gmailOffered
          ? 'journal.window.sources.email.connect.help.body.offer'
          : 'journal.window.sources.email.connect.help.body')));
        helpFold.appendChild(helpBody);
        guide.appendChild(helpFold);
        routeParent.appendChild(guide);
      }

      // Credentials form
      const form = frame.el(doc, 'form', null, { 'data-email-form': 'connect' });
      form.addEventListener('submit', (e) => {
        if (e && typeof e.preventDefault === 'function') e.preventDefault();
        submitConnect();
      });

      const grid = frame.el(doc, 'div', 'ss-input-grid');
      const emailField = frame.el(doc, 'div', null);
      emailField.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t(imapMode
        ? 'journal.window.sources.email.connect.imap.field.email'
        : 'journal.window.sources.email.connect.field.email'), { for: 'email-address' }));
      const emailInput = frame.el(doc, 'input', 'ss-input', {
        id: 'email-address',
        type: 'email',
        autocomplete: 'email',
        spellcheck: 'false',
        placeholder: t(imapMode
          ? 'journal.window.sources.email.connect.imap.placeholder.email'
          : 'journal.window.sources.email.connect.placeholder.email'),
      });
      emailInput.value = state.emailInput;
      emailInput.addEventListener('input', (e) => {
        state.emailInput = e.target ? e.target.value : emailInput.value;
      });
      if (imapMode) {
        const emailRow = frame.el(doc, 'div', 'ss-pw-wrap');
        emailRow.appendChild(emailInput);
        const discoverBtn = frame.text(
          doc,
          'button',
          'ss-pw-toggle',
          state.discovering
            ? t('journal.window.sources.email.discover.checking')
            : t('journal.window.sources.email.discover.action'),
          { type: 'button', 'data-email-action': 'discover' }
        );
        if (state.discovering || state.busy || state.oauthBusy) {
          discoverBtn.disabled = true;
          discoverBtn.setAttribute('disabled', 'disabled');
        }
        discoverBtn.addEventListener('click', runDiscovery);
        emailRow.appendChild(discoverBtn);
        emailField.appendChild(emailRow);
      } else {
        emailField.appendChild(emailInput);
      }
      grid.appendChild(emailField);

      const pwField = frame.el(doc, 'div', null);
      pwField.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t(imapMode
        ? 'journal.window.sources.email.connect.imap.field.password'
        : 'journal.window.sources.email.connect.field.password'), { for: 'email-app-password' }));
      const pwWrap = frame.el(doc, 'div', 'ss-pw-wrap');
      const pwInput = frame.el(doc, 'input', 'ss-input', {
        id: 'email-app-password',
        type: state.showPassword ? 'text' : 'password',
        autocomplete: 'off',
        spellcheck: 'false',
        placeholder: t(imapMode
          ? 'journal.window.sources.email.connect.imap.placeholder.password'
          : 'journal.window.sources.email.connect.placeholder.password'),
      });
      pwInput.value = state.passwordInput;
      pwInput.addEventListener('input', (e) => {
        state.passwordInput = e.target ? e.target.value : pwInput.value;
      });
      pwWrap.appendChild(pwInput);
      const pwToggle = frame.text(
        doc,
        'button',
        'ss-pw-toggle',
        state.showPassword
          ? t('journal.window.sources.selective.action.hide')
          : t('journal.window.sources.selective.action.show'),
        { type: 'button', 'aria-pressed': state.showPassword ? 'true' : 'false', 'data-pw-toggle': 'email-app-password' }
      );
      pwToggle.addEventListener('click', () => {
        state.showPassword = !state.showPassword;
        paint();
      });
      pwWrap.appendChild(pwToggle);
      pwField.appendChild(pwWrap);
      grid.appendChild(pwField);

      if (imapMode) {
        const hostField = frame.el(doc, 'div', null);
        hostField.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t('journal.window.sources.email.connect.imap.field.host'), { for: 'email-imap-host' }));
        const hostInput = frame.el(doc, 'input', 'ss-input', {
          id: 'email-imap-host',
          type: 'text',
          autocomplete: 'off',
          spellcheck: 'false',
          placeholder: t('journal.window.sources.email.connect.imap.placeholder.host'),
        });
        hostInput.value = state.hostInput;
        hostInput.addEventListener('input', (e) => {
          state.hostInput = e.target ? e.target.value : hostInput.value;
          state.pendingCertFingerprint = '';
        });
        hostField.appendChild(hostInput);
        grid.appendChild(hostField);

        const tlsField = frame.el(doc, 'div', null);
        tlsField.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t('journal.window.sources.email.connect.imap.field.tls'), { for: 'email-imap-tls' }));
        const tlsSelect = frame.el(doc, 'select', 'ss-input', { id: 'email-imap-tls' });
        [
          ['implicit_tls', t('journal.window.sources.email.connect.imap.tls.implicit')],
          ['starttls', t('journal.window.sources.email.connect.imap.tls.starttls')],
        ].forEach((pair) => {
          const opt = frame.text(doc, 'option', null, pair[1], { value: pair[0] });
          if (state.tlsModeInput === pair[0]) opt.setAttribute('selected', 'selected');
          tlsSelect.appendChild(opt);
        });
        tlsSelect.value = state.tlsModeInput;
        tlsSelect.addEventListener('change', (e) => {
          const nextMode = e.target ? e.target.value : tlsSelect.value;
          state.tlsModeInput = nextMode === 'starttls' ? 'starttls' : 'implicit_tls';
          if (!state.portTouched || state.portInput === '993' || state.portInput === '143') {
            state.portInput = state.tlsModeInput === 'starttls' ? '143' : '993';
          }
          state.pendingCertFingerprint = '';
          paint();
        });
        tlsField.appendChild(tlsSelect);
        grid.appendChild(tlsField);

        const portField = frame.el(doc, 'div', null);
        portField.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t('journal.window.sources.email.connect.imap.field.port'), { for: 'email-imap-port' }));
        const portInput = frame.el(doc, 'input', 'ss-input', {
          id: 'email-imap-port',
          type: 'text',
          inputmode: 'numeric',
          autocomplete: 'off',
          spellcheck: 'false',
        });
        portInput.value = state.portInput;
        portInput.addEventListener('input', (e) => {
          state.portInput = e.target ? e.target.value : portInput.value;
          state.portTouched = true;
          state.pendingCertFingerprint = '';
        });
        portField.appendChild(portInput);
        grid.appendChild(portField);
      }
      if (imapMode) {
        renderDiscoveryCard(form);
      }
      form.appendChild(grid);

      if (imapMode) {
        const advAttrs = { 'data-imap-advanced': 'true' };
        if (state.promptPrimaryUsername) advAttrs.open = 'open';
        const advFold = frame.el(doc, 'details', 'ss-fold', advAttrs);
        advFold.appendChild(frame.text(doc, 'summary', null, t('journal.window.sources.email.connect.imap.advanced.summary')));
        const advBody = frame.el(doc, 'div', 'ss-fold-body');
        if (state.promptPrimaryUsername) {
          advBody.appendChild(frame.renderNotice(doc, {
            tone: 'warn',
            text: t('journal.window.sources.email.discover.primary.username.note'),
          }));
        }
        const advGrid = frame.el(doc, 'div', 'ss-input-grid');

        const userField = frame.el(doc, 'div', null);
        userField.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t('journal.window.sources.email.connect.imap.field.username'), { for: 'email-imap-username' }));
        const userInput = frame.el(doc, 'input', 'ss-input', {
          id: 'email-imap-username',
          type: 'text',
          autocomplete: 'username',
          spellcheck: 'false',
          placeholder: t('journal.window.sources.email.connect.imap.placeholder.username'),
        });
        userInput.value = state.usernameInput;
        userInput.addEventListener('input', (e) => {
          state.usernameInput = e.target ? e.target.value : userInput.value;
        });
        userField.appendChild(userInput);
        advGrid.appendChild(userField);

        const sentField = frame.el(doc, 'div', null);
        sentField.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t('journal.window.sources.email.connect.imap.field.sent'), { for: 'email-imap-sent' }));
        const sentInput = frame.el(doc, 'input', 'ss-input', {
          id: 'email-imap-sent',
          type: 'text',
          autocomplete: 'off',
          spellcheck: 'false',
          placeholder: t('journal.window.sources.email.connect.imap.placeholder.sent'),
        });
        sentInput.value = state.sentFolderInput;
        sentInput.addEventListener('input', (e) => {
          state.sentFolderInput = e.target ? e.target.value : sentInput.value;
        });
        sentField.appendChild(sentInput);
        advGrid.appendChild(sentField);

        const aliasField = frame.el(doc, 'div', null);
        aliasField.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t('journal.window.sources.email.connect.imap.field.aliases'), { for: 'email-imap-aliases' }));
        const aliasInput = frame.el(doc, 'input', 'ss-input', {
          id: 'email-imap-aliases',
          type: 'text',
          autocomplete: 'off',
          spellcheck: 'false',
          placeholder: t('journal.window.sources.email.connect.imap.placeholder.aliases'),
        });
        aliasInput.value = state.aliasesInput;
        aliasInput.addEventListener('input', (e) => {
          state.aliasesInput = e.target ? e.target.value : aliasInput.value;
        });
        aliasField.appendChild(aliasInput);
        advGrid.appendChild(aliasField);

        advBody.appendChild(advGrid);
        advFold.appendChild(advBody);
        form.appendChild(advFold);
      }

      if (imapMode && state.pendingCertFingerprint) {
        const fpNotice = frame.renderNotice(doc, {
          tone: 'warn',
          children: [
            frame.text(doc, 'p', null, t('journal.window.sources.email.connect.imap.cert.notice')),
            frame.text(doc, 'p', 'ss-mono', t('journal.window.sources.email.connect.imap.cert.fingerprint', [
              ['fingerprint', state.pendingCertFingerprint],
            ]), { 'data-cert-fingerprint': state.pendingCertFingerprint }),
          ],
        });
        form.appendChild(fpNotice);
      }

      if (state.errorMsg) {
        form.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      }

      const actions = frame.el(doc, 'div', 'ss-act-row');
      if (imapMode && state.pendingCertFingerprint) {
        const trustBtn = frame.text(
          doc,
          'button',
          'ss-btn pri',
          state.busy
            ? t('journal.window.sources.email.connect.submitting')
            : t('journal.window.sources.email.connect.imap.cert.trust'),
          { type: 'button', 'data-email-action': 'trust-cert' }
        );
        if (state.busy) {
          trustBtn.disabled = true;
          trustBtn.setAttribute('disabled', 'disabled');
        }
        trustBtn.addEventListener('click', () => submitConnect(state.pendingCertFingerprint));
        actions.appendChild(trustBtn);
      }
      const submitBtn = frame.text(
        doc,
        'button',
        imapMode && state.pendingCertFingerprint ? 'ss-btn' : 'ss-btn pri',
        state.busy
          ? t('journal.window.sources.email.connect.submitting')
          : t('journal.window.sources.email.connect.submit'),
        { type: 'submit', 'data-email-action': 'connect' }
      );
      if (state.busy) {
        submitBtn.disabled = true;
        submitBtn.setAttribute('disabled', 'disabled');
      }
      actions.appendChild(submitBtn);
      if (state.reconnectMode) {
        const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.cancel'), { type: 'button' });
        cancelBtn.addEventListener('click', () => {
          state.reconnectMode = false;
          state.pendingCertFingerprint = '';
          state.errorMsg = '';
          paint();
        });
        actions.appendChild(cancelBtn);
      }
      form.appendChild(actions);
      form.appendChild(frame.text(doc, 'p', 'ss-act-hint', t('journal.window.sources.email.connect.reassurance')));
      routeParent.appendChild(form);
    }

    function renderScanScreen(body, paused) {
      const scan = (state.status && state.status.scan) || {};
      const checked = Number(scan.checked || 0);
      const total = Number(scan.total || 0);
      const sentFound = Number(scan.sent_found || 0);
      const earliest = scan.earliest_month || '\u2014';

      body.appendChild(frame.text(doc, 'h2', 'ss-section-heading', t('journal.window.sources.email.scan.heading')));
      body.appendChild(frame.renderProgress(doc, {
        value: checked,
        max: total,
        paused: paused,
        label: t('journal.window.sources.email.scan.progress', [
          ['checked', frame.formatCount(checked)],
          ['total', frame.formatCount(total)],
        ]),
      }));

      const stats = frame.el(doc, 'div', 'ss-stat-row');
      [
        [frame.formatCount(sentFound), t('journal.window.sources.email.scan.stat.sent')],
        [earliest, t('journal.window.sources.email.scan.stat.earliest')],
        ['0', t('journal.window.sources.email.scan.stat.bodies')],
      ].forEach((pair) => {
        const box = frame.el(doc, 'div', 'ss-stat-box');
        box.appendChild(frame.text(doc, 'span', 'ss-stat-val', pair[0]));
        box.appendChild(frame.text(doc, 'span', 'ss-stat-lbl', pair[1]));
        stats.appendChild(box);
      });
      body.appendChild(stats);

      if (paused) {
        body.appendChild(frame.renderNotice(doc, {
          tone: 'warn',
          text: t('journal.window.sources.email.scan.paused.notice', [
            ['checked', frame.formatCount(checked)],
            ['total', frame.formatCount(total)],
          ]),
        }));
      } else {
        body.appendChild(frame.text(doc, 'p', 'ss-act-hint', t('journal.window.sources.email.scan.reassurance')));
      }

      if (state.errorMsg) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      }

      const actions = frame.el(doc, 'div', 'ss-act-row');
      if (paused) {
        const resumeBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.email.scan.resume'), {
          type: 'button',
          'data-email-action': 'resume-scan',
        });
        if (state.busy) { resumeBtn.disabled = true; resumeBtn.setAttribute('disabled', 'disabled'); }
        resumeBtn.addEventListener('click', resumeScan);
        actions.appendChild(resumeBtn);

        const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
          type: 'button',
          'data-email-action': 'disconnect',
        });
        discBtn.addEventListener('click', askDisconnect);
        actions.appendChild(discBtn);
      } else {
        const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.email.scan.cancel'), {
          type: 'button',
          'data-email-action': 'cancel-scan',
        });
        if (state.busy) { cancelBtn.disabled = true; cancelBtn.setAttribute('disabled', 'disabled'); }
        cancelBtn.addEventListener('click', cancelScan);
        actions.appendChild(cancelBtn);
      }
      body.appendChild(actions);
    }

    function renderChooseScreen(body) {
      const snap = state.status || {};
      const scan = snap.scan || {};
      const acc = snap.accounting || {};
      const lo = (state.preview && state.preview.left_out) || acc.left_out || { total: 0 };
      const scannedCount = frame.formatCount(scan.checked || scan.total || 0);
      const eligibleCount = Number(scan.eligible_sent || 0);
      const earliest = (state.preview && state.preview.earliest_month) || scan.earliest_month || '';

      body.appendChild(frame.text(doc, 'h2', 'ss-section-heading', t('journal.window.sources.email.choose.heading')));

      let summaryLine;
      if (eligibleCount === 0) {
        summaryLine = t('journal.window.sources.email.choose.summary.no.sent', [['scanned', scannedCount]]);
      } else if (lo.total > 0 && earliest) {
        summaryLine = t('journal.window.sources.email.choose.summary', [
          ['scanned', scannedCount],
          ['eligible', frame.formatCount(eligibleCount)],
          ['earliest', earliest],
          ['left_out', frame.formatCount(lo.total)],
        ]);
      } else {
        summaryLine = t('journal.window.sources.email.choose.summary.no.leftout', [
          ['scanned', scannedCount],
          ['eligible', frame.formatCount(eligibleCount)],
          ['earliest', earliest || t('journal.window.sources.selective.range.all')],
        ]);
      }
      body.appendChild(frame.text(doc, 'p', 'ss-detail-lede', summaryLine));

      const capWarning = (state.preview && state.preview.folder_cap_warning) || scan.folder_cap_warning;
      if (capWarning) {
        body.appendChild(frame.renderNotice(doc, {
          tone: 'warn',
          text: t('journal.window.sources.email.choose.folder.cap'),
        }));
      }

      if (lo.total > 0) {
        body.appendChild(frame.renderLeftOutDisclosure(doc, {
          summary: t('journal.window.sources.email.choose.left.out.summary', [['count', frame.formatCount(lo.total)]]),
          items: leftOutItems(lo),
          note: t('journal.window.sources.email.choose.left.out.note'),
        }));
      }

      renderChoiceControls(body, false);
    }

    function renderFetchingScreen(body) {
      const sync = (state.status && state.status.sync) || {};
      const done = Number(sync.done || 0);
      const total = Number(sync.total || 0);

      body.appendChild(frame.text(doc, 'h2', 'ss-section-heading', t('journal.window.sources.email.fetch.heading')));
      body.appendChild(frame.renderProgress(doc, {
        value: done,
        max: total,
        paused: false,
        label: t('journal.window.sources.email.fetch.progress', [
          ['done', frame.formatCount(done)],
          ['total', frame.formatCount(total)],
        ]),
      }));
      body.appendChild(frame.text(doc, 'p', 'ss-act-hint', t('journal.window.sources.email.fetch.explanation')));
      const actions = frame.el(doc, 'div', 'ss-act-row');
      actions.appendChild(frame.link(doc, 'ss-action-link', t('journal.window.sources.email.fetch.status.link'), HEALTH_HREF));
      body.appendChild(actions);
    }

    function renderSteadyScreen(body) {
      const snap = state.status || {};
      if (state.widenMode) {
        body.appendChild(frame.text(doc, 'h2', 'ss-section-heading', t('journal.window.sources.email.widen.heading')));
        body.appendChild(frame.text(doc, 'p', 'ss-detail-lede', t('journal.window.sources.email.widen.intro')));
        renderChoiceControls(body, true);
        return;
      }

      if (state.noticeText) {
        body.appendChild(frame.renderNotice(doc, { tone: state.noticeTone || 'ok', text: state.noticeText }));
      }
      if (state.errorMsg) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      }

      // One-time receipt after switching from an app password
      if (snap.gmail_switch_receipt === true && isGmailApiStatus(snap)) {
        const receiptActs = frame.el(doc, 'span', 'ss-receipt-actions');
        receiptActs.appendChild(frame.link(
          doc,
          'ss-action-link',
          t('journal.window.sources.email.connect.guide.step1.link'),
          GOOGLE_APP_PASSWORDS_URL,
          { target: '_blank', rel: 'noopener noreferrer' }
        ));
        body.appendChild(frame.renderNotice(doc, {
          tone: 'ok',
          children: [
            frame.text(doc, 'span', null, t('journal.window.sources.email.gmail.switch.receipt')),
            receiptActs,
          ],
        }));
      }

      // Per-run Trash inline receipt
      if (state.runReceipt) {
        if (state.runReceipt.recovered) {
          body.appendChild(frame.renderNotice(doc, {
            tone: 'ok',
            text: t('journal.window.sources.email.runs.receipt.recovered'),
          }));
        } else if (state.runReceipt.recoverError) {
          const children = [
            frame.text(doc, 'span', null, t('journal.window.sources.email.runs.receipt.recover.failed')),
            frame.el(doc, 'span', 'ss-receipt-actions'),
          ];
          children[1].appendChild(frame.link(doc, 'ss-action-link', t('journal.window.sources.email.runs.receipt.open.trash'), TRASH_HREF));
          body.appendChild(frame.renderNotice(doc, { tone: 'err', children }));
        } else {
          const movedCount = state.runReceipt.messages;
          const actSpan = frame.el(doc, 'span', 'ss-receipt-actions');
          if (state.runReceipt.trashIds.length > 0) {
            const recBtn = frame.text(doc, 'button', 'ss-receipt-btn', t('journal.window.sources.email.runs.receipt.recover'), {
              type: 'button',
              'data-email-action': 'recover-run',
            });
            recBtn.addEventListener('click', recoverRunReceipt);
            actSpan.appendChild(recBtn);
          }
          actSpan.appendChild(frame.link(doc, 'ss-action-link', t('journal.window.sources.email.runs.receipt.open.trash'), TRASH_HREF));
          body.appendChild(frame.renderNotice(doc, {
            tone: 'ok',
            children: [
              frame.text(doc, 'span', null, t('journal.window.sources.email.runs.receipt.moved', [
                ['quantity', movedCount],
                ['count', frame.formatCount(movedCount)],
              ])),
              actSpan,
            ],
          }));
        }
      }

      // AC 5 facts block
      const acc = snap.accounting || {};
      const scan = snap.scan || {};
      const sync = snap.sync || {};
      const choice = snap.choice || null;
      const lo = acc.left_out || { total: 0 };
      const nowMs = nowFn();

      const facts = [];
      if (isGmailMailbox(snap) && (isPasswordAuth(snap) || isGmailApiStatus(snap))) {
        const viaGoogle = isGmailApiStatus(snap);
        facts.push({
          key: 'connected_with',
          label: t('journal.window.sources.email.steady.fact.connected'),
          value: t(viaGoogle
            ? 'journal.window.sources.email.steady.fact.connected.google'
            : 'journal.window.sources.email.steady.fact.connected.password'),
          sub: t(viaGoogle
            ? 'journal.window.sources.email.steady.fact.connected.google.sub'
            : 'journal.window.sources.email.steady.fact.connected.password.sub'),
        });
      }
      facts.push(
        {
          key: 'sent',
          label: t('journal.window.sources.email.steady.fact.sent'),
          value: frame.formatCount(acc.sent_total || 0),
          sub: scan.earliest_month
            ? t('journal.window.sources.email.steady.fact.sent.span', [['earliest', scan.earliest_month]])
            : '',
        },
        {
          key: 'in_journal',
          label: t('journal.window.sources.email.steady.fact.in.journal'),
          value: frame.formatCount(acc.in_journal || 0),
        }
      );
      if ((acc.removed_by_owner || 0) > 0) {
        facts.push({
          key: 'deleted',
          label: t('journal.window.sources.email.steady.fact.deleted'),
          value: frame.formatCount(acc.removed_by_owner),
        });
      }
      const allTypesTicked = Boolean(
        choice && Array.isArray(choice.types) && TYPE_ORDER.every((mt) => choice.types.indexOf(mt) !== -1)
      );
      facts.push({
        key: 'outside',
        label: t('journal.window.sources.email.steady.fact.outside'),
        value: frame.formatCount(acc.outside_choice || 0),
        sub: (acc.outside_choice || 0) > 0 && choice && allTypesTicked ? outsideSubLabel(choice.range) : '',
      });
      facts.push({
        key: 'left_out',
        label: t('journal.window.sources.email.steady.fact.left.out'),
        value: frame.formatCount(lo.total || 0),
        sub: (lo.total || 0) > 0 ? leftOutInlineSummary(lo, frame) : '',
      });
      if (choice) {
        const typesStr = (choice.types || []).map(typeLabel).join(', ');
        facts.push({
          key: 'choice',
          label: t('journal.window.sources.email.steady.fact.choice'),
          value: rangeLabel(choice.range) + (typesStr ? ' \u00b7 ' + typesStr : ''),
        });
      }
      if (choice) {
        const scope = normalizeFiles(choice.attachments);
        facts.push({
          key: 'files',
          label: t('journal.window.sources.email.steady.fact.files'),
          value: filesLabel(scope),
          sub: scope === 'names'
            ? ''
            : (choice.keep_originals
              ? t('journal.window.sources.email.steady.fact.files.originals.kept')
              : t('journal.window.sources.email.steady.fact.files.originals.not.kept')),
        });
      }
      const fp = snap.file_progress;
      if (fp && choice && normalizeFiles(choice.attachments) !== 'names') {
        const done = Number(fp.exchanges_done || 0);
        const total = Number(fp.exchanges_total || 0);
        if (total > 0) {
          facts.push({
            key: 'files_history',
            label: t('journal.window.sources.email.steady.fact.files.history'),
            value: t('journal.window.sources.email.steady.fact.files.history.value', [
              ['done', frame.formatCount(done)],
              ['total', frame.formatCount(total)],
            ]),
            sub: done < total ? t('journal.window.sources.email.steady.fact.files.history.sub') : '',
          });
        }
        const estimated = Number(fp.estimated_thoughts || 0);
        const actual = Number(fp.actual_thoughts || 0);
        if (estimated > 0 || actual > 0) {
          const finished = total === 0 || done >= total;
          let sub = '';
          if (finished) {
            const diff = actual - estimated;
            if (diff > 0) {
              sub = t('journal.window.sources.email.steady.fact.files.thoughts.more', [['quantity', diff], ['count', frame.formatCount(diff)]]);
            } else if (diff < 0) {
              sub = t('journal.window.sources.email.steady.fact.files.thoughts.fewer', [['quantity', -diff], ['count', frame.formatCount(-diff)]]);
            } else {
              sub = t('journal.window.sources.email.steady.fact.files.thoughts.same');
            }
          }
          facts.push({
            key: 'files_thoughts',
            label: t('journal.window.sources.email.steady.fact.files.thoughts'),
            value: t('journal.window.sources.email.steady.fact.files.thoughts.value', [
              ['actual', frame.formatCount(actual)],
              ['estimated', frame.formatCount(estimated)],
            ]),
            sub,
          });
        }
      }
      facts.push({
        key: 'last_added',
        label: t('journal.window.sources.email.steady.fact.last.added'),
        value: sync.last_added_at
          ? frame.relativeTime(sync.last_added_at, nowMs, timeZone)
          : t('journal.window.sources.copy.nothing.nothing.added.yet'),
      });
      if (sync.last_checked_at) {
        facts.push({
          key: 'last_checked',
          label: t('journal.window.sources.email.steady.fact.last.checked'),
          value: frame.relativeTime(sync.last_checked_at, nowMs, timeZone),
        });
      }
      body.appendChild(frame.renderFactsList(doc, facts));

      // Quiet boundary notes
      const imapMode = isImapProvider(snap.provider);
      const notes = frame.el(doc, 'div', 'ss-boundary-notes');
      notes.appendChild(frame.text(doc, 'span', null, t(imapMode
        ? 'journal.window.sources.email.imap.steady.boundary1'
        : 'journal.window.sources.email.steady.boundary1')));
      notes.appendChild(frame.text(doc, 'span', null, t('journal.window.sources.email.steady.boundary2')));
      notes.appendChild(frame.text(doc, 'span', null, t('journal.window.sources.email.steady.boundary3')));
      const fold = frame.el(doc, 'details', 'ss-boundary-fold');
      fold.appendChild(frame.text(doc, 'summary', null, t('journal.window.sources.email.steady.boundary.fold.summary')));
      fold.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.steady.boundary.fold.body')));
      notes.appendChild(fold);
      body.appendChild(notes);

      // Actions
      const actions = frame.el(doc, 'div', 'ss-act-row');
      const widenBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.email.steady.action.change'), {
        type: 'button',
        'data-email-action': 'open-widen',
      });
      widenBtn.addEventListener('click', () => {
        state.widenMode = true;
        state.replacePwOpen = false;
        state.errorMsg = '';
        state.selectedRange = (choice && choice.range) || '30d';
        state.selectedTypes = (choice && Array.isArray(choice.types) && choice.types.length > 0)
          ? choice.types.slice()
          : ['replies', 'new_messages', 'forwards'];
        state.selectedFiles = normalizeFiles(choice && choice.attachments);
        state.keepOriginals = !!(choice && choice.keep_originals);
        paint();
        fetchPreview();
      });
      actions.appendChild(widenBtn);

      const checkBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.email.steady.action.check'), {
        type: 'button',
        'data-email-action': 'check-now',
      });
      if (state.busy) { checkBtn.disabled = true; checkBtn.setAttribute('disabled', 'disabled'); }
      checkBtn.addEventListener('click', triggerSync);
      actions.appendChild(checkBtn);

      if (!isOAuthStatus(snap) && !isGmailApiStatus(snap)) {
        const pwBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.email.steady.action.password'), {
          type: 'button',
          'data-email-action': 'toggle-password',
        });
        pwBtn.addEventListener('click', () => {
          state.replacePwOpen = !state.replacePwOpen;
          state.errorMsg = '';
          paint();
        });
        actions.appendChild(pwBtn);
      }

      const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
        type: 'button',
        'data-email-action': 'disconnect',
      });
      discBtn.addEventListener('click', askDisconnect);
      actions.appendChild(discBtn);
      body.appendChild(actions);

      // Inline password replacement form (when opened)
      if (state.replacePwOpen) {
        const pwSec = frame.el(doc, 'div', 'ss-choice-sec', { 'data-password-panel': 'steady' });
        pwSec.appendChild(renderPasswordBox({
          id: 'email-new-password',
          label: t(imapMode
            ? 'journal.window.sources.email.imap.attention.password.field'
            : 'journal.window.sources.email.attention.password.field'),
          placeholder: t(imapMode
            ? 'journal.window.sources.email.connect.imap.placeholder.password'
            : 'journal.window.sources.email.connect.placeholder.password'),
          value: state.newPasswordInput,
          shown: state.showNewPassword,
          showGoogleLink: !imapMode,
          onInput: (v) => { state.newPasswordInput = v; },
          onToggle: () => { state.showNewPassword = !state.showNewPassword; paint(); },
        }));
        const pwActs = frame.el(doc, 'div', 'ss-act-row');
        const saveBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.email.attention.password.save'), {
          type: 'button',
          'data-email-action': 'save-password',
        });
        if (state.busy) { saveBtn.disabled = true; saveBtn.setAttribute('disabled', 'disabled'); }
        saveBtn.addEventListener('click', submitNewPassword);
        pwActs.appendChild(saveBtn);

        const cancelBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.cancel'), { type: 'button' });
        cancelBtn.addEventListener('click', () => {
          state.replacePwOpen = false;
          state.newPasswordInput = '';
          state.errorMsg = '';
          paint();
        });
        pwActs.appendChild(cancelBtn);
        pwSec.appendChild(pwActs);
        body.appendChild(pwSec);
      }

      // Switch an app-password Gmail mailbox to Sign in with Google
      if (isGmailMailbox(snap) && isPasswordAuth(snap) && gmailSignInOffered(snap)) {
        const card = frame.el(doc, 'section', 'ss-disc-card', { 'data-gmail-switch-card': 'true' });
        card.appendChild(frame.text(doc, 'h2', null, t('journal.window.sources.email.gmail.switch.heading')));
        card.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.gmail.switch.body', [
          ['account', String(snap.account || '')],
        ])));
        renderGoogleTrustFold(card, snap);
        renderGmailSignInAction(card, 'switch', 'journal.window.sources.email.gmail.switch.action', false);
        body.appendChild(card);
      }

      // Collapsed `past syncs` disclosure (per-run Trash, never whole-source delete)
      const runs = Array.isArray(snap.runs) ? snap.runs : [];
      if (runs.length > 0) {
        const fold = frame.el(doc, 'details', 'ss-fold', { 'data-past-syncs': 'true' });
        fold.appendChild(frame.text(doc, 'summary', null, t('journal.window.sources.email.runs.summary')));
        const foldBody = frame.el(doc, 'div', 'ss-fold-body');
        runs.forEach((run) => {
          const row = frame.el(doc, 'div', 'ss-batch-row', { 'data-run-id': run.id });
          const datePart = frame.formatShortDate(run.synced_at, timeZone);
          const rangePart = run.range_label ? rangeLabel(run.range_label) : '';
          const msgCount = Number(run.live_messages != null ? run.live_messages : run.messages || 0);
          const msgPart = t('journal.window.sources.email.choose.range.count', [
            ['quantity', msgCount],
            ['count', frame.formatCount(msgCount)],
          ]);
          const parts = [datePart, rangePart, msgPart].filter(Boolean);
          row.appendChild(frame.text(doc, 'span', null, parts.join(' \u00b7 ')));

          const trashBtn = frame.text(doc, 'button', 'ss-btn sm', t('journal.window.sources.email.runs.move.to.trash'), {
            type: 'button',
            'data-trash-run': run.id,
          });
          trashBtn.addEventListener('click', () => askTrashRun(run));
          row.appendChild(trashBtn);
          foldBody.appendChild(row);
        });
        fold.appendChild(foldBody);
        body.appendChild(fold);
      }
    }

    function renderNeedsAttentionScreen(body) {
      const snap = state.status || {};
      const imapMode = isImapProvider(snap.provider);
      const oauthMode = isOAuthStatus(snap);
      const reason = snap.attention_reason || 'password_rejected';
      const isOAuthReconnect = oauthMode && Boolean(snap.oauth_issuer) && (
        reason === 'auth_oauth_required'
        || reason === 'oauth_required'
        || reason === 'auth_failed'
        || reason === 'password_rejected'
        || reason === 'mail_sign_in_needed'
      );
      if (isOAuthReconnect) {
        let alertKey = 'journal.window.sources.email.oauth.attention.alert';
        if (reason === 'mail_sign_in_needed') {
          alertKey = isMemoryOnlyCustody(snap)
            ? 'journal.window.sources.email.oauth.needed.memory.alert'
            : 'journal.window.sources.email.oauth.needed.alert';
        }
        body.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: t(alertKey),
        }));
        const oauthOwned = signInOwns('oauth');
        if (state.oauthError && oauthOwned) {
          body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.oauthError }));
        }
        renderOAuthWaitingPanel(body, 'oauth');
        const actions = frame.el(doc, 'div', 'ss-act-row');
        if (!(state.oauthWaiting && oauthOwned)) {
          const signInBtn = frame.text(
            doc,
            'button',
            'ss-btn pri',
            state.oauthBusy && oauthOwned
              ? t('journal.window.sources.email.oauth.signin.starting')
              : t('journal.window.sources.email.oauth.attention.signin'),
            { type: 'button', 'data-email-action': 'oauth-reconnect' }
          );
          if (state.oauthBusy || state.busy) {
            signInBtn.disabled = true;
            signInBtn.setAttribute('disabled', 'disabled');
          }
          signInBtn.addEventListener('click', () => {
            startEmailOAuth({
              email: snap.account || state.emailInput.trim(),
              username: snap.username || undefined,
              provider_id: snap.oauth_provider_id || undefined,
              provider_name: oauthProviderDisplayName(snap.oauth_provider_id, snap.host),
              issuer: snap.oauth_issuer,
              host: snap.host || state.hostInput.trim(),
              port: Number(snap.port || 993),
              tls_mode: snap.tls_mode || 'implicit_tls',
              sent_folder_override: snap.sent_folder_override || undefined,
              extra_owner_aliases: Array.isArray(snap.extra_owner_aliases) ? snap.extra_owner_aliases : [],
            });
          });
          actions.appendChild(signInBtn);
        }
        const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
          type: 'button',
          'data-email-action': 'disconnect',
        });
        discBtn.addEventListener('click', askDisconnect);
        actions.appendChild(discBtn);
        body.appendChild(actions);
        return;
      }

      if (reason === 'gmail_sign_in_stopped' || reason === 'gmail_sign_in_needed') {
        renderGmailRecovery(body, reason);
        return;
      }

      const isPassword = !oauthMode && (reason === 'password_rejected'
        || reason === 'auth_failed'
        || reason === 'auth_app_password_required'
        || reason === 'app_password_required'
        || reason === 'auth_password_expired'
        || reason === 'password_expired');

      if (isPassword) {
        let alertText;
        if (reason === 'auth_app_password_required' || reason === 'app_password_required') {
          alertText = t('journal.window.sources.email.error.app.password.required');
        } else if (reason === 'auth_password_expired' || reason === 'password_expired') {
          alertText = t('journal.window.sources.email.error.password.expired');
        } else {
          alertText = t(imapMode
            ? 'journal.window.sources.email.imap.attention.password.alert'
            : 'journal.window.sources.email.attention.password.alert');
        }
        body.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: alertText,
        }));
        body.appendChild(renderPasswordBox({
          id: 'email-new-password',
          label: t(imapMode
            ? 'journal.window.sources.email.imap.attention.password.field'
            : 'journal.window.sources.email.attention.password.field'),
          placeholder: t(imapMode
            ? 'journal.window.sources.email.connect.imap.placeholder.password'
            : 'journal.window.sources.email.connect.placeholder.password'),
          value: state.newPasswordInput,
          shown: state.showNewPassword,
          showGoogleLink: !imapMode,
          onInput: (v) => { state.newPasswordInput = v; },
          onToggle: () => { state.showNewPassword = !state.showNewPassword; paint(); },
        }));
        if (state.errorMsg) {
          body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
        }
        const actions = frame.el(doc, 'div', 'ss-act-row');
        const saveBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.email.attention.password.save'), {
          type: 'button',
          'data-email-action': 'save-password',
        });
        if (state.busy) { saveBtn.disabled = true; saveBtn.setAttribute('disabled', 'disabled'); }
        saveBtn.addEventListener('click', submitNewPassword);
        actions.appendChild(saveBtn);

        const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
          type: 'button',
          'data-email-action': 'disconnect',
        });
        discBtn.addEventListener('click', askDisconnect);
        actions.appendChild(discBtn);
        body.appendChild(actions);
        return;
      }

      // Non-password attention (IMAP blocked, web login, OAuth, TLS, rate limit, unreachable,
      // syncs that keep stopping partway):
      // distinct recovery notice + try again (NO password prompt)
      body.appendChild(frame.renderNotice(doc, {
        tone: 'err',
        text: mapErrorCode(reason, imapMode),
      }));
      if (state.errorMsg) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      }
      const actions = frame.el(doc, 'div', 'ss-act-row');
      const retryBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.selective.action.try.again'), {
        type: 'button',
        'data-email-action': 'retry-sync',
      });
      if (state.busy) { retryBtn.disabled = true; retryBtn.setAttribute('disabled', 'disabled'); }
      retryBtn.addEventListener('click', triggerSync);
      actions.appendChild(retryBtn);

      const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
        type: 'button',
        'data-email-action': 'disconnect',
      });
      discBtn.addEventListener('click', askDisconnect);
      actions.appendChild(discBtn);
      body.appendChild(actions);
    }

    function renderDisconnectedScreen(body) {
      const snap = state.status || {};
      const imapMode = isImapProvider(snap.provider);
      const acc = snap.accounting || {};
      const inJournal = Number(acc.in_journal || 0);
      const note = inJournal > 0
        ? t(imapMode
          ? 'journal.window.sources.email.imap.disconnected.note'
          : 'journal.window.sources.email.disconnected.note', [
          ['quantity', inJournal],
          ['count', frame.formatCount(inJournal)],
        ])
        : t(imapMode
          ? 'journal.window.sources.email.imap.disconnected.note.none'
          : 'journal.window.sources.email.disconnected.note.none');
      body.appendChild(frame.text(doc, 'p', 'ss-detail-lede', note));
      const actions = frame.el(doc, 'div', 'ss-act-row');
      const reconnectBtn = frame.text(doc, 'button', 'ss-btn pri', t(imapMode
        ? 'journal.window.sources.email.imap.disconnected.reconnect'
        : 'journal.window.sources.email.disconnected.reconnect'), {
        type: 'button',
        'data-email-action': 'reconnect',
      });
      reconnectBtn.addEventListener('click', () => {
        state.selectedProvider = imapMode ? 'imap' : 'gmail';
        if (imapMode) {
          if (snap.host) state.hostInput = snap.host;
          if (snap.tls_mode) state.tlsModeInput = snap.tls_mode;
          if (snap.port) state.portInput = String(snap.port);
          if (snap.username && snap.username !== snap.account) state.usernameInput = snap.username;
          if (snap.sent_folder_override) state.sentFolderInput = snap.sent_folder_override;
          if (Array.isArray(snap.extra_owner_aliases)) state.aliasesInput = snap.extra_owner_aliases.join(', ');
        }
        state.reconnectMode = true;
        state.pendingCertFingerprint = '';
        state.errorMsg = '';
        paint();
      });
      actions.appendChild(reconnectBtn);
      body.appendChild(actions);
    }

    // ---- Top-level paint ----

    function paint() {
      if (ended()) return;
      closeModal();
      root.textContent = '';

      if (state.loadFailed) {
        const shell = frame.renderDetailShell(doc, {
          title: t('journal.window.sources.email.title'),
          state: 'unavailable',
        });
        shell.body.appendChild(frame.renderNotice(doc, {
          tone: 'err',
          text: t('journal.window.sources.email.error.load'),
        }));
        const actions = frame.el(doc, 'div', 'ss-act-row');
        const retryBtn = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.try.again'), {
          type: 'button',
          'data-email-action': 'retry-load',
        });
        retryBtn.addEventListener('click', () => {
          state.loadFailed = false;
          fetchStatus(false);
        });
        actions.appendChild(retryBtn);
        shell.body.appendChild(actions);
        root.appendChild(shell.card);
        return;
      }

      if (!state.status) return;
      const snap = state.status;
      const phase = snap.phase;
      const showConnect = phase === 'not_connected' || (phase === 'disconnected' && state.reconnectMode);

      const shell = frame.renderDetailShell(doc, {
        title: t('journal.window.sources.email.title'),
        subtitle: showConnect ? '' : accountSubtitle(snap),
        state: showConnect ? 'ready_to_set_up' : snap.state,
        lede: showConnect ? t('journal.window.sources.email.connect.lede') : '',
      });

      if (showConnect) {
        renderConnectScreen(shell.body);
      } else if (snap.state === 'needs_attention' || phase === 'needs_attention') {
        renderNeedsAttentionScreen(shell.body);
      } else if (phase === 'scanning') {
        renderScanScreen(shell.body, false);
      } else if (phase === 'scan_paused') {
        renderScanScreen(shell.body, true);
      } else if (phase === 'awaiting_choice') {
        renderChooseScreen(shell.body);
      } else if (phase === 'fetching') {
        renderFetchingScreen(shell.body);
      } else if (phase === 'disconnected' || snap.state === 'off') {
        renderDisconnectedScreen(shell.body);
      } else {
        renderSteadyScreen(shell.body);
      }

      root.appendChild(shell.card);
    }

    fetchStatus(false).catch((error) => {
      if (!ended()) global.logError?.(error, { context: 'sources-email' });
    });

    return {
      dispose() {
        clearPoll();
        cancelEmailOAuth(true);
        closeModal();
      },
    };
  }

  if (global.SolSelectiveSync && typeof global.SolSelectiveSync.registerDetail === 'function') {
    global.SolSelectiveSync.registerDetail('email', { mount });
  }
  if (typeof module !== 'undefined' && module.exports) {
    module.exports = { mount };
  }
})(typeof window !== 'undefined' ? window : globalThis);
