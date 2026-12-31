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
  const MICROSOFT_START_API = '/app/sources/api/email/microsoft/start';
  const MICROSOFT_STATUS_API = '/app/sources/api/email/microsoft/status/';
  const MICROSOFT_FINISH_API = '/app/sources/api/email/microsoft/finish/';
  const MICROSOFT_CANCEL_API = '/app/sources/api/email/microsoft/cancel';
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
  const MICROSOFT_ENDPOINTS = Object.freeze({
    start: MICROSOFT_START_API,
    status: MICROSOFT_STATUS_API,
    finish: MICROSOFT_FINISH_API,
    cancel: MICROSOFT_CANCEL_API,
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
  const MICROSOFT_CONSENT_MANAGE_URL = 'https://account.live.com/consent/Manage';
  const MICROSOFT_DEVICE_VERIFY_URL = 'https://www.microsoft.com/link';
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
  // Microsoft accepts localhost ephemeral loopback and the native mobile custom scheme,
  // and falls through to RFC 8628 device code when neither broker applies.
  const MICROSOFT_BROKER_PREFERENCES = Object.freeze([
    Object.freeze({ mode: 'loopback', host: 'localhost', path: '/auth/callback', port: 0 }),
    Object.freeze({ mode: 'custom_scheme', uri: 'solstone://oauth/callback' }),
  ]);
  // The name the sign-in waiting line gives each provider.
  const GOOGLE_PROVIDER_NAME = 'Google';
  const MICROSOFT_PROVIDER_NAME = 'Microsoft';

  const RANGE_ORDER = ['30d', '6m', '1y', 'all', 'none'];
  const TYPE_ORDER = ['replies', 'new_messages', 'forwards'];
  const FILES_ORDER = ['names', 'sent', 'both'];
  const FILES_NEW_DEFAULT = 'sent';
  const FILES_SAVED_DEFAULT = 'names';
  const FILE_COUNT_FIELDS = ['files', 'encoded_bytes', 'unsupported', 'too_large', 'uncertain', 'already_synced'];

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
  // what is not yet recorded in the journal; older previews without them fall
  // back to an estimate where a side the saved choice already covered adds only
  // newly selected mail.
  function fileWork(files, scope, savedScope) {
    const total = zeroCounts();
    let newFiles = 0;
    const savedSides = savedScope ? sidesFor(savedScope) : [];
    sidesFor(scope).forEach((side) => {
      const c = sideCounts(files, side);
      FILE_COUNT_FIELDS.forEach((k) => { total[k] += c[k]; });
      const raw = (files && files[side]) || {};
      if (typeof raw.remaining_files === 'number') {
        newFiles += Math.max(0, raw.remaining_files);
        return;
      }
      const readable = readableCount(c);
      if (savedSides.indexOf(side) === -1) {
        newFiles += readable;
      } else if (c.files > 0) {
        const share = Math.max(0, c.files - c.already_synced) / c.files;
        newFiles += Math.ceil(readable * share);
      }
    });
    return { total, newFiles };
  }

  function formatBytes(bytes) {
    const n = Number(bytes);
    const locale = (global.JournalI18n && (global.JournalI18n.formatLocale || global.JournalI18n.locale)) || 'en-US';
    const isZero = !Number.isFinite(n) || n <= 0;
    const mb = isZero ? 0 : n / 1e6;
    const value = isZero ? 0 : (mb < 0.1 ? 0.1 : mb);
    const digits = isZero ? 0 : (mb < 10 ? 1 : 0);
    try {
      return new Intl.NumberFormat(locale, {
        style: 'unit',
        unit: 'megabyte',
        unitDisplay: 'short',
        maximumFractionDigits: digits,
        minimumFractionDigits: 0,
      }).format(value);
    } catch (_) {
      return value.toFixed(digits) + ' MB';
    }
  }

  function isImapProvider(provider) {
    return String(provider || '').toLowerCase() === 'imap';
  }

  function isMicrosoftProvider(provider) {
    return String(provider || '').toLowerCase() === 'microsoft';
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

  function isMicrosoftGraphStatus(snap) {
    return Boolean(snap && String(snap.auth_mode || '').toLowerCase() === 'microsoft_graph');
  }

  function gmailSignInOffered(snap) {
    return Boolean(snap && snap.gmail_sign_in_offered === true);
  }

  function microsoftSignInOffered(snap) {
    return Boolean(snap && snap.microsoft_sign_in_offered === true);
  }

  function isGmailMailbox(snap) {
    return Boolean(snap && String(snap.provider || '').toLowerCase() === 'gmail');
  }

  function isMicrosoftMailbox(snap) {
    return Boolean(snap && (isMicrosoftProvider(snap.provider) || isMicrosoftGraphStatus(snap)));
  }

  function isPasswordAuth(snap) {
    return Boolean(snap && String(snap.auth_mode || '').toLowerCase() === 'password');
  }

  // The host tier describes new sign-ins. A connected account reports its own custody.
  function signInTier(snap) {
    const custody = snap && snap.sign_in_custody;
    const tier = custody && typeof custody.tier === 'string' ? custody.tier : '';
    return tier === 'hardware' || tier === 'os_store' || tier === 'memory_only' ? tier : '';
  }

  function gmailStorageKey(snap) {
    switch (signInTier(snap)) {
      case 'hardware': return 'journal.window.sources.email.gmail.fold.storage.hardware';
      case 'os_store': return 'journal.window.sources.email.gmail.fold.storage.osstore';
      case 'memory_only': return 'journal.window.sources.email.gmail.fold.storage.memory';
      default: return '';
    }
  }

  function microsoftStorageKey(snap) {
    switch (signInTier(snap)) {
      case 'hardware': return 'journal.window.sources.email.microsoft.fold.storage.hardware';
      case 'os_store': return 'journal.window.sources.email.microsoft.fold.storage.osstore';
      default: return '';
    }
  }

  function gmailNeededAlertKey(snap) {
    const offered = gmailSignInOffered(snap);
    return offered
      ? 'journal.window.sources.email.gmail.needed.alert'
      : 'journal.window.sources.email.gmail.needed.alert.nooffer';
  }

  function microsoftNeededAlertKey(snap) {
    const offered = microsoftSignInOffered(snap);
    return offered
      ? 'journal.window.sources.email.microsoft.needed.alert'
      : 'journal.window.sources.email.microsoft.needed.alert.nooffer';
  }

  // Format short codes spaced for visual scanning; clipboard copies clean.
  function formatDeviceCodeDisplay(raw) {
    const trimmed = String(raw || '').trim();
    if (!trimmed) return '';
    if (trimmed.indexOf(' ') !== -1) return trimmed;
    if (trimmed.indexOf('-') !== -1) return trimmed.replace(/-/g, ' ');
    if (trimmed.length >= 6 && trimmed.length <= 10) {
      const mid = Math.ceil(trimmed.length / 2);
      return trimmed.slice(0, mid) + ' ' + trimmed.slice(mid);
    }
    return trimmed;
  }

  function cleanDeviceCodeForCopy(raw) {
    return String(raw || '').replace(/\s+/g, '').trim();
  }

  function detailExpectedAccount(detail) {
    if (!detail || typeof detail !== 'object') return '';
    if (typeof detail.expected_account === 'string' && detail.expected_account) return detail.expected_account;
    if (typeof detail.expected === 'string' && detail.expected) return detail.expected;
    return '';
  }

  function detailActualAccount(detail) {
    if (!detail || typeof detail !== 'object') return '';
    if (typeof detail.actual_account === 'string' && detail.actual_account) return detail.actual_account;
    if (typeof detail.actual === 'string' && detail.actual) return detail.actual;
    return '';
  }

  // Sign in with Microsoft failures, worded for connect or reconnect with no
  // password fallback.
  function mapMicrosoftSignInError(purpose, code, detail, isDeviceCode) {
    if (code === 'cancelled') return '';
    const expected = detailExpectedAccount(detail);
    const actual = detailActualAccount(detail);
    switch (code) {
      case 'account_mismatch':
        return purpose === 'reconnect' && expected && actual
          ? t('journal.window.sources.email.microsoft.reconnect.error.account', [['actual', actual], ['expected', expected]])
          : t('journal.window.sources.email.microsoft.error.exchange');
      case 'no_mailbox':
        return actual
          ? t('journal.window.sources.email.microsoft.error.no.mailbox.account', [['account', actual]])
          : t('journal.window.sources.email.microsoft.error.no.mailbox');
      case 'access_denied':
      case 'denied':
        return t('journal.window.sources.email.microsoft.error.denied');
      case 'expired':
      case 'timeout':
        return t(isDeviceCode
          ? 'journal.window.sources.email.microsoft.code.expired'
          : 'journal.window.sources.email.microsoft.error.expired');
      case 'callback_invalid':
        return t('journal.window.sources.email.oauth.error.callback');
      case 'scope_mismatch':
        return t('journal.window.sources.email.microsoft.error.scope');
      case 'microsoft_sign_in_unavailable':
        return t('journal.window.sources.email.microsoft.error.unavailable');
      case 'network':
      case 'unreachable':
        return t('journal.window.sources.email.microsoft.error.network');
      case 'busy':
        return t('journal.window.sources.email.error.busy');
      default:
        return t('journal.window.sources.email.microsoft.error.exchange');
    }
  }

  // Sign in with Google failures, worded for where the owner started it:
  // `connect` (new mailbox), `switch` (app password stays) or `reconnect`.
  function mapGmailSignInError(purpose, code, detail) {
    if (code === 'cancelled') return '';
    const expected = detail && typeof detail.expected === 'string' ? detail.expected : '';
    const actual = detail && typeof detail.actual === 'string' ? detail.actual : '';
    if (code === 'unreachable' || code === 'rate_limited') {
      return t('journal.window.sources.email.gmail.error.network');
    }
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
      default:
        return t('journal.window.sources.email.gmail.error.exchange');
    }
  }

  // Codes after which an attempt cannot continue; anything else keeps the
  // waiting box so the owner can paste the address again.
  function isTerminalSignInCode(code) {
    return code === 'expired'
      || code === 'denied'
      || code === 'access_denied'
      || code === 'sign_in_store_unavailable'
      || code === 'exchange_failed'
      || code === 'imap_failed'
      || code === 'account_mismatch'
      || code === 'no_mailbox'
      || code === 'scope_mismatch'
      || code === 'network'
      || code === 'gmail_scope_refused'
      || code === 'gmail_sign_in_unavailable'
      || code === 'microsoft_sign_in_unavailable';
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

  function mapUnsupportedReason(reason, snap) {
    switch (reason) {
      case 'microsoft_work_unsupported':
        return t(microsoftSignInOffered(snap)
          ? 'journal.window.sources.email.discover.unsupported.microsoft.work'
          : 'journal.window.sources.email.discover.unsupported.microsoft');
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
    if (code === 'sign_in_store_unavailable') return t('journal.window.signin.store.unavailable');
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

  function mapErrorCode(code, providerMode) {
    const isMs = providerMode === 'microsoft';
    const imapMode = providerMode === true;
    switch (code) {
      case 'auth_failed':
      case 'password_rejected':
        if (isMs) {
          return t('journal.window.sources.email.microsoft.stopped.alert');
        }
        return imapMode
          ? t('journal.window.sources.email.error.imap.auth')
          : t('journal.window.sources.email.error.auth');
      case 'auth_app_password_required':
      case 'app_password_required':
        return isMs
          ? t('journal.window.sources.email.microsoft.stopped.alert')
          : t('journal.window.sources.email.error.app.password.required');
      case 'auth_web_login_required':
      case 'web_login_required':
        return isMs
          ? t('journal.window.sources.email.microsoft.stopped.alert')
          : t('journal.window.sources.email.error.web.login.required');
      case 'auth_password_expired':
      case 'password_expired':
        return isMs
          ? t('journal.window.sources.email.microsoft.stopped.alert')
          : t('journal.window.sources.email.error.password.expired');
      case 'sign_in_store_unavailable': return t('journal.window.signin.store.unavailable');
      case 'auth_oauth_required':
      case 'oauth_required':
        return isMs
          ? t('journal.window.sources.email.microsoft.stopped.alert')
          : t('journal.window.sources.email.error.oauth.required');
      case 'all_mail_hidden':
        return isMs
          ? t('journal.window.sources.email.error.action')
          : t('journal.window.sources.email.error.imap');
      case 'imap_disabled':
        if (isMs) return t('journal.window.sources.email.error.action');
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
        if (isMs) {
          return t('journal.window.sources.email.microsoft.error.unreachable');
        }
        return imapMode
          ? t('journal.window.sources.email.error.imap.unreachable')
          : t('journal.window.sources.email.error.unreachable');
      case 'sync_incomplete':
        return t('journal.window.sources.email.error.sync.incomplete');
      case 'storage':
        return t('journal.window.sources.email.error.storage');
      case 'gmail_sign_in_stopped':
        return t('journal.window.sources.email.gmail.stopped.alert');
      case 'microsoft_sign_in_stopped':
        return t('journal.window.sources.email.microsoft.stopped.alert');
      case 'microsoft_sign_in_needed':
        return t('journal.window.sources.email.microsoft.needed.alert');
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

  function codeOf(body) {
    const code = body && typeof body === 'object' ? body.reason_code || body.code : '';
    return typeof code === 'string' ? code : '';
  }
  const refusedFor = (codes) => (error) => codes.includes(codeOf(error.payload));

  // The journal asks the mail provider before it answers a sign-in.
  const SIGN_IN_LIMIT_MS = 180000;
  // Whether a sign-in step was answered with the journal's own reason. Ended
  // access and a gate that is busy aren't one, and `storage` can follow a save.
  const SIGN_IN_FORBIDDEN = [
    'owner_required', 'attempt_owner_mismatch', 'gmail_sign_in_unavailable', 'microsoft_sign_in_unavailable',
  ];
  const reasonGiven = (error) => {
    const code = codeOf(error.payload);
    if ([401, 403].includes(error.status)) return SIGN_IN_FORBIDDEN.includes(code);
    return !['', 'storage', 'service_busy'].includes(code);
  };

  function providerLabel(provider) {
    if (!provider || String(provider).toLowerCase() === 'gmail') {
      return t('journal.window.sources.email.provider.gmail');
    }
    if (isMicrosoftProvider(provider)) {
      return t('journal.window.sources.email.provider.microsoft');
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
    if (isMicrosoftMailbox(snap)) {
      return snap.account + ' \u00b7 ' + t('journal.window.sources.email.provider.microsoft');
    }
    return snap.account + ' \u00b7 ' + providerLabel(snap.provider);
  }

  function parseJsonSafe(response) {
    if (!response || typeof response.json !== 'function') return Promise.resolve(null);
    return response.json().catch(() => null);
  }

  // How often the owner has typed in a field for a secret. It tells a change
  // from the next, so that no secret is kept to compare with. A change outlives
  // its visit to the page, so the count does too.
  let typed = 0;
  // The passwords sent without an answer so far, each by what went with it and its
  // count, never by itself. They can still land, also in a later visit.
  const openPasswords = new Set();

  function mount(ctx, root, frame) {
    const doc = global.document;
    let disposed = false;
    const ended = () => disposed || !!ctx.disposed;
    const nowFn = typeof ctx.now === 'function' ? ctx.now : () => Date.now();
    const timeZone = ctx.timeZone || Intl.DateTimeFormat().resolvedOptions().timeZone;

    const state = {
      status: null,
      lastStatusKey: '',
      statusSeq: 0,
      paintDeferred: false,
      gmailSwitchReceiptAccount: '',
      loadFailed: false,
      reported: '',
      busy: '',
      errorMsg: '',
      errorFocusPw: false,
      noticeTone: '',
      noticeText: '',
      // Connect form inputs (preserved across redraws)
      selectedProvider: 'gmail',
      emailInput: '',
      passwordInput: '',
      passwordHost: '',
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
      switchMode: false,
      // Discovery & open-OAuth state
      discovering: false,
      discoverySeq: 0,
      discovery: null,
      discoveryError: '',
      promptPrimaryUsername: false,
      oauthBusy: false,
      oauthCodeStarting: false,
      oauthAttemptId: '',
      oauthAuthorizeUrl: '',
      oauthProviderName: '',
      oauthWaiting: false,
      oauthPasteMode: false,
      oauthPasteInput: '',
      oauthPasteResolver: null,
      oauthDeviceCode: null,
      oauthError: '',
      oauthPollTimer: 0,
      oauthAbortController: null,
      oauthSeq: 0,
      // Which browser sign-in the oauth* fields belong to: an open-provider
      // sign-in (`oauth`), Sign in with Google (`gmail`), or Sign in with
      // Microsoft (`microsoft`).
      oauthKind: 'oauth',
      gmailPurpose: '',
      gmailUnavailable: false,
      gmailPasswordFoldOpen: false,
      microsoftPurpose: '',
      microsoftUnavailable: false,
      microsoftPromptSelectAccount: false,
      microsoftReplaceExisting: false,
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
      openFolds: new Set(),
      // Polling handle
      stopPoll: null,
      pollMs: 0,
      activeModal: null,
    };

    function reportReady(kind) {
      // Content after a first load that failed: the view hasn't failed any more.
      if ((state.reported && state.reported !== 'error') || state.reported === kind || typeof ctx.ready !== 'function') return;
      state.reported = kind;
      ctx.ready(kind);
    }

    function clearPoll() {
      if (state.stopPoll) state.stopPoll();
      state.stopPoll = null;
    }

    function clearOAuthPoll() {
      if (state.oauthPollTimer) {
        ctx.clearTimeout(state.oauthPollTimer);
        state.oauthPollTimer = 0;
      }
    }

    function clearDeviceCodeCopiedTimer() {
      if (state.oauthDeviceCode && state.oauthDeviceCode.copiedTimer) {
        ctx.clearTimeout(state.oauthDeviceCode.copiedTimer);
        state.oauthDeviceCode.copiedTimer = 0;
      }
    }

    function resetOAuthUi(keepError, keepExpiredCode) {
      if (state.oauthAttemptId) forgetSteps(state.oauthAttemptId);
      if (!keepError) signIn.aside = false;
      clearOAuthPoll();
      clearDeviceCodeCopiedTimer();
      state.oauthBusy = false;
      state.oauthCodeStarting = false;
      state.oauthAttemptId = '';
      state.oauthAuthorizeUrl = '';
      state.oauthWaiting = false;
      state.oauthPasteMode = false;
      state.oauthPasteInput = '';
      state.oauthPasteResolver = null;
      state.oauthAbortController = null;
      state.openFolds.delete('oauth-paste');
      if (!keepExpiredCode) {
        state.oauthDeviceCode = null;
      }
      if (!keepError) state.oauthError = '';
    }

    function isSyncing(snap) {
      return Boolean(snap && snap.syncing === true);
    }

    function syncingNoticeText(snap) {
      const msMode = isMicrosoftMailbox(snap);
      const imapMode = isImapProvider(snap && snap.provider);
      return t(msMode
        ? 'journal.window.sources.email.microsoft.steady.check.started'
        : (imapMode
          ? 'journal.window.sources.email.imap.steady.check.started'
          : 'journal.window.sources.email.steady.check.started'));
    }

    function emailDraftKey(snap) {
      const acct = (snap && snap.account) ? String(snap.account) : '';
      return 'solstone.email.chooseDraft.' + acct + (snap && snap.connection ? '.' + snap.connection : '');
    }

    function readChooseDraft(snap) {
      try {
        const storage = global.sessionStorage;
        if (!storage || typeof storage.getItem !== 'function') return null;
        const raw = storage.getItem(emailDraftKey(snap));
        if (!raw) return null;
        const parsed = JSON.parse(raw);
        if (!parsed || typeof parsed !== 'object') return null;
        const range = typeof parsed.range === 'string' && RANGE_ORDER.indexOf(parsed.range) !== -1
          ? parsed.range
          : null;
        const types = Array.isArray(parsed.types)
          ? parsed.types.filter((mt) => TYPE_ORDER.indexOf(mt) !== -1)
          : null;
        const files = typeof parsed.files === 'string' && FILES_ORDER.indexOf(parsed.files) !== -1
          ? parsed.files
          : null;
        const keepOriginals = typeof parsed.keepOriginals === 'boolean' ? parsed.keepOriginals : null;
        if (range === null && types === null && files === null && keepOriginals === null) return null;
        return { range, types, files, keepOriginals };
      } catch (_) {
        return null;
      }
    }

    function saveChooseDraft() {
      if (!state.status || state.status.phase !== 'awaiting_choice' || state.widenMode) return;
      try {
        const storage = global.sessionStorage;
        if (!storage || typeof storage.setItem !== 'function') return;
        storage.setItem(emailDraftKey(state.status), JSON.stringify({
          range: state.selectedRange,
          types: state.selectedTypes,
          files: state.selectedFiles,
          keepOriginals: Boolean(state.keepOriginals),
        }));
      } catch (_) {}
    }

    function clearChooseDraft(snap) {
      try {
        const storage = global.sessionStorage;
        if (!storage || typeof storage.removeItem !== 'function') return;
        storage.removeItem(emailDraftKey(snap || state.status));
      } catch (_) {}
    }

    function createFold(foldId, summaryText, attrs, cls, forceOpen) {
      const foldAttrs = Object.assign({ 'data-fold-id': foldId }, attrs || {});
      const isOpen = Boolean(forceOpen || state.openFolds.has(foldId));
      const fold = frame.el(doc, 'details', cls || 'ss-fold', foldAttrs);
      if (isOpen) {
        fold.open = true;
        fold.setAttribute('open', '');
      }
      fold.addEventListener('toggle', () => {
        if (fold.open) state.openFolds.add(foldId);
        else state.openFolds.delete(foldId);
      });
      fold.appendChild(frame.text(doc, 'summary', null, summaryText));
      return fold;
    }

    function closeModal() {
      if (state.activeModal) {
        state.activeModal.close(false);
        state.activeModal = null;
      }
    }

    function flushDeferredPaint() {
      if (state.paintDeferred) {
        state.paintDeferred = false;
        paint();
      }
    }

    let keyringSeen = false;
    function acknowledgeVisibleLock() {
      if (keyringSeen || doc.visibilityState === 'hidden' || state.switchMode
          || !state.status || state.status.attention_reason !== 'keyring_locked') return;
      keyringSeen = true;
      apiRequest(EMAIL_API + '/keyring-seen', 'POST', {}).then((res) => {
        if (!res || !res.ok) keyringSeen = false;
      });
    }

    function schedulePollIfNeeded() {
      const snap = state.status;
      const working = snap && (snap.phase === 'scanning' || snap.phase === 'fetching' || isSyncing(snap));
      const recovering = snap && (snap.attention_reason === 'keyring_locked'
        || Boolean(snap.sign_in_custody && (snap.sign_in_custody.unavailable
          || snap.sign_in_custody.keyring_locked || snap.sign_in_custody.temporary_active)));
      if (ended() || state.busy || (!working && !recovering)) {
        clearPoll();
        return;
      }
      const ms = working ? POLL_MS : 15000;
      if (state.stopPoll && state.pollMs === ms) return;
      clearPoll();
      state.pollMs = ms;
      state.stopPoll = frame.pollWith(ctx, () => (state.oauthWaiting ? undefined : fetchStatus(true)), ms);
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
      state.preview = null;
      state.previewError = '';
      const qs = '?range=' + encodeURIComponent(state.selectedRange) +
        '&types=' + encodeURIComponent(state.selectedTypes.join(',')) +
        (state.status.connection ? '&connection=' + encodeURIComponent(state.status.connection) : '');
      const res = await apiRequest(CHOICE_PREVIEW_API + qs, 'GET');
      if (ended() || !res || seq !== state.previewSeq) return;
      if (res.ok && res.body && [res.body.selected_messages, res.body.delta_messages]
        .every((n) => Number.isSafeInteger(n) && n >= 0)) {
        state.preview = res.body;
        state.previewError = '';
      } else {
        state.previewError = t('journal.window.sources.email.error.preview');
      }
      if (state.activeModal || state.switchMode || state.oauthWaiting) {
        state.paintDeferred = true;
      } else {
        paint();
      }
    }

    function applyStatus(snap, fromPoll) {
      const replaced = mailboxOf(state.status) !== mailboxOf(snap);
      if (replaced) {
        state.previewSeq++;
        state.runReceipt = null;
        state.preview = null;
        state.previewError = '';
        state.widenMode = false;
      }
      const prevPhase = state.status ? state.status.phase : null;
      const prevState = state.status ? state.status.state : null;
      const prevSyncing = isSyncing(state.status);
      const nextSyncing = isSyncing(snap);
      const nextKey = JSON.stringify(snap);
      const changed = nextKey !== state.lastStatusKey || state.loadFailed;
      if (snap.attention_reason !== 'keyring_locked') keyringSeen = false;
      if (state.status && (mailboxOf(state.status) !== mailboxOf(snap)
          || state.status.connection !== snap.connection || state.status.host !== snap.host
          || state.status.connected !== snap.connected)) {
        clearReplacementPassword();
      }
      state.status = snap;
      state.lastStatusKey = nextKey;
      state.loadFailed = false;
      if (snap && snap.gmail_switch_receipt === true && isGmailApiStatus(snap) && snap.account) {
        state.gmailSwitchReceiptAccount = String(snap.account);
      } else if (
        !snap
        || snap.phase === 'disconnected'
        || snap.phase === 'not_connected'
        || snap.state === 'off'
        || !isGmailApiStatus(snap)
        || (state.gmailSwitchReceiptAccount && String(snap.account || '') !== state.gmailSwitchReceiptAccount)
      ) {
        state.gmailSwitchReceiptAccount = '';
      }
      if (snap && snap.account && !prevPhase && !state.emailInput) {
        state.emailInput = snap.account;
      }
      if (snap && snap.provider && !prevPhase) {
        if (isMicrosoftMailbox(snap) && microsoftSignInOffered(snap)) {
          state.selectedProvider = 'microsoft';
        } else {
          state.selectedProvider = isImapProvider(snap.provider) ? 'imap' : 'gmail';
        }
      }
      if (snap && isImapProvider(snap.provider) && !state.hostInput && !prevPhase
          && state.selectedProvider === 'imap' && state.emailInput.trim() === snap.account) {
        if (snap.host) state.hostInput = snap.host;
        if (snap.tls_mode) state.tlsModeInput = snap.tls_mode;
        if (snap.port) state.portInput = String(snap.port);
        if (snap.username && snap.username !== snap.account) state.usernameInput = snap.username;
        if (snap.sent_folder_override) state.sentFolderInput = snap.sent_folder_override;
        if (Array.isArray(snap.extra_owner_aliases) && snap.extra_owner_aliases.length > 0) {
          state.aliasesInput = snap.extra_owner_aliases.join(', ');
        }
      }
      if (snap && snap.phase === 'awaiting_choice' && (replaced || prevPhase !== 'awaiting_choice')) {
        const draft = readChooseDraft(snap);
        state.selectedRange = (draft && draft.range) || '30d';
        state.selectedTypes = (draft && draft.types) || ['replies', 'new_messages', 'forwards'];
        state.selectedFiles = (draft && draft.files) || FILES_NEW_DEFAULT;
        state.keepOriginals = draft && draft.keepOriginals !== null ? draft.keepOriginals : false;
        state.widenMode = false;
        state.reconnectMode = false;
        if (!fromPoll) state.switchMode = false;
        fetchPreview();
      } else if (snap && (snap.phase === 'steady' || snap.phase === 'scanning') && prevPhase !== snap.phase) {
        clearChooseDraft(snap);
        // Picks newer than the choice that is being brought in are still there.
        if (prevPhase !== 'fetching') state.widenMode = false;
        state.reconnectMode = false;
        if (!fromPoll) state.switchMode = false;
      } else if (snap && snap.phase !== 'awaiting_choice' && prevPhase === 'awaiting_choice') {
        clearChooseDraft(snap);
      }
      if (snap && (snap.state === 'needs_attention' || snap.phase === 'needs_attention') && !state.switchMode) {
        state.widenMode = false;
        state.replacePwOpen = false;
        if (!fromPoll) {
          state.reconnectMode = false;
        }
      }
      const nextAttention = Boolean(snap && (snap.state === 'needs_attention' || snap.phase === 'needs_attention'));
      const prevAttention = prevState !== null && (prevState === 'needs_attention' || prevPhase === 'needs_attention');
      if (
        (prevSyncing && !nextSyncing)
        || (prevPhase === 'fetching' && snap && snap.phase !== 'fetching')
        || (prevPhase === 'scanning' && snap && snap.phase !== 'scanning')
        || (prevState !== null && prevAttention !== nextAttention)
      ) {
        if (frame && typeof frame.notifyBadgesRefresh === 'function') {
          frame.notifyBadgesRefresh();
        }
      }
      const modalOrFlowOpen = Boolean(state.switchMode || state.oauthWaiting);
      const inlineFormOpen = Boolean(state.widenMode || state.replacePwOpen);
      const sameScreenState = Boolean(snap && snap.phase === prevPhase && snap.state === prevState);
      const deferPaint = Boolean(state.activeModal)
        || (fromPoll && (modalOrFlowOpen || (inlineFormOpen && sameScreenState)));
      if (!fromPoll || changed) {
        if (deferPaint) state.paintDeferred = true;
        else paint();
      }
      if (fromPoll && !changed && !state.paintDeferred) acknowledgeVisibleLock();
      schedulePollIfNeeded();
    }

    // Reads the mailbox into the page, unless a newer answer is there already.
    // Rejects as `ctx.read` does.
    async function readStatus(fromPoll) {
      state.statusSeq += 1;
      const seq = state.statusSeq;
      const snap = await ctx.read(EMAIL_API, { fresh: true });
      if (!snap || typeof snap.phase !== 'string') throw new Error('email status');
      if (ended() || seq !== state.statusSeq) return snap;
      applyStatus(snap, fromPoll);
      reportReady('content');
      changes.seen(snap);
      return snap;
    }

    async function fetchStatus(fromPoll) {
      const seq = state.statusSeq + 1;
      try {
        await readStatus(fromPoll);
      } catch (error) {
        if (ended() || seq !== state.statusSeq) return;
        // It says nothing about what is already on the page.
        if (state.status) {
          repaint();
          schedulePollIfNeeded();
          return;
        }
        clearPoll();
        state.loadFailed = true;
        paint();
        reportReady('error');
      }
    }

    // ---- Actions ----

    const changes = frame.sourceChanges(ctx, { readSaved: () => readStatus(true) });
    // The mailbox right before a change goes. It is answered also when the owner
    // has left, so that the press ends in words.
    const readNow = () => global.SolWrites.page().read(EMAIL_API, { fresh: true, scope: 'shell' });

    function repaint() {
      if (state.activeModal) state.paintDeferred = true;
      else paint();
    }

    // Whose mailbox a change is about.
    const mailboxOf = (snap) => [snap && snap.provider, snap && snap.account, snap && snap.connection].join(' ');

    // Takes the page's one turn. Answers what ends it.
    function begin(busy, close) {
      state.statusSeq += 1;
      clearPoll();
      state.busy = busy;
      state.errorMsg = '';
      if (!close) paint();
      return () => {
        state.busy = '';
        if (!close) return;
        close(false);
        if (state.activeModal && state.activeModal.close === close) state.activeModal = null;
      };
    }

    // Sends one change to the mailbox. `done` is what else to draw once it is
    // made.
    async function change({ busy, close = null, shown, done = () => {}, ...rest }) {
      const mode = isMicrosoftMailbox(state.status) ? 'microsoft' : isImapProvider(state.status && state.status.provider);
      function fail(text) {
        state.errorMsg = text;
        repaint();
        schedulePollIfNeeded();
      }
      await changes.send({
        ends: begin(busy, close),
        words: (error) => (error.payload.code ? mapErrorCode(error.payload.code, mode) : ''),
        shown,
        async saved(answer, { newest, stands, read }) {
          let snap = answer.phase ? answer : answer.status;
          if (!snap) {
            // It was stopped part-way, and answers with that.
            snap = read || await readStatus(true).catch(() => null);
            if (ended()) return;
            if (!snap || !shown(snap)) {
              if (newest) fail(mapErrorCode(answer.code, mode));
              return;
            }
          }
          if (newest) state.errorMsg = '';
          if (stands) done();
          if (read) {
            repaint();
            return;
          }
          state.statusSeq += 1;
          applyStatus(snap, false);
        },
        failed: fail,
        ...rest,
      });
    }

    // ---- A sign-in or a password whose reply can be lost ----

    const signIn = {
      out: 0, // steps on their way
      before: null, // the mailbox as it was when it began
      handed: '', // the attempt that was last handed an address
      done: '', // the one whose mailbox was last drawn
      taken: '', // one that the journal calls expired, and that may be why
      looks: 0, // how often to look again for the mailbox of that one
      aside: false, // whether the screen has no place of its own for it
    };
    const unsureText = () => global.SolWrites.unsettledText('unconfirmed');
    const notSentText = () => global.SolWrites.unsettledText('not_sent');

    // A page that is only hidden is covered too, and its sign-in goes on. A lock
    // is what asks for the PIN.
    let unlocked = Promise.resolve();
    let letGo = null;
    ctx.on(global, 'sol-dashboard-pin-needed', () => {
      if (!letGo) unlocked = new Promise((resolve) => { letGo = resolve; });
      dropOneTime();
    });
    ctx.on(global, 'sol-dashboard-unlocked', () => {
      if (letGo) letGo();
      letGo = null;
    });

    // A short code isn't drawn again after a lock. The attempt goes on, and an
    // address the owner entered stays in its field.
    function dropOneTime() {
      const code = state.oauthDeviceCode;
      if (!code || !code.userCode) return;
      clearDeviceCodeCopiedTimer();
      Object.assign(code, { userCode: '', verificationUriComplete: null, copied: false });
      // An open dialog stays, and holds the redraw back.
      root.querySelectorAll('[data-microsoft-device-code]').forEach((box) => box.parentNode.removeChild(box));
      repaint();
    }

    // Nothing is asked for or told behind a lock. It is asked again afterwards.
    async function askUnlocked(url) {
      let res;
      do {
        await unlocked;
        res = await apiRequest(url, 'GET');
      } while (letGo && !ended());
      return res;
    }

    // Sends one step, and answers as `apiRequest` does. When it got no reason
    // from the journal, the body is `unanswered`, the words for the owner, and
    // `unsure` if it may have been taken all the same. After that, `later` is told
    // when it is found to be made, and `refusedLater` when a reason still comes.
    async function sendStep({ later = () => {}, refusedLater = () => {}, ...step }) {
      let res = null;
      signIn.out += 1;
      await changes.send({
        sure: (error) => codeOf(error.payload) !== 'busy',
        // For an owner who has left. The page has words of its own.
        words: (error) => (reasonGiven(error) ? t('journal.window.sources.email.error.action') : ''),
        saved(answer, how) {
          if (res) later(how);
          else res = { ok: true, status: 200, body: answer };
        },
        failed(text, error, how) {
          const given = how === 'refused' && codeOf(error.payload) !== '';
          const answer = {
            ok: false,
            status: (error && error.status) || 0,
            body: given ? error.payload : {
              unanswered: text,
              unsure: how === 'unconfirmed',
              expired: Boolean(error) && codeOf(error.payload) === 'expired',
            },
          };
          if (res) refusedLater(answer);
          else res = answer;
        },
        ...step,
      });
      signIn.out -= 1;
      return ended() ? null : res;
    }

    // The journal keeps one attempt with each provider, and a new one takes its
    // place, so a second start makes nothing twice.
    async function startStep(url, body) {
      const subject = 'email sign-in ' + state.oauthKind;
      const res = await sendStep({
        subject,
        kind: 'email-sign-in',
        repeatable: true,
        url,
        body,
        refused: reasonGiven,
        limitMs: SIGN_IN_LIMIT_MS,
      });
      global.SolWrites.settled(ctx, subject);
      signIn.before = state.status;
      return res;
    }

    const readAttempt = (attemptId) => ctx.read(
      signInEndpoints().status + encodeURIComponent(attemptId),
      { fresh: true, noAuthRedirect: true }
    );
    const finishOf = (attemptId) => 'email sign-in finish ' + attemptId;
    const cancelOf = (attemptId) => 'email sign-in cancel ' + attemptId;
    function forgetSteps(attemptId) {
      [finishOf, cancelOf].forEach((step) => global.SolWrites.settled(ctx, step(attemptId)));
    }

    // The mailbox as the journal has it now, if it is from this sign-in: it can
    // be saved before the last step fails. `known` is for a sign-in the journal
    // calls done.
    async function signedInMailbox(known) {
      await unlocked;
      const snap = await readNow().catch(() => null);
      const ofKind = { gmail: isGmailApiStatus, microsoft: isMicrosoftMailbox, oauth: isOAuthStatus }[state.oauthKind];
      const signedIn = (one) => (one && one.connected && one.state !== 'needs_attention' && ofKind(one) ? one.account : '');
      return signedIn(snap) && (known || signedIn(snap) !== signedIn(signIn.before)) ? snap : null;
    }

    // Hands the provider's answer to the journal. Without a reply the attempt
    // itself tells whether it was taken. `heard` is for an attempt that the
    // journal can have heard about from the provider as well.
    async function finishStep(attemptId, callbackUrl, { heard = false, refusedLater } = {}) {
      const seq = state.oauthSeq;
      signIn.handed = attemptId;
      const res = await sendStep({
        refusedLater,
        subject: finishOf(attemptId),
        kind: 'email-sign-in-finish',
        url: signInEndpoints().finish + encodeURIComponent(attemptId),
        body: { callback_url: callbackUrl },
        intent: 'address ' + typed,
        // These also answer for an address the journal has already.
        refused: (error) => reasonGiven(error)
          && !['signed_in', 'busy', ...(heard ? ['expired'] : [])].includes(codeOf(error.payload)),
        check: () => readAttempt(attemptId),
        shown: (attempt) => ['signed_in', 'completed'].includes(attempt.state),
        limitMs: SIGN_IN_LIMIT_MS,
      });
      if (res && res.body && res.body.unsure && res.body.expired) Object.assign(signIn, { taken: attemptId, looks: 30 });
      // The owner called it off or began another meanwhile, and it can be made
      // all the same.
      if (res && seq !== state.oauthSeq && signIn.done !== attemptId && (res.ok || res.body.unsure)) {
        fetchStatus(true);
        return res;
      }
      if (!res || !res.body || res.body.unanswered || (res.ok && (res.body.snapshot || res.body.status))) return res;
      if (!res.ok && codeOf(res.body) === 'callback_invalid') return res;
      const snap = await signedInMailbox(res.ok);
      if (snap) return { ok: true, status: 200, body: { status: snap } };
      return res.ok ? { ok: false, status: 0, body: { unanswered: unsureText(), unsure: true } } : res;
    }

    // If the answer may still go through, or can be sent again from the page, the
    // attempt goes on being watched. One the app hands over once the dashboard has
    // locked (`still`) isn't sent: it waits in its field for the owner.
    async function finishForApp(seq, attemptId, callbackUrl, still) {
      await unlocked;
      const goes = still();
      let res = { ok: false, status: 0, body: { unanswered: notSentText() } };
      if (goes) res = await finishStep(attemptId, callbackUrl);
      if (ended() || !res || !res.body || !res.body.unanswered || seq !== state.oauthSeq) return res;
      state.oauthError = res.body.unanswered;
      if (!goes) {
        state.oauthPasteInput = callbackUrl;
        state.openFolds.add('oauth-paste');
      } else if (!res.body.unsure && !state.oauthPasteMode) return res;
      state.oauthAttemptId = attemptId;
      state.oauthWaiting = true;
      state.oauthBusy = false;
      repaint();
      return pollEmailOAuthStatus(attemptId);
    }

    async function cancelStep(attemptId, url, body) {
      const over = (error) => error.status === 404 || error.status === 410;
      const res = await sendStep({
        subject: cancelOf(attemptId),
        kind: 'email-sign-in-cancel',
        repeatable: true,
        url,
        body,
        refused: (error) => over(error) || refusedFor(['busy', 'owner_required', 'attempt_owner_mismatch'])(error),
        already: over,
        check: () => readAttempt(attemptId),
        shown: (attempt) => ['cancelled', 'expired'].includes(attempt.state),
      });
      // It was gone already, and can have been signed in before that.
      if (res && res.ok && !res.body) signIn.handed = attemptId;
      return res;
    }

    // A change made meanwhile can put the page on a screen that doesn't have the
    // sign-in. It goes on there, and ends in words.
    function renderSignInAside(parent) {
      if (state.oauthWaiting) {
        signIn.aside = !parent.querySelector('[data-oauth-waiting], [data-microsoft-device-code]');
      }
      if (!signIn.aside) return;
      if (state.oauthError) parent.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.oauthError }));
      renderOAuthWaitingPanel(parent, state.oauthKind, state.oauthKind === 'microsoft' ? state.microsoftPurpose : state.gmailPurpose);
    }

    // `inUse` tells whether a mailbox is signed in to with such a password. No read
    // tells which one it is, so one that takes another's place is known only by its
    // reply. So is one that goes while another is open, or that the owner was asked
    // about: a reload leaves no more of an earlier one than that question. An
    // earlier one can also have landed since the press.
    async function passwordStep({ later, refusedLater, inUse, ...step }) {
      const at = typed;
      const mine = { sent: `${step.subject} ${step.intent}` };
      let replacing = false;
      const res = await sendStep({
        // These, too, come before a password is saved.
        refused: (error) => notBegun(error)
          || refusedFor(['unreachable', 'protocol', 'sign_in_store_unavailable'])(error),
        limitMs: SIGN_IN_LIMIT_MS,
        first: async ({ asked }) => {
          if (asked && !openPasswords.size) openPasswords.add({ sent: '' });
          replacing = asked || inUse(state.status) || Array.from(openPasswords).some((one) => one.sent !== mine.sent);
          openPasswords.add(mine);
          return state.status;
        },
        shown: (snap) => !replacing && inUse(snap),
        refusedLater(answer) {
          openPasswords.delete(mine);
          refusedLater(answer);
        },
        later({ newest, stands, read }) {
          openPasswords.delete(mine);
          if (newest) state.errorMsg = '';
          // What was typed since stays.
          if ((stands || inUse(read)) && typed === at) later();
          repaint();
        },
        ...step,
      });
      if (res && !(res.body && res.body.unsure)) openPasswords.delete(mine);
      if (res && res.ok && res.body && res.body.phase) res.body = { status: res.body };
      return res;
    }

    function connectStep(payload, imapMode, refusedLater) {
      const secret = imapMode ? 'password' : 'app_password';
      const wanted = payload.email.toLowerCase();
      const connected = (snap) => snap.connected === true && snap.state !== 'needs_attention' && isPasswordAuth(snap)
        && isImapProvider(snap.provider) === imapMode && String(snap.account || '').toLowerCase() === wanted;
      return passwordStep({
        subject: 'email mailbox',
        kind: 'email-connect',
        url: CONNECT_API,
        body: payload,
        intent: JSON.stringify({ ...payload, [secret]: typed }),
        inUse: connected,
        refusedLater,
        later() {
          clearSetupPassword();
        },
      });
    }

    function newPasswordStep(payload, refusedLater) {
      return passwordStep({
        subject: 'email password ' + mailboxOf(state.status),
        kind: 'email-password',
        url: PASSWORD_API,
        method: 'PUT',
        body: payload,
        intent: 'password ' + typed,
        inUse: isPasswordAuth,
        refusedLater,
        later() {
          state.newPasswordInput = '';
          state.showNewPassword = false;
          state.replacePwOpen = false;
        },
      });
    }

    function clearReplacementPassword() {
      state.newPasswordInput = '';
      state.showNewPassword = false;
      state.replacePwOpen = false;
    }

    function clearSetupPassword() {
      state.passwordInput = '';
      state.showPassword = false;
      state.passwordHost = '';
    }

    function clearConnectionFields() {
      clearReplacementPassword();
      state.discoverySeq += 1;
      state.discovering = false;
      clearSetupPassword();
      state.hostInput = '';
      state.portInput = '993';
      state.portTouched = false;
      state.tlsModeInput = 'implicit_tls';
      state.usernameInput = '';
      state.sentFolderInput = '';
      state.aliasesInput = '';
      state.advancedOpen = false;
      state.discovery = null;
      state.discoveryError = '';
      state.promptPrimaryUsername = false;
      state.pendingCertFingerprint = '';
      state.errorMsg = '';
      state.oauthError = '';
    }

    async function chooseProvider(provider) {
      if (state.oauthAttemptId) {
        if (!await cancelEmailOAuth(false)) return;
      } else cancelEmailOAuth(true);
      clearConnectionFields();
      state.selectedProvider = provider;
      paint();
    }

    function stopDiscovery() {
      state.discoverySeq += 1;
      if (!state.discovering) return;
      state.discovering = false;
      const button = root.querySelector('[data-email-action="discover"]');
      if (button) {
        button.disabled = false;
        button.textContent = t('journal.window.sources.email.discover.action');
      }
    }

    function applyImapSuggestion(imap) {
      if (!imap || typeof imap !== 'object') return;
      const previous = connectForm();
      const hadHost = Boolean(state.hostInput.trim());
      if (imap.host) state.hostInput = imap.host;
      state.tlsModeInput = imap.tls_mode === 'starttls' ? 'starttls' : 'implicit_tls';
      if (imap.port) {
        state.portInput = String(imap.port);
        state.portTouched = true;
      } else {
        state.portInput = state.tlsModeInput === 'starttls' ? '143' : '993';
      }
      if (hadHost && previous !== connectForm()) clearSetupPassword();
      if (state.passwordInput) state.passwordHost = state.hostInput.trim();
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
      const seq = ++state.discoverySeq;
      state.discovering = true;
      state.discoveryError = '';
      state.errorMsg = '';
      state.oauthError = '';
      paint();
      const res = await apiRequest(DISCOVER_API, 'POST', { email });
      if (ended() || seq !== state.discoverySeq || state.selectedProvider !== 'imap'
          || email !== state.emailInput.trim()) return;
      state.discovering = false;
      if (!res) { paint(); return; }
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
      if (state.oauthKind === 'microsoft') return MICROSOFT_ENDPOINTS;
      return state.oauthKind === 'gmail' ? GMAIL_ENDPOINTS : OAUTH_ENDPOINTS;
    }

    // True while this kind (and, for Google or Microsoft, this purpose) owns
    // the oauth* fields.
    function signInOwns(kind, purpose) {
      if (state.oauthKind !== kind) return false;
      if (kind === 'gmail') return state.gmailPurpose === purpose;
      if (kind === 'microsoft') return state.microsoftPurpose === purpose;
      return true;
    }

    function signInFailed(code, detail, isDeviceCode) {
      if (detail && detail.unanswered) {
        state.oauthError = detail.unanswered;
        return;
      }
      if (state.oauthKind === 'microsoft') {
        if (code === 'no_mailbox' || code === 'account_mismatch') {
          state.microsoftPromptSelectAccount = true;
        }
        if (code === 'microsoft_sign_in_unavailable') {
          state.microsoftUnavailable = true;
          state.oauthError = '';
          return;
        }
        state.oauthError = mapMicrosoftSignInError(state.microsoftPurpose, code, detail, isDeviceCode);
        return;
      }
      if (state.oauthKind === 'gmail' && code === 'gmail_sign_in_unavailable' && state.gmailPurpose !== 'switch') {
        state.gmailUnavailable = true;
        state.oauthError = '';
        return;
      }
      state.oauthError = state.oauthKind === 'gmail'
        ? mapGmailSignInError(state.gmailPurpose, code, detail)
        : mapOAuthErrorCode(code);
    }

    async function cancelEmailOAuth(silent) {
      const attemptId = state.oauthAttemptId;
      let seen = null;
      const cancelUrl = signInEndpoints().cancel;
      const seq = state.oauthSeq;
      const cancelPayload = { attempt_id: attemptId };
      if (!silent && attemptId) {
        state.oauthBusy = true;
        state.oauthError = '';
        paint();
        const res = await cancelStep(attemptId, cancelUrl, cancelPayload);
        if (ended() || seq !== state.oauthSeq || attemptId !== state.oauthAttemptId) return;
        if (!res || !res.ok) {
          state.oauthBusy = false;
          const code = (res && res.body && (res.body.reason_code || res.body.code)) || 'unavailable';
          signInFailed(code, res && res.body, false);
          paint();
          // A paste fallback has no other poll if the listener has won.
          if (!state.oauthPasteResolver || !(res && (res.status === 409 || (res.body && res.body.unsure)))) return;
          seen = await pollEmailOAuthStatus(attemptId);
          if (ended() || seq !== state.oauthSeq || state.oauthAttemptId !== attemptId) return;
        }
      }
      state.oauthSeq += 1;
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
      if (silent && attemptId) {
        apiRequest(cancelUrl, 'POST', cancelPayload).catch(() => {});
      }
      resetOAuthUi(false);
      if (seen && seen.ok && seen.status) {
        finishSignIn(seen.status);
        return;
      }
      if (seen && !['cancelled', 'expired'].includes(seen.reason)) signInFailed(seen.reason, seen.detail, false);
      if (!silent) {
        paint();
        schedulePollIfNeeded();
        if (attemptId && signIn.handed === attemptId) fetchStatus(true);
      }
      return true;
    }

    function deviceCodeRemainingSeconds(dc) {
      if (!dc || typeof dc.expiresAt !== 'number' || !Number.isFinite(dc.expiresAt)) return 0;
      return Math.max(0, Math.floor((dc.expiresAt - nowFn()) / 1000));
    }

    function deviceCodeExpiryText(dc) {
      const secs = deviceCodeRemainingSeconds(dc);
      if (secs < 60) {
        return t('journal.window.sources.email.microsoft.code.expires.soon');
      }
      const mins = Math.max(1, Math.ceil(secs / 60));
      return t('journal.window.sources.email.microsoft.code.expires', [
        ['quantity', mins],
        ['count', frame.formatCount(mins)],
      ]);
    }

    function pollEmailOAuthStatus(attemptId) {
      const statusApi = signInEndpoints().status;
      return new Promise((resolve) => {
        const tick = async () => {
          if (ended() || !state.oauthWaiting || state.oauthAttemptId !== attemptId) {
            resolve({ ok: false, reason: 'cancelled' });
            return;
          }
          const res = await askUnlocked(statusApi + encodeURIComponent(attemptId));
          if (ended() || !state.oauthWaiting || state.oauthAttemptId !== attemptId) {
            resolve({ ok: false, reason: 'cancelled' });
            return;
          }
          if (res && res.ok && res.body) {
            if (res.body.state === 'signed_in' || res.body.state === 'completed') {
              const done = res.body.snapshot || res.body.status || await signedInMailbox(true);
              resolve({ ok: true, status: done, detail: { unanswered: unsureText() } });
              return;
            }
            if (res.body.state === 'cancelled') {
              resolve({ ok: false, reason: 'cancelled' });
              return;
            }
            if (res.body.state === 'failed' || res.body.state === 'expired') {
              const made = await signedInMailbox(false);
              if (made) {
                resolve({ ok: true, status: made });
                return;
              }
              const taken = res.body.state === 'expired' && signIn.taken === attemptId;
              if (taken && signIn.looks > 0) {
                signIn.looks -= 1;
                state.oauthPollTimer = ctx.setTimeout(tick, OAUTH_POLL_MS);
                return;
              }
              resolve(taken ? { ok: false, reason: 'unsure', detail: { unanswered: unsureText() } } : {
                ok: false,
                reason: (state.oauthKind === 'gmail' && res.body.error_code)
                  || res.body.reason_code || res.body.reason || res.body.code || res.body.state,
                detail: res.body,
              });
              return;
            }
            if (res.body.state === 'pending' && state.oauthDeviceCode) {
              if (typeof res.body.expires_in_remaining === 'number') {
                state.oauthDeviceCode.expiresAt = nowFn() + (res.body.expires_in_remaining * 1000);
              }
              const nextLabel = deviceCodeExpiryText(state.oauthDeviceCode);
              if (nextLabel !== state.oauthDeviceCode.renderedExpiryText) {
                state.oauthDeviceCode.renderedExpiryText = nextLabel;
                const statusText = root.querySelector('[data-code-status-text="true"]');
                if (statusText) {
                  statusText.textContent = t('journal.window.sources.email.microsoft.code.waiting') + ' \u00b7 ' + nextLabel;
                }
              }
            }
          }
          // Only the journal's own 403 is about the sign-in.
          if (res && (res.status === 400 || (res.status === 403 && SIGN_IN_FORBIDDEN.includes(codeOf(res.body)))
              || res.status === 404 || res.status === 409 || res.status === 422)) {
            resolve({
              ok: false,
              reason: (res.body && (res.body.reason_code || res.body.code || res.body.reason)) || 'denied',
              detail: res.body || null,
            });
            return;
          }
          const pollDelay = state.oauthDeviceCode && state.oauthDeviceCode.interval
            ? Math.max(OAUTH_POLL_MS, Number(state.oauthDeviceCode.interval) * 1000)
            : OAUTH_POLL_MS;
          state.oauthPollTimer = ctx.setTimeout(() => {
            state.oauthPollTimer = 0;
            tick();
          }, pollDelay);
        };
        tick();
      });
    }

    function finishSignIn(status) {
      const kind = state.oauthKind;
      signIn.done = state.oauthAttemptId;
      state.oauthSeq += 1;
      resetOAuthUi(false);
      state.discovery = null;
      state.reconnectMode = false;
      state.switchMode = false;
      state.noticeText = '';
      state.runReceipt = null;
      state.preview = null;
      state.previewError = '';
      if (kind === 'gmail') {
        state.gmailUnavailable = false;
        state.errorMsg = '';
      } else if (kind === 'microsoft') {
        state.microsoftUnavailable = false;
        state.microsoftPromptSelectAccount = false;
        state.microsoftReplaceExisting = false;
        state.errorMsg = '';
      }
      state.statusSeq += 1;
      clearPoll();
      if (status && typeof status.phase === 'string') applyStatus(status, false);
      else fetchStatus(false);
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
      const seq = state.oauthSeq;
      state.oauthBusy = true;
      state.oauthError = '';
      paint();
      const res = await finishStep(attemptId, rawUrl, {
        heard: true,
        refusedLater: (answer) => pasteFailed(answer, repaint),
      });
      if (ended() || !res || seq !== state.oauthSeq) return;
      const finishedSnap = res.body && (res.body.snapshot || res.body.status);
      if (res.ok && (finishedSnap || (res.body && (res.body.success || res.body.state === 'completed')))) {
        finishSignIn(finishedSnap);
        return;
      }
      // The attempt can have ended meanwhile, and its reason is told.
      if (state.oauthAttemptId === attemptId) pasteFailed(res);
    }

    function pasteFailed(res, draw = paint) {
      state.oauthBusy = false;
      const code = (res.body && (res.body.reason_code || res.body.code)) || 'callback_invalid';
      if (isTerminalSignInCode(code) || (state.oauthKind === 'gmail'
          && res.body && res.body.reason && res.body.reason !== 'callback_invalid')) {
        state.oauthSeq += 1;
        resetOAuthUi(true);
      } else {
        state.openFolds.add('oauth-paste');
      }
      signInFailed(code, res.body, false);
      draw();
      schedulePollIfNeeded();
    }

    function updateDeviceCodeCopiedUi() {
      const copied = Boolean(state.oauthDeviceCode && state.oauthDeviceCode.copied);
      const copyBtn = root.querySelector('[data-email-action="microsoft-code-copy-btn"]');
      if (copyBtn) {
        copyBtn.textContent = t(copied
          ? 'journal.window.sources.email.microsoft.code.copied'
          : 'journal.window.sources.email.microsoft.code.copy');
      }
      const live = root.querySelector('[data-code-copy-live="true"]');
      if (live) {
        live.textContent = copied ? t('journal.window.sources.email.microsoft.code.copied') : '';
      }
    }

    function selectDeviceCodePill() {
      const pill = root.querySelector('[data-email-action="microsoft-code-copy"]');
      if (!pill || typeof global.getSelection !== 'function' || typeof doc.createRange !== 'function') return;
      try {
        const range = doc.createRange();
        range.selectNodeContents(pill);
        const sel = global.getSelection();
        if (sel) {
          sel.removeAllRanges();
          sel.addRange(range);
        }
      } catch (_) {}
    }

    function copyDeviceCode() {
      if (!state.oauthDeviceCode || !state.oauthDeviceCode.userCode) return;
      if (!global.navigator || !global.navigator.clipboard || typeof global.navigator.clipboard.writeText !== 'function') {
        selectDeviceCodePill();
        return;
      }
      const clean = cleanDeviceCodeForCopy(state.oauthDeviceCode.userCode);
      const seq = state.oauthSeq;
      Promise.resolve(global.navigator.clipboard.writeText(clean)).then(() => {
        if (ended() || seq !== state.oauthSeq || !state.oauthDeviceCode) return;
        if (cleanDeviceCodeForCopy(state.oauthDeviceCode.userCode) !== clean) return;
        clearDeviceCodeCopiedTimer();
        state.oauthDeviceCode.copied = true;
        updateDeviceCodeCopiedUi();
        state.oauthDeviceCode.copiedTimer = ctx.setTimeout(() => {
          if (state.oauthDeviceCode) {
            state.oauthDeviceCode.copied = false;
            state.oauthDeviceCode.copiedTimer = 0;
            updateDeviceCodeCopiedUi();
          }
        }, 2000);
      }).catch(() => {
        selectDeviceCodePill();
      });
    }

    function handleMicrosoftStartFailure(purpose, mode, res) {
      const code = (res && res.body && (res.body.reason_code || res.body.code)) || 'exchange_failed';
      if (code === 'mailbox_switch_confirmation_required') {
        resetOAuthUi(false);
        const current = (res.body && typeof res.body.current_account === 'string' && res.body.current_account)
          || (state.status && state.status.account)
          || '';
        paint();
        askMicrosoftSwitchConfirm(mode, current, res.body.current_auth_mode);
        return true;
      }
      return false;
    }

    function buildMicrosoftStartPayload(purpose, mode, brokerRedirectUri, opts) {
      const snap = state.status || {};
      const payload = {
        purpose,
        mode,
        replace_existing: Boolean(opts && opts.replaceExisting),
      };
      if (brokerRedirectUri) payload.broker_redirect_uri = brokerRedirectUri;
      if (purpose === 'reconnect' && snap.account) {
        payload.login_hint = String(snap.account);
      }
      if (
        state.microsoftPromptSelectAccount
        || (opts && opts.promptSelectAccount)
        || (payload.replace_existing && isMicrosoftMailbox(snap))
      ) {
        payload.prompt_select_account = true;
      }
      return payload;
    }

    // One browser sign-in at a time: an open provider's OAuth (`oauth`),
    // Sign in with Google (`gmail`), or Sign in with Microsoft (`microsoft`,
    // with automatic RFC 8628 device-code fallback via Strategy 4).
    async function runBrowserSignIn(opts) {
      if (state.oauthAttemptId) {
        if (!await cancelEmailOAuth(false)) return;
      } else cancelEmailOAuth(true);
      const seq = ++state.oauthSeq;
      state.oauthKind = opts.kind;
      state.gmailPurpose = opts.kind === 'gmail' ? opts.purpose : '';
      state.microsoftPurpose = opts.kind === 'microsoft' ? opts.purpose : '';
      if (opts.kind === 'microsoft') {
        state.microsoftReplaceExisting = Boolean(opts.replaceExisting);
      }
      const endpoints = signInEndpoints();
      const fallbackCode = (opts.kind === 'gmail' || opts.kind === 'microsoft') ? 'exchange_failed' : 'oauth_unavailable';

      const controller = typeof global.AbortController === 'function' ? new global.AbortController() : null;
      state.oauthAbortController = controller;
      state.oauthBusy = true;
      state.oauthError = '';
      state.errorMsg = '';
      state.oauthProviderName = opts.providerName;
      paint();

      let switchPrompted = false;
      let terminalStartError = null;
      const abortRun = () => {
        if (controller && typeof controller.abort === 'function') {
          try { controller.abort(); } catch (_) {}
        }
      };
      // Once the dashboard has locked, no further step goes by itself.
      const still = global.solContinuity.visit();
      const lockedOut = async () => {
        await unlocked;
        terminalStartError = { code: fallbackCode, detail: { unanswered: notSentText() }, isDeviceCode: false };
        abortRun();
        return { available: false, reason: 'cancelled' };
      };

      const startAttempt = async (brokerRedirectUri) => {
        if (ended() || seq !== state.oauthSeq || switchPrompted || terminalStartError) {
          return { available: false, reason: 'cancelled' };
        }
        if (!still()) return lockedOut();
        const res = await startStep(endpoints.start, opts.buildPayload(brokerRedirectUri));
        if (ended() || seq !== state.oauthSeq || !res) {
          if (still() && res && res.ok && res.body && res.body.attempt_id) {
            apiRequest(endpoints.cancel, 'POST', { attempt_id: res.body.attempt_id });
          }
          return { available: false, reason: 'cancelled' };
        }
        if (opts.kind === 'microsoft' && !res.ok) {
          const code = (res.body && (res.body.reason_code || res.body.code)) || fallbackCode;
          if (code === 'mailbox_switch_confirmation_required') {
            switchPrompted = true;
            abortRun();
            handleMicrosoftStartFailure(opts.purpose, 'browser', res);
            return { available: false, reason: 'switch_prompted' };
          }
        }
        if (!res.ok || !res.body || !res.body.attempt_id || !res.body.authorize_url) {
          const code = (res.body && (res.body.reason_code || res.body.code)) || fallbackCode;
          if (brokerRedirectUri && code === 'invalid_redirect_uri') {
            return { available: false, reason: code };
          }
          terminalStartError = { code, detail: res.body, isDeviceCode: false };
          abortRun();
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

      const startDeviceCodeAttempt = opts.allowDeviceCode ? async () => {
        if (ended() || seq !== state.oauthSeq || switchPrompted || terminalStartError) {
          return { available: false, reason: 'cancelled' };
        }
        if (!still()) return lockedOut();
        state.oauthCodeStarting = true;
        paint();
        const res = await startStep(endpoints.start, opts.buildDeviceCodePayload());
        if (ended() || seq !== state.oauthSeq || !res) {
          if (still() && res && res.ok && res.body && res.body.attempt_id) {
            apiRequest(endpoints.cancel, 'POST', { attempt_id: res.body.attempt_id });
          }
          return { available: false, reason: 'cancelled' };
        }
        state.oauthCodeStarting = false;
        if (opts.kind === 'microsoft' && !res.ok) {
          const code = (res.body && (res.body.reason_code || res.body.code)) || fallbackCode;
          if (code === 'mailbox_switch_confirmation_required') {
            switchPrompted = true;
            abortRun();
            handleMicrosoftStartFailure(opts.purpose, 'device_code', res);
            return { available: false, reason: 'switch_prompted' };
          }
        }
        if (!res.ok || !res.body || !res.body.attempt_id || !res.body.user_code) {
          const code = (res.body && (res.body.reason_code || res.body.code)) || fallbackCode;
          terminalStartError = { code, detail: res.body, isDeviceCode: true };
          abortRun();
          return { available: false, reason: code };
        }
        state.oauthAttemptId = res.body.attempt_id;
        return {
          available: true,
          attemptId: res.body.attempt_id,
          userCode: res.body.user_code,
          verificationUri: res.body.verification_uri || MICROSOFT_DEVICE_VERIFY_URL,
          verificationUriComplete: res.body.verification_uri_complete || null,
          expiresIn: Number(res.body.expires_in || 900),
          interval: Number(res.body.interval || 5),
        };
      } : null;

      const releaseServerAttempt = async (attemptId) => {
        if (!still()) return true;
        const res = await apiRequest(endpoints.cancel, 'POST', { attempt_id: attemptId });
        if (ended() || seq !== state.oauthSeq || attemptId !== state.oauthAttemptId) return false;
        if (res && res.ok) return true;
        // The server may already have admitted the installation.
        state.oauthBusy = false;
        state.oauthWaiting = true;
        paint();
        const final = await pollEmailOAuthStatus(attemptId);
        if (ended() || seq !== state.oauthSeq || attemptId !== state.oauthAttemptId) return false;
        if (final.ok && final.status) finishSignIn(final.status);
        else {
          resetOAuthUi(false);
          if (final.reason !== 'cancelled') signInFailed(final.reason, final.detail, false);
          paint();
          schedulePollIfNeeded();
        }
        return false;
      };

      const broker = global.solstoneOAuthBroker;
      if (broker && typeof broker.run === 'function') {
        let out;
        let finishReached = false;
        try {
          const runOpts = {
            preferences: opts.preferences,
            signal: controller ? controller.signal : undefined,
            allowDeviceCode: Boolean(opts.allowDeviceCode),
            start: async ({ redirectUri }) => startAttempt(redirectUri || null),
            finish: async ({ attemptId, callbackUrl, strategy }) => {
              finishReached = true;
              // The owner's own address goes at the press.
              return finishForApp(seq, attemptId, callbackUrl, strategy === 'paste_url' ? () => true : still);
            },
            waitForCompletion: async ({ attemptId, strategy }) => {
              if (ended() || seq !== state.oauthSeq) return { ok: false, reason: 'cancelled' };
              state.oauthWaiting = true;
              if (strategy !== 'device_code') state.oauthPasteMode = false;
              state.oauthBusy = false;
              paint();
              return pollEmailOAuthStatus(attemptId);
            },
            onPasteFallback: ({ attemptId, authorizeUrl }) => new Promise((resolve) => {
              if (ended() || seq !== state.oauthSeq) {
                resolve({ outcome: 'cancelled' });
                return;
              }
              state.oauthAttemptId = attemptId || state.oauthAttemptId;
              state.oauthAuthorizeUrl = authorizeUrl || state.oauthAuthorizeUrl;
              state.oauthWaiting = true;
              state.oauthPasteMode = true;
              state.oauthBusy = false;
              state.oauthPasteResolver = resolve;
              paint();
            }),
          };
          if (startDeviceCodeAttempt) {
            runOpts.startDeviceCode = startDeviceCodeAttempt;
            runOpts.onDeviceCode = async (dc) => {
              if (ended() || seq !== state.oauthSeq) return { outcome: 'cancelled' };
              const expiresIn = Number(dc.expiresIn || 900);
              state.oauthAttemptId = dc.attemptId || state.oauthAttemptId;
              state.oauthDeviceCode = {
                userCode: dc.userCode || '',
                verificationUri: dc.verificationUri || MICROSOFT_DEVICE_VERIFY_URL,
                verificationUriComplete: dc.verificationUriComplete || null,
                expiresIn,
                expiresAt: nowFn() + (expiresIn * 1000),
                interval: Number(dc.interval || 5),
                expired: false,
                copied: false,
                copiedTimer: 0,
              };
              state.oauthWaiting = true;
              state.oauthPasteMode = false;
              state.oauthBusy = false;
              paint();
              return { shown: true };
            };
          }
          out = await broker.run(runOpts);
        } catch (_) {
          if (ended() || seq !== state.oauthSeq) return;
          if (switchPrompted) return;
          const attemptId = state.oauthAttemptId;
          if (attemptId && !finishReached && !await releaseServerAttempt(attemptId)) return;
          resetOAuthUi(true);
          if (terminalStartError) {
            signInFailed(terminalStartError.code, terminalStartError.detail, terminalStartError.isDeviceCode);
          } else {
            signInFailed(fallbackCode, null, false);
          }
          paint();
          schedulePollIfNeeded();
          return;
        }
        if (ended() || seq !== state.oauthSeq) return;
        if (switchPrompted) return;
        if (terminalStartError) {
          resetOAuthUi(true);
          signInFailed(terminalStartError.code, terminalStartError.detail, terminalStartError.isDeviceCode);
          paint();
          schedulePollIfNeeded();
          return;
        }
        const directBody = out && out.ok && out.result && out.result.ok && out.result.body;
        const directStatus = directBody && (directBody.snapshot || directBody.status);
        const polledStatus = out && out.ok && out.result && out.result.ok && out.result.status;
        if (directStatus || polledStatus) {
          finishSignIn(directStatus || polledStatus);
          return;
        }
        const errCode = (out && out.outcome === 'cancelled')
          ? 'cancelled'
          : ((out && out.result && out.result.body && (out.result.body.reason_code || out.result.body.code))
            || (out && out.result && out.result.reason)
            || (out && out.reason)
            || (out && out.outcome)
            || (state.oauthError ? '' : 'exchange_failed'));
        if (errCode === 'cancelled' || errCode === 'switch_prompted') {
          if (errCode === 'cancelled') {
            const attemptId = state.oauthAttemptId;
            const alreadyCancelledOnServer = Boolean(out && out.result && out.result.reason === 'cancelled');
            if (attemptId && !alreadyCancelledOnServer && !await releaseServerAttempt(attemptId)) return;
            resetOAuthUi(false);
            paint();
            schedulePollIfNeeded();
          }
          return;
        }
        const detail = (out && out.result && (out.result.body || out.result.detail)) || null;
        const wasDeviceCode = Boolean(state.oauthDeviceCode) || (out && out.strategy === 'device_code');
        if (wasDeviceCode && errCode === 'expired' && state.oauthDeviceCode) {
          const expiredCode = Object.assign({}, state.oauthDeviceCode, { expired: true, copied: false, copiedTimer: 0 });
          resetOAuthUi(false, true);
          state.oauthDeviceCode = expiredCode;
          state.oauthWaiting = true;
          paint();
          return;
        }
        const prevErr = state.oauthError;
        const nativeAttemptId = (out && out.strategy === 'native_broker' && !finishReached) ? state.oauthAttemptId : '';
        if (nativeAttemptId && !await releaseServerAttempt(nativeAttemptId)) return;
        resetOAuthUi(true);
        if (errCode) {
          signInFailed(errCode, detail, wasDeviceCode);
        } else {
          state.oauthError = prevErr;
        }
        paint();
        schedulePollIfNeeded();
        return;
      }

      // Direct fallback when window.solstoneOAuthBroker is absent
      const started = await startAttempt(null);
      if (ended() || seq !== state.oauthSeq) return;
      if (switchPrompted) return;
      if (!started.available) {
        resetOAuthUi(true);
        if (terminalStartError) {
          signInFailed(terminalStartError.code, terminalStartError.detail, terminalStartError.isDeviceCode);
        }
        paint();
        schedulePollIfNeeded();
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
      if (ended() || seq !== state.oauthSeq || !state.oauthWaiting || state.oauthAttemptId !== started.attemptId) return;
      if (waited && waited.ok && waited.status) {
        finishSignIn(waited.status);
        return;
      }
      if (waited && waited.reason === 'cancelled') {
        resetOAuthUi(false);
        paint();
        schedulePollIfNeeded();
        return;
      }
      resetOAuthUi(true);
      signInFailed((waited && waited.reason) || 'expired', waited && waited.detail, false);
      paint();
      schedulePollIfNeeded();
    }

    // Direct RFC 8628 short-code sign-in for Microsoft (another device,
    // headless journal, retry after expiry, or switch from browser wait).
    async function startMicrosoftDeviceCodeSignIn(purpose, opts) {
      if (state.oauthAttemptId) {
        if (!await cancelEmailOAuth(false)) return;
      } else cancelEmailOAuth(true);
      const seq = ++state.oauthSeq;
      state.oauthKind = 'microsoft';
      state.microsoftPurpose = purpose;
      state.microsoftReplaceExisting = Boolean(opts && opts.replaceExisting);
      state.oauthBusy = true;
      state.oauthCodeStarting = true;
      state.oauthError = '';
      state.errorMsg = '';
      state.oauthProviderName = MICROSOFT_PROVIDER_NAME;
      paint();

      const still = global.solContinuity.visit();
      const res = await startStep(
        MICROSOFT_ENDPOINTS.start,
        buildMicrosoftStartPayload(purpose, 'device_code', null, opts)
      );
      if (ended() || !res || seq !== state.oauthSeq) {
        if (still() && res && res.ok && res.body && res.body.attempt_id) {
          apiRequest(MICROSOFT_ENDPOINTS.cancel, 'POST', { attempt_id: res.body.attempt_id });
        }
        return;
      }
      state.oauthCodeStarting = false;
      if (!res.ok && handleMicrosoftStartFailure(purpose, 'device_code', res)) return;
      if (!res.ok || !res.body || !res.body.attempt_id || !res.body.user_code) {
        const code = (res.body && (res.body.reason_code || res.body.code)) || 'exchange_failed';
        resetOAuthUi(true);
        signInFailed(code, res.body, true);
        paint();
        schedulePollIfNeeded();
        return;
      }

      const attemptId = res.body.attempt_id;
      const expiresIn = Number(res.body.expires_in || 900);
      state.oauthAttemptId = attemptId;
      state.oauthDeviceCode = {
        userCode: res.body.user_code,
        verificationUri: res.body.verification_uri || MICROSOFT_DEVICE_VERIFY_URL,
        verificationUriComplete: res.body.verification_uri_complete || null,
        expiresIn,
        expiresAt: nowFn() + (expiresIn * 1000),
        interval: Number(res.body.interval || 5),
        expired: false,
        copied: false,
        copiedTimer: 0,
      };
      state.oauthWaiting = true;
      state.oauthPasteMode = false;
      state.oauthBusy = false;
      paint();

      const waited = await pollEmailOAuthStatus(attemptId);
      if (ended() || seq !== state.oauthSeq || !state.oauthWaiting || state.oauthAttemptId !== attemptId) return;
      if (waited && waited.ok && waited.status) {
        finishSignIn(waited.status);
        return;
      }
      if (waited && waited.reason === 'cancelled') {
        resetOAuthUi(false);
        paint();
        schedulePollIfNeeded();
        return;
      }
      const reason = waited && waited.ok ? 'unsure' : (waited && waited.reason) || 'expired';
      if (reason === 'expired' && state.oauthDeviceCode) {
        const expiredCode = Object.assign({}, state.oauthDeviceCode, { expired: true, copied: false, copiedTimer: 0 });
        resetOAuthUi(false, true);
        state.oauthDeviceCode = expiredCode;
        state.oauthWaiting = true;
        paint();
        return;
      }
      resetOAuthUi(true);
      signInFailed(reason, waited && waited.detail, true);
      paint();
      schedulePollIfNeeded();
    }

    function startMicrosoftSignIn(purpose, opts) {
      if (opts && opts.mode === 'device_code') {
        return startMicrosoftDeviceCodeSignIn(purpose, opts);
      }
      return runBrowserSignIn({
        kind: 'microsoft',
        purpose,
        replaceExisting: Boolean(opts && opts.replaceExisting),
        providerName: MICROSOFT_PROVIDER_NAME,
        preferences: MICROSOFT_BROKER_PREFERENCES,
        allowDeviceCode: true,
        buildPayload: (brokerRedirectUri) => buildMicrosoftStartPayload(purpose, 'browser', brokerRedirectUri, opts),
        buildDeviceCodePayload: () => buildMicrosoftStartPayload(purpose, 'device_code', null, opts),
      });
    }

    async function enterSwitchMode() {
      if (state.oauthAttemptId) {
        if (!await cancelEmailOAuth(false)) return;
      } else cancelEmailOAuth(true);
      state.switchMode = true;
      state.selectedProvider = 'microsoft';
      state.emailInput = '';
      clearConnectionFields();
      paint();
    }

    function askMicrosoftSwitchConfirm(mode, overrideAccount, overrideAuthMode) {
      closeModal();
      const snap = state.status || {};
      const current = overrideAccount || String(snap.account || '');
      const keepP = frame.text(doc, 'p', null, t('journal.window.sources.email.microsoft.switch.modal.keep', [
        ['current', current],
      ]));
      const changeP = frame.text(doc, 'p', null, t('journal.window.sources.email.microsoft.switch.modal.change', [
        ['current', current],
      ]));
      const reverseP = frame.text(doc, 'p', null, t('journal.window.sources.email.microsoft.switch.modal.reverse', [
        ['current', current],
      ]));
      state.activeModal = frame.openConfirmModal(doc, ctx, root, {
        id: 'switch-to-microsoft',
        title: t('journal.window.sources.email.microsoft.switch.modal.title', [['current', current]]),
        bodyNodes: [keepP, changeP, reverseP,
          (overrideAuthMode ? overrideAuthMode === 'gmail_api' : isGmailApiStatus(snap))
            ? gmailSignoutWarning() : null,
        ],
        cancelLabel: t('journal.window.sources.email.switch.banner.back', [['account', current]]),
        confirmLabel: t('journal.window.sources.email.microsoft.switch.modal.confirm'),
        danger: false,
        onCancel: () => { state.activeModal = null; flushDeferredPaint(); },
        onConfirm: (close) => {
          close(false);
          state.activeModal = null;
          startMicrosoftSignIn('connect', { mode: mode || 'browser', replaceExisting: true });
        },
      });
    }

    // purpose: `connect` a new mailbox, `switch` an app-password mailbox, or
    // `reconnect` one whose Google sign-in stopped or is needed again.
    function startGmailSignIn(purpose) {
      if (purpose === 'connect' && state.switchMode) return;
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
      if (state.switchMode) return;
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

    // What a connect is sent from. The reason it is given is about that.
    const connectForm = () => [mailboxOf(state.status), state.selectedProvider, state.emailInput.trim(),
      state.hostInput.trim(), state.portInput, state.tlsModeInput].join('\n');

    // The reason for a mailbox that the page isn't about any more.
    function tellAside(text, account) {
      if (state.errorMsg === unsureText()) state.errorMsg = '';
      global.AppServices?.notifications?.show({
        icon: 'triangle-alert', title: text, message: account, action: global.location.pathname,
      });
      repaint();
      schedulePollIfNeeded();
    }

    async function submitConnect(pinnedFingerprint) {
      if (state.switchMode) return;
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
        state.passwordHost = payload.host;
        if (pinnedFingerprint) payload.cert_sha256 = pinnedFingerprint;
      }
      state.statusSeq += 1;
      clearPoll();
      state.busy = 'connect';
      state.errorMsg = '';
      state.errorFocusPw = false;
      if (!pinnedFingerprint) state.pendingCertFingerprint = '';
      paint();
      const submittedForm = state.discoverySeq;
      const form = connectForm();
      const failed = (answer, draw) => {
        const code = codeOf(answer.body);
        if (!code || (submittedForm === state.discoverySeq && form === connectForm())) connectFailed(answer, imapMode, draw);
        // Only the form it is for can ask about a certificate.
        else tellAside(mapErrorCode(code === 'tls_untrusted_cert' ? '' : code, imapMode), email);
      };
      const res = await connectStep(payload, imapMode, (answer) => failed(answer, repaint));
      if (ended() || !res) return;
      state.busy = '';
      if (res.ok && res.body && res.body.status) {
        clearSetupPassword();
        state.pendingCertFingerprint = '';
        state.reconnectMode = false;
        state.switchMode = false;
        state.microsoftReplaceExisting = false;
        state.errorMsg = '';
        applyStatus(res.body.status, false);
        return;
      }
      failed(res);
    }

    function connectFailed(res, imapMode, draw = paint) {
      const code = res.body && typeof res.body.code === 'string' ? res.body.code : '';
      if (code === 'tls_untrusted_cert' && res.body && typeof res.body.fingerprint === 'string' && res.body.loopback) {
        state.pendingCertFingerprint = res.body.fingerprint;
        state.errorMsg = '';
        state.errorFocusPw = false;
        draw();
        schedulePollIfNeeded();
        return;
      }
      state.pendingCertFingerprint = '';
      state.errorMsg = (res.body && res.body.unanswered) || mapErrorCode(code, imapMode);
      state.errorFocusPw = code === 'auth_failed'
        || code === 'password_rejected'
        || code === 'auth_app_password_required'
        || code === 'app_password_required'
        || code === 'auth_password_expired'
        || code === 'password_expired'
        || (!imapMode && code === 'invalid_input');
      draw();
      schedulePollIfNeeded();
      if (state.errorFocusPw && draw === paint) {
        const pwInput = root.querySelector('#email-app-password');
        if (pwInput && typeof pwInput.focus === 'function') pwInput.focus();
      }
    }

    async function cancelScan() {
      if (state.busy) return;
      await change({
        busy: 'scan',
        subject: 'email scan ' + mailboxOf(state.status),
        kind: 'email-scan',
        repeatable: true,
        url: SCAN_CANCEL_API,
        body: {},
        refused: [],
        shown: (snap) => snap.phase !== 'scanning',
      });
    }

    // Nothing has begun when one of these is answered with a reason of its own.
    const notBegun = (error) => error.status < 500 && ![401, 403].includes(error.status) && codeOf(error.payload) !== '';

    async function resumeScan() {
      if (state.busy) return;
      await change({
        busy: 'scan',
        subject: 'email scan ' + mailboxOf(state.status),
        kind: 'start',
        url: SCAN_RESUME_API,
        body: {},
        refused: notBegun,
        shown: (snap) => snap.connected !== false && snap.phase !== 'scan_paused',
      });
    }

    async function submitChoice() {
      if (!state.preview || state.busy || state.selectedTypes.length === 0) return;
      const choice = {
        range: state.selectedRange,
        types: state.selectedTypes.slice(),
        attachments: state.selectedFiles,
        keep_originals: state.keepOriginals,
      };
      if (state.status.connection) choice.connection = state.status.connection;
      const before = state.status && state.status.choice && state.status.choice.updated_at;
      const listed = (types) => (Array.isArray(types) ? types.slice().sort().join() : '');
      const picks = () => [state.selectedRange, listed(state.selectedTypes), state.selectedFiles, state.keepOriginals].join(' ');
      const pressed = picks();
      await change({
        busy: 'choice',
        subject: 'email choice ' + mailboxOf(state.status),
        kind: 'choose',
        url: CHOICE_API,
        body: choice,
        refused: refusedFor(['invalid_input', 'not_connected', 'busy']),
        shown: ({ choice: saved, connection }) => Boolean(saved)
          && connection === choice.connection
          && saved.updated_at !== before
          && saved.range === choice.range
          && listed(saved.types) === listed(choice.types)
          && normalizeFiles(saved.attachments) === normalizeFiles(choice.attachments)
          && Boolean(saved.keep_originals) === choice.keep_originals,
        done() {
          // Newer picks stay open.
          if (picks() === pressed) state.widenMode = false;
          state.noticeTone = '';
          state.noticeText = '';
        },
      });
    }

    async function triggerSync() {
      if (state.busy || isSyncing(state.status)) return;
      const checkedAt = (snap) => snap.sync && snap.sync.last_checked_at;
      state.noticeText = '';
      await change({
        busy: 'check',
        subject: 'email check ' + mailboxOf(state.status),
        kind: 'start',
        url: SYNC_API,
        body: {},
        refused: notBegun,
        first: readNow,
        again: true,
        // One that ran already ends without saying whose it was.
        shown: (snap, before) => !isSyncing(before) && (isSyncing(snap) || checkedAt(snap) !== checkedAt(before)),
      });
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
      state.statusSeq += 1;
      clearPoll();
      state.busy = 'password';
      state.errorMsg = '';
      paint();
      const payload = imapMode ? { password: pw } : { app_password: pw };
      if (state.status.connection) payload.connection = state.status.connection;
      const at = typed;
      const { account } = state.status;
      const mailbox = mailboxOf(state.status);
      const reason = ({ body }) => (body && body.unanswered) || mapErrorCode(codeOf(body), imapMode);
      const res = await newPasswordStep(payload, (answer) => {
        if (mailboxOf(state.status) !== mailbox) {
          tellAside(reason(answer), account);
          return;
        }
        state.errorMsg = reason(answer);
        repaint();
      });
      if (ended() || !res) return;
      state.busy = '';
      if (res.ok && res.body && res.body.status) {
        // What was typed since stays.
        if (typed === at) {
          state.newPasswordInput = '';
          state.showNewPassword = false;
          state.replacePwOpen = false;
        }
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
        state.errorMsg = reason(res);
        paint();
        schedulePollIfNeeded();
        const input = root.querySelector('#email-new-password');
        if (input && typeof input.focus === 'function') input.focus();
      }
    }

    function gmailSignoutWarning() {
      return frame.text(doc, 'p', 'ss-act-hint', t('journal.window.sources.email.gmail.signout.warning'));
    }

    function askDisconnect() {
      if (state.busy) return;
      closeModal();
      const snap = state.status || {};
      const imapMode = isImapProvider(snap.provider);
      const msMode = isMicrosoftMailbox(snap);
      const oauthMode = isOAuthStatus(snap);
      let titleKey;
      let bodyKey;
      if (msMode) {
        titleKey = 'journal.window.sources.email.microsoft.disconnect.modal.title';
        bodyKey = 'journal.window.sources.email.microsoft.disconnect.modal.body';
      } else if (isGmailApiStatus(snap)) {
        titleKey = 'journal.window.sources.email.disconnect.modal.title';
        bodyKey = 'journal.window.sources.email.gmail.disconnect.modal.body';
      } else if (oauthMode) {
        titleKey = imapMode
          ? 'journal.window.sources.email.imap.disconnect.modal.title'
          : 'journal.window.sources.email.disconnect.modal.title';
        bodyKey = 'journal.window.sources.email.oauth.disconnect.modal.body';
      } else {
        titleKey = imapMode
          ? 'journal.window.sources.email.imap.disconnect.modal.title'
          : 'journal.window.sources.email.disconnect.modal.title';
        bodyKey = imapMode
          ? 'journal.window.sources.email.imap.disconnect.modal.body'
          : 'journal.window.sources.email.disconnect.modal.body';
      }
      const modalOpts = {
        id: msMode ? 'disconnect-microsoft' : 'disconnect-gmail',
        title: t(titleKey),
        cancelLabel: t('journal.window.sources.selective.action.cancel'),
        confirmLabel: t('journal.window.sources.selective.action.disconnect'),
        danger: true,
        onCancel: () => { state.activeModal = null; flushDeferredPaint(); },
        onConfirm: async (close) => {
          if (state.busy) return;
          const signIns = state.oauthSeq;
          const still = global.solContinuity.visit();
          await change({
            busy: 'disconnect',
            close,
            subject: 'email mailbox',
            kind: 'disconnect',
            url: EMAIL_API,
            method: 'DELETE',
            refused: [],
            shown: (status) => status.connected === false,
            done() {
              // One that was begun since goes on, with what it was begun from.
              if (state.oauthSeq !== signIns) return;
              if (still()) cancelEmailOAuth(true);
              state.widenMode = false;
              clearReplacementPassword();
              state.reconnectMode = false;
              state.switchMode = false;
              state.microsoftReplaceExisting = false;
              state.noticeText = '';
            },
          });
        },
      };
      if (msMode) {
        const bodyP = frame.text(doc, 'p', null, t(bodyKey));
        const linkP = frame.el(doc, 'p', null);
        linkP.appendChild(frame.link(
          doc,
          'ss-inline-link',
          t('journal.window.sources.email.microsoft.consent.manage.link'),
          MICROSOFT_CONSENT_MANAGE_URL,
          { target: '_blank', rel: 'noopener noreferrer', 'data-microsoft-consent-link': 'true' }
        ));
        modalOpts.bodyNodes = [bodyP, linkP];
      } else if (isGmailApiStatus(snap)) {
        modalOpts.bodyNodes = [frame.text(doc, 'p', null, t(bodyKey)), gmailSignoutWarning()];
      } else {
        modalOpts.body = t(bodyKey);
      }
      state.activeModal = frame.openConfirmModal(doc, ctx, root, modalOpts);
    }

    async function askTrashRun(run) {
      const snap = state.status || {};
      const imapMode = isImapProvider(snap.provider);
      const msMode = isMicrosoftMailbox(snap);
      if (state.busy) return;
      state.errorMsg = '';
      const previewRes = await apiRequest(EMAIL_API + '/runs/' + encodeURIComponent(run.id) + '/delete', 'GET');
      if (ended() || !previewRes || state.busy) return;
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
        body: t(msMode
          ? 'journal.window.sources.email.microsoft.runs.modal.body'
          : (imapMode
            ? 'journal.window.sources.email.imap.runs.modal.body'
            : 'journal.window.sources.email.runs.modal.body'), [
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
        onCancel: () => { state.activeModal = null; flushDeferredPaint(); },
        onConfirm: async (close) => {
          if (state.busy) return;
          state.runReceipt = null;
          await changes.send({
            ends: begin('trash', close),
            subject: 'email run ' + run.id,
            kind: 'trash',
            url: EMAIL_API + '/runs/' + encodeURIComponent(run.id),
            method: 'DELETE',
            body: { erase: false, backups: false },
            refused: refusedFor(['invalid_input', 'not_found']),
            words: (error) => (error.payload.code ? t('journal.window.sources.email.error.action') : ''),
            shown: (status) => !listedRun(status, run.id) && !listIsFull(status),
            async saved(answer, { newest, read }) {
              if (newest) state.errorMsg = Number(answer.failed_segments || 0) > 0 ? t('journal.window.sources.email.error.action') : '';
              const moved = answer.moved_messages;
              const showReceipt = newest || !state.runReceipt;
              if (Array.isArray(answer.runs) && !listedRun(answer, run.id) && !listIsFull(answer)) {
                // Only a deletion reply can supply a count and recovery IDs.
                if (showReceipt) state.runReceipt = { messages: null, trashIds: [], runId: run.id };
              } else if (!Number.isSafeInteger(moved) || moved < 0) {
                if (newest) state.errorMsg = t('journal.window.sources.email.error.action');
              } else if (showReceipt && answer.moved_segments !== 0 && (answer.moved_segments > 0 || moved > 0)) {
                state.runReceipt = {
                  messages: moved,
                  trashIds: Array.isArray(answer.trash_ids) ? answer.trash_ids.filter((id) => typeof id === 'string' && id) : [],
                  runId: run.id,
                  recovered: false,
                  recoverError: false,
                };
              }
              // A read showed it, and is drawn.
              if (answer.phase || read) repaint();
              else await fetchStatus(false);
            },
            failed(text) {
              state.errorMsg = text;
              repaint();
              schedulePollIfNeeded();
            },
          });
        },
      });
      void window.TrashDays?.sayIn(state.activeModal.bodyContainer);
    }

    const listedRun = (snap, id) => (snap.runs || []).find((one) => one.id === id);
    // The journal lists the newest 50, so in a full list one can be missing only for its age.
    const listIsFull = (snap) => (snap.runs || []).length >= 50;

    async function recoverRunReceipt() {
      const receipt = state.runReceipt;
      if (state.busy || !receipt || !receipt.trashIds.length) return;
      // Another run may have gone to trash since.
      const draw = (patch) => {
        if (state.runReceipt && state.runReceipt.runId === receipt.runId) {
          state.runReceipt = Object.assign({}, state.runReceipt, patch);
        }
      };
      // A press that only waits for the one before it has what that one read.
      let before = receipt.before || null;
      // A run stays listed while any of it is there.
      const isBack = (status) => {
        const now = listedRun(status, receipt.runId);
        const was = listedRun(before, receipt.runId);
        if (!now || (!was && listIsFull(before))) return false;
        return now.live_segments >= (was ? was.live_segments : 0) + receipt.trashIds.length;
      };
      await changes.send({
        ends: begin('recover'),
        subject: 'email run ' + receipt.runId,
        kind: 'recover',
        url: TRASH_RECOVER_API,
        body: { ids: receipt.trashIds },
        refused: [],
        words: () => '',
        async first() {
          before = await readNow();
          draw({ before });
          return before;
        },
        shown: isBack,
        async saved(answer, { newest, read }) {
          if (newest) state.errorMsg = '';
          if (!answer.phase && !read) await fetchStatus(false);
          // Those it couldn't find in trash can be back already.
          const missed = Array.isArray(answer.failed) && answer.failed.length > 0 && !isBack(state.status);
          draw(missed ? { recoverError: true } : { recovered: true, recoverError: false });
          repaint();
        },
        failed(text) {
          state.errorMsg = text;
          repaint();
          schedulePollIfNeeded();
        },
      });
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
          saveChooseDraft();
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
        if (c.already_synced > 0) {
          items.push({ label: t('journal.window.sources.email.files.already.synced'), count: c.already_synced });
        }
        const fold = frame.renderLeftOutDisclosure(doc, {
          foldId: 'files-breakdown',
          open: state.openFolds.has('files-breakdown'),
          onToggle: (isOpen) => {
            if (isOpen) state.openFolds.add('files-breakdown');
            else state.openFolds.delete('files-breakdown');
          },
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
          saveChooseDraft();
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
        known: !!filesPreview,
      };
    }

    // Extra file count estimate, kept apart from the message estimate.
    function renderFileEstimate(body, files) {
      if (!files || files.scope === 'names' || !files.known) return;
      const band = frame.renderEstimateBand(doc, {
        heading: t('journal.window.sources.email.files.estimate.heading'),
        isZero: files.newFiles === 0,
        zeroLine: t('journal.window.sources.email.files.estimate.zero'),
        units: [
          t('journal.window.sources.email.files.estimate.files', [['quantity', files.newFiles], ['count', frame.formatCount(files.newFiles)]]),
        ],
        glossNodes: [frame.text(doc, 'span', null, t('journal.window.sources.email.files.estimate.gloss'))],
      });
      band.setAttribute('data-files-estimate', 'true');
      body.appendChild(band);
    }

    function choiceRangeLabel(preset, saved) {
      if (preset !== 'none' || !saved) return rangeLabel(preset);
      const ms = saved.confirmed_at_ms;
      if (!Number.isSafeInteger(ms) || !Number.isFinite(new Date(ms).getTime())) {
        return t('journal.window.sources.photos.fact.range.today');
      }
      const date = frame.formatShortDate(new Date(ms).toISOString(), timeZone);
      return t('journal.window.sources.selective.range.all.since', [['month', date]]);
    }

    function renderChoiceControls(body, isWiden) {
      const snap = state.status;
      const preview = state.preview;
      const covered = (preview && Array.isArray(preview.covered_ranges))
        ? preview.covered_ranges
        : (snap && snap.choice && Array.isArray(snap.choice.covered_ranges) ? snap.choice.covered_ranges : []);
      const earliest = global.JournalFormat.namedMonth((preview && preview.earliest_month) || (snap && snap.scan && snap.scan.earliest_month) || '');
      const ranges = (preview && preview.ranges) || { '30d': 0, '6m': 0, '1y': 0, all: 0, none: 0 };
      const rangeDeltas = (preview && preview.range_deltas) || ranges;

      if (state.previewError) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.previewError }));
        const retry = frame.text(doc, 'button', 'ss-btn', t('journal.window.sources.selective.action.try.again'), {
          type: 'button', 'data-email-action': 'retry-preview',
        });
        retry.addEventListener('click', () => {
          fetchPreview();
          paint();
        });
        body.appendChild(retry);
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
        if (preset === 'none' && isWiden) {
          const delta = preview && (state.selectedRange === preset
            ? preview.delta_messages : preview.range_deltas && preview.range_deltas.none);
          if (Number.isSafeInteger(delta) && delta >= 0) {
            rightDelta = delta > 0;
            rightPrimary = rightDelta
              ? t('journal.window.sources.email.choose.range.delta', [['quantity', delta], ['count', frame.formatCount(delta)]])
              : t('journal.window.sources.email.choose.range.count', [['quantity', delta], ['count', frame.formatCount(delta)]]);
          }
        } else if (preset === 'none') {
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
          label: choiceRangeLabel(preset, isWiden && snap && snap.choice),
          subLabel,
          covered: !!preview && isCovered,
          rightPrimary: preview ? rightPrimary : '',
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
          saveChooseDraft();
          fetchPreview();
          paint();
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
          saveChooseDraft();
          fetchPreview();
          paint();
        });
        left.appendChild(cb);
        const textWrap = frame.el(doc, 'span', null);
        textWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-t', typeLabel(mt)));
        textWrap.appendChild(frame.text(doc, 'span', 'ss-choice-row-d', typeDesc(mt)));
        left.appendChild(textWrap);
        row.appendChild(left);
        if (preview) row.appendChild(frame.text(doc, 'span', 'ss-choice-row-r', frame.formatCount(typeCounts[mt] || 0)));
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

      const glossNodes = [frame.text(doc, 'span', null, t('journal.window.sources.email.choose.estimate.gloss1'))];
      if (!isZero) {
        glossNodes.push(frame.text(doc, 'span', null, t('journal.window.sources.email.choose.estimate.gloss2')));
      }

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

      if (preview) body.appendChild(frame.renderEstimateBand(doc, {
        heading: isWiden
          ? t('journal.window.sources.selective.estimate.delta.heading')
          : t('journal.window.sources.selective.estimate.heading'),
        isZero,
        zeroLine: t('journal.window.sources.email.choose.estimate.zero'),
        units,
        glossNodes,
      }));

      if (preview) renderFileEstimate(body, files);

      if (state.errorMsg) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      }

      const actions = frame.el(doc, 'div', 'ss-act-row');
      let primaryLabel;
      if (!preview) {
        primaryLabel = state.previewError ? t('journal.window.sources.selective.action.save.choice')
          : t('journal.window.sources.email.discover.checking');
      } else if (isWiden) {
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
      if (!preview || noTypes || state.busy) {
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

    function renderMicrosoftDeviceCodePanel(parent, purpose) {
      const dc = state.oauthDeviceCode;
      if (!dc) return;
      const box = frame.el(doc, 'div', 'ss-oauth-wait', { 'data-microsoft-device-code': 'true' });
      if (dc.expired || !dc.userCode) {
        box.appendChild(frame.renderNotice(doc, {
          tone: dc.expired ? 'err' : '',
          text: t(dc.expired ? 'journal.window.sources.email.microsoft.code.expired' : 'journal.window.sources.email.microsoft.code.waiting'),
        }));
        const act = frame.el(doc, 'div', 'ss-act-row');
        const newBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.email.microsoft.code.new'), {
          type: 'button',
          'data-email-action': 'microsoft-code-new',
        });
        newBtn.addEventListener('click', () => {
          startMicrosoftSignIn(purpose, {
            mode: 'device_code',
            replaceExisting: state.microsoftReplaceExisting || (purpose === 'connect' && state.switchMode),
          });
        });
        act.appendChild(newBtn);
        const cancelBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.email.oauth.cancel'), {
          type: 'button',
          'data-email-action': 'oauth-cancel',
        });
        cancelBtn.addEventListener('click', () => cancelEmailOAuth(false));
        act.appendChild(cancelBtn);
        box.appendChild(act);
        parent.appendChild(box);
        return;
      }

      box.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.microsoft.code.prompt')));
      const bar = frame.el(doc, 'div', 'ss-code-bar');
      const pill = frame.text(doc, 'span', 'ss-code-pill', formatDeviceCodeDisplay(dc.userCode), {
        role: 'button',
        tabindex: '0',
        'data-email-action': 'microsoft-code-copy',
        'data-device-code': cleanDeviceCodeForCopy(dc.userCode),
      });
      pill.addEventListener('click', copyDeviceCode);
      pill.addEventListener('keydown', (e) => {
        if (e && (e.key === 'Enter' || e.key === ' ')) {
          if (typeof e.preventDefault === 'function') e.preventDefault();
          copyDeviceCode();
        }
      });
      bar.appendChild(pill);

      const barActs = frame.el(doc, 'div', 'ss-code-bar-actions');
      const copyBtn = frame.text(
        doc,
        'button',
        'ss-btn',
        t(dc.copied
          ? 'journal.window.sources.email.microsoft.code.copied'
          : 'journal.window.sources.email.microsoft.code.copy'),
        { type: 'button', 'data-email-action': 'microsoft-code-copy-btn' }
      );
      copyBtn.addEventListener('click', copyDeviceCode);
      barActs.appendChild(copyBtn);
      barActs.appendChild(frame.text(
        doc,
        'span',
        'sr-only',
        dc.copied ? t('journal.window.sources.email.microsoft.code.copied') : '',
        { 'aria-live': 'polite', 'data-code-copy-live': 'true' }
      ));

      const openHref = isSafeHttpsUrl(dc.verificationUriComplete)
        ? dc.verificationUriComplete
        : (isSafeHttpsUrl(dc.verificationUri) ? dc.verificationUri : MICROSOFT_DEVICE_VERIFY_URL);
      barActs.appendChild(frame.link(
        doc,
        'ss-btn pri',
        t('journal.window.sources.email.microsoft.code.open'),
        openHref,
        { target: '_blank', rel: 'noopener noreferrer', 'data-email-action': 'microsoft-code-open' }
      ));
      bar.appendChild(barActs);
      box.appendChild(bar);

      const foot = frame.el(doc, 'div', 'ss-code-foot');
      const statusSpan = frame.el(doc, 'span', 'ss-code-status', { 'aria-live': 'polite' });
      statusSpan.appendChild(frame.el(doc, 'span', 'ss-code-dot', { 'aria-hidden': 'true' }));
      const expiryText = deviceCodeExpiryText(dc);
      dc.renderedExpiryText = expiryText;
      statusSpan.appendChild(frame.text(
        doc,
        'span',
        null,
        t('journal.window.sources.email.microsoft.code.waiting') + ' \u00b7 ' + expiryText,
        { 'data-code-status-text': 'true' }
      ));
      foot.appendChild(statusSpan);

      const cancelBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.email.oauth.cancel'), {
        type: 'button',
        'data-email-action': 'oauth-cancel',
      });
      cancelBtn.addEventListener('click', () => cancelEmailOAuth(false));
      foot.appendChild(cancelBtn);
      box.appendChild(foot);
      parent.appendChild(box);
    }

    function renderOAuthWaitingPanel(parent, kind, purpose) {
      if (!state.oauthWaiting || !signInOwns(kind, purpose)) return;
      if (kind === 'microsoft' && state.oauthDeviceCode) {
        renderMicrosoftDeviceCodePanel(parent, purpose);
        return;
      }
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

      if (kind === 'microsoft') {
        const switchCodeRow = frame.el(doc, 'div', null);
        const switchCodeBtn = frame.text(
          doc,
          'button',
          'ss-link-btn',
          t('journal.window.sources.email.microsoft.waiting.code.switch'),
          { type: 'button', 'data-email-action': 'microsoft-wait-to-code' }
        );
        switchCodeBtn.addEventListener('click', () => {
          startMicrosoftSignIn(purpose, {
            mode: 'device_code',
            replaceExisting: state.microsoftReplaceExisting || (purpose === 'connect' && state.switchMode),
          });
        });
        switchCodeRow.appendChild(switchCodeBtn);
        box.appendChild(switchCodeRow);
      }

      const renderPasteForm = (container) => {
        container.appendChild(frame.text(doc, 'label', 'ss-field-lbl', t('journal.window.sources.email.oauth.paste.label'), {
          for: 'email-oauth-callback-url',
        }));
        const wrap = frame.el(doc, 'div', 'ss-pw-wrap');
        const placeholderKey = kind === 'microsoft'
          ? 'journal.window.sources.email.microsoft.paste.placeholder'
          : (kind === 'gmail'
            ? 'journal.window.sources.email.gmail.paste.placeholder'
            : 'journal.window.sources.email.oauth.paste.placeholder');
        const input = frame.el(doc, 'input', 'ss-input', {
          id: 'email-oauth-callback-url',
          type: 'text',
          autocomplete: 'off',
          spellcheck: 'false',
          placeholder: t(placeholderKey),
        });
        input.value = state.oauthPasteInput;
        input.addEventListener('input', (e) => {
          state.oauthPasteInput = e.target ? e.target.value : input.value;
          typed += 1;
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
        const fold = createFold(
          'oauth-paste',
          t('journal.window.sources.email.oauth.paste.summary'),
          { 'data-oauth-paste-fold': 'true' },
        );
        const foldBody = frame.el(doc, 'div', 'ss-fold-body');
        renderPasteForm(foldBody);
        fold.appendChild(foldBody);
        box.appendChild(fold);
      }
      parent.appendChild(box);
    }

    function storageText(key) {
      const custody = state.status.sign_in_custody || {};
      return t(key, [['system', custody.system || custody.platform || '']]);
    }

    function storageNotice(parent, message, unlock) {
      const platform = (state.status.sign_in_custody || {}).platform;
      const slug = unlock ? 'unlock-the-keyring-your-journal-uses' : {
        linux: 'mail-sign-ins-on-linux',
        macos: 'mail-sign-ins-on-a-mac',
        windows: 'mail-sign-ins-on-windows',
      }[platform];
      const line = frame.text(doc, 'span', null, message + (slug ? ' ' : ''));
      if (slug) {
        line.appendChild(frame.link(doc, 'ss-inline-link', t(unlock
          ? 'journal.window.sources.email.keyring.help'
          : 'journal.window.sources.email.storage.help'),
        'https://support.solstone.app/kb/' + slug, { target: '_blank', rel: 'noopener noreferrer' }));
      }
      const notice = frame.renderNotice(doc, { tone: 'warn', children: [line] });
      notice.setAttribute('data-storage-notice', 'true');
      parent.appendChild(notice);
    }

    function storageDetails(parent, temporary) {
      const fold = createFold(
        'sign-in-storage',
        t('journal.window.sources.email.storage.details'),
        { 'data-sign-in-storage': 'true' },
      );
      fold.appendChild(frame.text(doc, 'p', 'ss-fold-body', temporary
        ? t('journal.window.sources.email.storage.current')
        : storageText('journal.window.sources.email.storage.file')));
      parent.appendChild(fold);
    }

    // A previously saved key may be temporarily inaccessible. Signing in
    // cannot replace it or silently downgrade the encrypted sign-in.
    function cannotSave(parent) {
      const custody = state.status.sign_in_custody || {};
      if (!custody.unavailable) return false;
      if (custody.keyring_locked) {
        storageNotice(parent, storageText('journal.window.sources.email.storage.unlock'), true);
      } else {
        parent.appendChild(frame.renderNotice(doc, {
          tone: 'warn', text: storageText('journal.window.sources.email.storage.wait'),
        }));
      }
      return true;
    }

    function fileDisclosure(parent) {
      if (signInTier(state.status) === 'memory_only') storageDetails(parent, false);
    }

    // `how this works and how to revoke it` for Sign in with Google. The
    // storage line follows the host's custody tier.
    function renderGoogleTrustFold(parent, snap) {
      const fold = createFold(
        'gmail-trust',
        t('journal.window.sources.email.connect.trust.summary'),
        { 'data-gmail-trust-fold': 'true' },
      );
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
      if (!state.oauthWaiting && !state.gmailUnavailable) {
        if (cannotSave(parent)) return true;
        const custody = state.status.sign_in_custody || {};
        if (signInTier(state.status) === 'memory_only'
            && !(purpose === 'reconnect' && custody.temporary_ended)) {
          storageNotice(parent, storageText(custody.keyring_locked
            ? 'journal.window.sources.email.storage.locked'
            : 'journal.window.sources.email.storage.google'), custody.keyring_locked);
        }
      }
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

    // `how this works and how to revoke it` for Sign in with Microsoft.
    function renderMicrosoftTrustFold(parent, snap) {
      const fold = createFold(
        'microsoft-trust',
        t('journal.window.sources.email.connect.trust.summary'),
        { 'data-microsoft-trust-fold': 'true' },
      );
      const foldBody = frame.el(doc, 'div', 'ss-fold-body');
      const bullets = frame.el(doc, 'ul', 'ss-trust-bullets');
      [
        'journal.window.sources.email.microsoft.fold.scan',
        'journal.window.sources.email.connect.trust.bullet2',
        'journal.window.sources.email.microsoft.fold.index',
        'journal.window.sources.email.microsoft.fold.services',
        'journal.window.sources.email.microsoft.fold.provider',
        microsoftStorageKey(snap),
        'journal.window.sources.email.microsoft.fold.revoke',
      ].filter(Boolean).forEach((k) => bullets.appendChild(frame.text(doc, 'li', null, t(k))));
      if (signInTier(snap) === 'memory_only' && !snap.sign_in_custody.unavailable) {
        bullets.appendChild(frame.text(doc, 'li', null, storageText('journal.window.sources.email.storage.file')));
      }
      foldBody.appendChild(bullets);
      fold.appendChild(foldBody);
      parent.appendChild(fold);
    }

    function beginMicrosoftSignIn(purpose, mode) {
      if (purpose === 'connect' && state.switchMode) {
        askMicrosoftSwitchConfirm(mode);
        return;
      }
      startMicrosoftSignIn(purpose, { mode });
    }

    // Error, sign-in button, browser/short-code waiting box, and direct
    // short-code entry for Sign in with Microsoft.
    function renderMicrosoftSignInAction(parent, purpose, labelKey, primary) {
      const owned = signInOwns('microsoft', purpose);
      if (!state.oauthWaiting && !state.microsoftUnavailable) {
        if (cannotSave(parent)) return true;
        if (purpose !== 'connect') fileDisclosure(parent);
      }
      if (owned && state.oauthError) {
        parent.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.oauthError }));
      }
      const waiting = owned && state.oauthWaiting;
      if (!waiting) {
        const act = frame.el(doc, 'div', 'ss-act-row');
        const busyText = owned && state.oauthCodeStarting
          ? t('journal.window.sources.email.microsoft.code.starting')
          : t('journal.window.sources.email.microsoft.signin.starting');
        const btn = frame.text(
          doc,
          'button',
          primary ? 'ss-btn pri' : 'ss-btn',
          (owned && state.oauthBusy) ? busyText : t(labelKey),
          { type: 'button', 'data-email-action': 'microsoft-' + purpose }
        );
        const blocked = state.oauthBusy || state.oauthWaiting || state.busy || state.microsoftUnavailable;
        if (blocked) {
          btn.disabled = true;
          btn.setAttribute('disabled', 'disabled');
        }
        btn.addEventListener('click', () => { beginMicrosoftSignIn(purpose, 'browser'); });
        act.appendChild(btn);

        if (purpose === 'connect' && state.switchMode && state.status && state.status.account) {
          const keepBtn = frame.text(
            doc,
            'button',
            'ss-btn',
            t('journal.window.sources.email.switch.banner.back', [['account', String(state.status.account)]]),
            { type: 'button', 'data-email-action': 'switch-cancel-inline' }
          );
          keepBtn.addEventListener('click', async () => {
            if (state.oauthAttemptId) {
              if (!await cancelEmailOAuth(false)) return;
            } else cancelEmailOAuth(true);
            state.switchMode = false;
            paint();
            schedulePollIfNeeded();
          });
          act.appendChild(keepBtn);
        }
        parent.appendChild(act);
      }

      renderOAuthWaitingPanel(parent, 'microsoft', purpose);
      return waiting;
    }

    function renderMicrosoftCodeEntryLink(parent, purpose) {
      const row = frame.el(doc, 'div', null);
      const linkBtn = frame.text(
        doc,
        'button',
        'ss-link-btn',
        t('journal.window.sources.email.microsoft.code.entry'),
        { type: 'button', 'data-email-action': 'microsoft-code-' + purpose }
      );
      if (state.oauthBusy || state.oauthWaiting || state.busy || state.microsoftUnavailable) {
        linkBtn.disabled = true;
        linkBtn.setAttribute('disabled', 'disabled');
      }
      linkBtn.addEventListener('click', () => { beginMicrosoftSignIn(purpose, 'device_code'); });
      row.appendChild(linkBtn);
      parent.appendChild(row);
    }

    // `needs attention` for a Microsoft Graph mailbox: Microsoft stopped the
    // sign-in (`microsoft_sign_in_stopped`) or this journal needs a fresh one
    // (`microsoft_sign_in_needed`). No password fallback; `check now` stays hidden.
    function renderMicrosoftRecovery(body, reason) {
      const snap = state.status || {};
      const offered = microsoftSignInOffered(snap);
      const needed = reason === 'microsoft_sign_in_needed';
      let alertKey;
      if (needed) {
        alertKey = microsoftNeededAlertKey(snap);
      } else {
        alertKey = offered
          ? 'journal.window.sources.email.microsoft.stopped.alert'
          : 'journal.window.sources.email.microsoft.stopped.alert.nooffer';
      }
      body.appendChild(frame.renderNotice(doc, { tone: 'warn', text: t(alertKey) }));

      if (offered) {
        if (state.microsoftUnavailable) {
          body.appendChild(frame.renderNotice(doc, {
            tone: 'warn',
            text: t('journal.window.sources.email.microsoft.error.unavailable'),
          }));
        }
        const waiting = renderMicrosoftSignInAction(
          body,
          'reconnect',
          'journal.window.sources.email.microsoft.stopped.signin',
          true
        );
        if (!waiting) {
          body.appendChild(frame.text(doc, 'p', 'ss-act-hint', t('journal.window.sources.email.microsoft.stopped.hint')));
          renderMicrosoftCodeEntryLink(body, 'reconnect');
        }
      }

      if (state.errorMsg) body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      const actions = frame.el(doc, 'div', 'ss-act-row');
      if (offered) {
        const switchBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.email.steady.action.switch'), {
          type: 'button',
          'data-email-action': 'open-switch',
        });
        switchBtn.addEventListener('click', () => {
          enterSwitchMode();
        });
        actions.appendChild(switchBtn);
      }
      const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
        type: 'button',
        'data-email-action': 'disconnect',
      });
      discBtn.addEventListener('click', askDisconnect);
      actions.appendChild(discBtn);
      body.appendChild(actions);
    }

    // `needs attention` for a Gmail API mailbox: Google stopped the sign-in
    // (`gmail_sign_in_stopped`) or this journal needs a fresh one
    // (`gmail_sign_in_needed`). Sign in again when offered, then the app
    // password route, then disconnect.
    function renderGmailRecovery(body, reason) {
      const snap = state.status || {};
      const offered = gmailSignInOffered(snap);
      const needed = reason === 'gmail_sign_in_needed';
      const lost = needed && snap.sign_in_custody && snap.sign_in_custody.temporary_ended;
      let alertKey;
      if (needed) {
        alertKey = lost ? 'journal.window.sources.email.storage.lost' : gmailNeededAlertKey(snap);
      } else {
        alertKey = offered
          ? 'journal.window.sources.email.gmail.stopped.alert'
          : 'journal.window.sources.email.gmail.stopped.alert.nooffer';
      }
      if (lost) {
        storageNotice(body, t(alertKey), snap.sign_in_custody.keyring_locked);
      } else {
        body.appendChild(frame.renderNotice(doc, { tone: 'warn', text: t(alertKey) }));
      }

      if (offered) {
        if (state.gmailUnavailable) {
          body.appendChild(frame.renderNotice(doc, {
            tone: 'warn',
            text: t('journal.window.sources.email.gmail.error.unavailable'),
          }));
        }
        renderGmailSignInAction(
          body,
          'reconnect',
          needed ? 'journal.window.sources.email.gmail.sign.in' : 'journal.window.sources.email.gmail.stopped.signin',
          true
        );
      }

      const band = frame.el(doc, 'section', 'ss-disc-card', { 'data-gmail-password-recovery': 'true' });
      band.appendChild(frame.text(doc, 'h2', null, t(offered
        ? 'journal.window.sources.email.gmail.recover.heading'
        : 'journal.window.sources.email.gmail.recover.heading.nooffer')));
      let introKey;
      if (lost) {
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
      const helpFold = createFold('recover-help', t('journal.window.sources.email.connect.help.summary'));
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
        onInput: (v) => { state.newPasswordInput = v; typed += 1; },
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
      const warning = frame.el(doc, 'div', null, { id: 'gmail-recovery-warning' });
      warning.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.gmail.recover.warning')));
      warning.appendChild(gmailSignoutWarning());
      band.appendChild(warning);
      saveBtn.setAttribute('aria-describedby', 'gmail-recovery-warning');
      saveBtn.addEventListener('click', () => { submitNewPassword({ gmailRecovery: true }); });
      pwActs.appendChild(saveBtn);
      band.appendChild(pwActs);
      body.appendChild(band);

      const actions = frame.el(doc, 'div', 'ss-act-row');
      if (microsoftSignInOffered(snap)) {
        const switchBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.email.steady.action.switch'), {
          type: 'button',
          'data-email-action': 'open-switch',
        });
        switchBtn.addEventListener('click', () => {
          enterSwitchMode();
        });
        actions.appendChild(switchBtn);
      }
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

      const msOffered = microsoftSignInOffered(state.status);
      const isPersonalMicrosoftRedirect = d.kind === 'microsoft_personal' && msOffered && !d.unsupported_reason;
      const isWarn = d.kind === 'forwarder'
        || d.kind === 'unsupported'
        || d.kind === 'microsoft'
        || d.kind === 'microsoft_work'
        || (d.kind === 'microsoft_personal' && !isPersonalMicrosoftRedirect);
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
          chooseProvider('gmail');
        });
        act.appendChild(switchBtn);
        card.appendChild(act);
        parent.appendChild(card);
        return;
      }

      if (isPersonalMicrosoftRedirect) {
        card.appendChild(frame.text(doc, 'h2', null, d.provider_name || t('journal.window.sources.email.provider.microsoft')));
        card.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.discover.microsoft.notice', [
          ['provider', d.provider_name || t('journal.window.sources.email.provider.microsoft')],
        ])));
        const act = frame.el(doc, 'div', 'ss-act-row');
        const switchBtn = frame.text(doc, 'button', 'ss-btn pri', t('journal.window.sources.email.discover.microsoft.switch'), {
          type: 'button',
          'data-email-action': 'switch-to-microsoft',
        });
        switchBtn.addEventListener('click', () => {
          chooseProvider('microsoft');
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

      if (d.kind === 'unsupported' || d.kind === 'microsoft' || d.kind === 'microsoft_work' || d.kind === 'microsoft_personal') {
        card.appendChild(frame.text(doc, 'h2', null, d.provider_name || d.domain));
        const fallbackReason = d.kind === 'unsupported'
          ? ''
          : (d.kind === 'microsoft_work' ? 'microsoft_work_unsupported' : 'microsoft_oauth_required');
        card.appendChild(frame.text(doc, 'p', null, mapUnsupportedReason(d.unsupported_reason || fallbackReason, state.status)));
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
        if (!(state.oauthWaiting && oauthOwned) && !cannotSave(card)) {
          fileDisclosure(card);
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
      const snap = state.status || {};
      const msOffered = microsoftSignInOffered(snap);
      if (state.selectedProvider === 'microsoft' && !msOffered) {
        state.selectedProvider = 'gmail';
      }
      const msMode = msOffered && (state.switchMode || state.selectedProvider === 'microsoft');
      const imapMode = !msMode && state.selectedProvider === 'imap';
      // Sign in with Google sits above a collapsed app-password route; with no
      // offer, the app-password screen stands alone as before.
      const gmailOffered = !imapMode && !msMode && gmailSignInOffered(snap);

      if (state.switchMode && snap.account) {
        const banner = frame.el(doc, 'div', 'ss-switch-banner', { 'data-switch-banner': 'true' });
        banner.appendChild(frame.text(doc, 'span', null, t('journal.window.sources.email.switch.banner', [
          ['account', String(snap.account)],
        ])));
        if (isGmailApiStatus(snap)) banner.appendChild(gmailSignoutWarning());
        const keepBtn = frame.text(
          doc,
          'button',
          'ss-link-btn',
          t('journal.window.sources.email.switch.banner.back', [['account', String(snap.account)]]),
          { type: 'button', 'data-email-action': 'switch-cancel' }
        );
        keepBtn.addEventListener('click', async () => {
          if (state.oauthAttemptId) {
            if (!await cancelEmailOAuth(false)) return;
          } else cancelEmailOAuth(true);
          state.switchMode = false;
          paint();
          schedulePollIfNeeded();
        });
        banner.appendChild(keepBtn);
        body.appendChild(banner);
      }

      // Provider picker: Gmail + optional personal Outlook + IMAP.
      // Hidden during in-place switchMode, which routes directly to the
      // confirmed Outlook switch flow (non-Outlook mailbox changes go through
      // disconnect first).
      if (!state.switchMode) {
      const provGrp = frame.el(doc, 'div', 'ss-field-grp');
      provGrp.appendChild(frame.text(doc, 'span', 'ss-field-lbl', t('journal.window.sources.email.connect.provider.label')));
      const provRow = frame.el(doc, 'div', 'ss-prov-row');

      const providerOptions = [
        {
          id: 'gmail',
          name: t('journal.window.sources.email.provider.gmail'),
          sub: t(gmailSignInOffered(snap)
            ? 'journal.window.sources.email.provider.auth.kind.offer'
            : 'journal.window.sources.email.provider.auth.kind'),
        },
      ];
      if (msOffered) {
        providerOptions.push({
          id: 'microsoft',
          name: t('journal.window.sources.email.provider.microsoft'),
          sub: t('journal.window.sources.email.provider.microsoft.kind'),
        });
      }
      providerOptions.push({
        id: 'imap',
        name: t('journal.window.sources.email.provider.imap'),
        sub: t('journal.window.sources.email.provider.imap.kind'),
      });

      providerOptions.forEach((opt) => {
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
          chooseProvider(opt.id);
        });
        provRow.appendChild(btn);
      });
      provGrp.appendChild(provRow);
      provGrp.appendChild(frame.text(doc, 'p', 'ss-prov-note', t(msOffered
        ? 'journal.window.sources.email.connect.provider.note.microsoft'
        : 'journal.window.sources.email.connect.provider.note')));
      body.appendChild(provGrp);
      }

      if (msMode) {
        if (snap.phase === 'disconnected' && state.reconnectMode && snap.account && !isMicrosoftMailbox(snap)) {
          body.appendChild(frame.renderNotice(doc, {
            tone: '',
            text: t('journal.window.sources.email.microsoft.switch.disconnected.note', [
              ['account', String(snap.account)],
            ]),
          }));
        }
        const msTrust = frame.el(doc, 'section', 'ss-trust-block', { 'data-microsoft-trust': 'true' });
        msTrust.appendChild(frame.text(doc, 'p', 'ss-trust-surface', t('journal.window.sources.email.microsoft.trust.surface')));
        msTrust.appendChild(frame.text(doc, 'p', 'ss-trust-surface', t('journal.window.sources.email.connect.use.surface'), { 'data-email-use': 'true' }));
        renderMicrosoftTrustFold(msTrust, snap);
        body.appendChild(msTrust);
        if (state.microsoftUnavailable) {
          body.appendChild(frame.renderNotice(doc, {
            tone: 'warn',
            text: t('journal.window.sources.email.microsoft.error.unavailable'),
          }));
        }
        const waiting = renderMicrosoftSignInAction(body, 'connect', 'journal.window.sources.email.microsoft.sign.in', true);
        if (!waiting) {
          body.appendChild(frame.text(doc, 'p', 'ss-act-hint', t('journal.window.sources.email.microsoft.reassure')));
          renderMicrosoftCodeEntryLink(body, 'connect');
        }
        return;
      }

      let routeParent = body;
      if (gmailOffered) {
        // Two-tier Trust Claim Disclosure for Sign in with Google
        const googleTrust = frame.el(doc, 'section', 'ss-trust-block', { 'data-gmail-trust': 'true' });
        googleTrust.appendChild(frame.text(doc, 'p', 'ss-trust-surface', t('journal.window.sources.email.gmail.trust.surface')));
        googleTrust.appendChild(frame.text(doc, 'p', 'ss-trust-surface', t('journal.window.sources.email.connect.use.surface'), { 'data-email-use': 'true' }));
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
          body.appendChild(frame.text(doc, 'p', 'ss-act-hint', t('journal.window.sources.email.gmail.reassure')));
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
      // What the journal does with mail, said once per page: under the Google
      // sign-in statement when that route is offered, otherwise here.
      if (!gmailOffered) {
        trust.appendChild(frame.text(doc, 'p', 'ss-trust-surface', t('journal.window.sources.email.connect.use.surface'), { 'data-email-use': 'true' }));
      }
      const trustFold = createFold('connect-trust', t(gmailOffered
        ? 'journal.window.sources.email.gmail.password.fold.summary'
        : 'journal.window.sources.email.connect.trust.summary'));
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
        const googleLink = frame.link(doc, 'ss-inline-link', '', GOOGLE_APP_PASSWORDS_URL, { target: '_blank', rel: 'noopener noreferrer' });
        step1.append(...global.JournalI18n.renderMarkup('journal.window.sources.email.connect.guide.step1.sentence', [], {
          elements: { link: googleLink },
        }));
        steps.appendChild(step1);
        steps.appendChild(frame.text(doc, 'li', null, t('journal.window.sources.email.connect.guide.step2')));
        steps.appendChild(frame.text(doc, 'li', null, t('journal.window.sources.email.connect.guide.step3')));
        guide.appendChild(steps);

        const helpFold = createFold('connect-help', t('journal.window.sources.email.connect.help.summary'));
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
      emailInput.addEventListener('input', async (e) => {
        const previous = state.emailInput.trim();
        const next = e.target ? e.target.value : emailInput.value;
        if (next.trim() === previous) return;
        if (state.oauthAttemptId && !await cancelEmailOAuth(false)) return;
        if (state.oauthBusy) cancelEmailOAuth(true);
        state.emailInput = next;
        if (state.discovery || state.discovering || state.discoveryError || state.passwordInput || state.newPasswordInput
            || state.hostInput || state.usernameInput || state.pendingCertFingerprint
            || state.sentFolderInput || state.aliasesInput || state.portTouched || state.oauthAttemptId) {
          const caret = emailInput.selectionStart;
          clearConnectionFields();
          paint();
          const field = root.querySelector('#email-address');
          if (field) {
            field.focus();
            if (caret != null && field.setSelectionRange) field.setSelectionRange(caret, caret);
          }
        }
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
        state.passwordHost = state.hostInput.trim();
        typed += 1;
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
          stopDiscovery();
          state.hostInput = e.target ? e.target.value : hostInput.value;
          state.pendingCertFingerprint = '';
          // The password field precedes the host. Allow typing a first host,
          // but never carry a password entered or submitted for another one.
          if (state.passwordInput && state.passwordHost && state.passwordHost !== state.hostInput.trim()) {
            const caret = hostInput.selectionStart;
            clearSetupPassword();
            paint();
            const field = root.querySelector('#email-imap-host');
            if (field) {
              field.focus();
              if (caret != null && field.setSelectionRange) field.setSelectionRange(caret, caret);
            }
          }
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
          stopDiscovery();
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
          stopDiscovery();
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
        const advFold = createFold(
          'imap-advanced',
          t('journal.window.sources.email.connect.imap.advanced.summary'),
          { 'data-imap-advanced': 'true' },
          'ss-fold',
          state.promptPrimaryUsername,
        );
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
          stopDiscovery();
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
      const earliest = global.JournalFormat.namedMonth(scan.earliest_month || '\u2014');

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
      const earliest = global.JournalFormat.namedMonth((state.preview && state.preview.earliest_month) || scan.earliest_month || '');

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
          foldId: 'choose-left-out',
          open: state.openFolds.has('choose-left-out'),
          onToggle: (isOpen) => {
            if (isOpen) state.openFolds.add('choose-left-out');
            else state.openFolds.delete('choose-left-out');
          },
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

      const syncingNow = isSyncing(snap);
      if (state.noticeText) {
        body.appendChild(frame.renderNotice(doc, { tone: state.noticeTone || 'ok', text: state.noticeText }));
      }
      if (syncingNow) {
        body.appendChild(frame.renderNotice(doc, { tone: 'ok', text: syncingNoticeText(snap) }));
      }
      if (state.errorMsg) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      }

      // One-time receipt after switching from an app password
      const receiptLatched = Boolean(
        state.gmailSwitchReceiptAccount && state.gmailSwitchReceiptAccount === String(snap.account || '')
      );
      if ((snap.gmail_switch_receipt === true || receiptLatched) && isGmailApiStatus(snap)) {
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
            children: movedCount === null ? [actSpan] : [
              frame.text(doc, 'span', null, t('journal.window.sources.email.runs.receipt.moved', [
                ['quantity', movedCount],
                ['count', frame.formatCount(movedCount)],
              ])),
              actSpan,
            ],
          }));
        }
      }

      const custody = snap.sign_in_custody || {};
      if (custody.plain_file || custody.temporary_active) storageDetails(body, custody.temporary_active);

      // AC 5 facts block
      const acc = snap.accounting || {};
      const scan = snap.scan || {};
      const sync = snap.sync || {};
      const choice = snap.choice || null;
      const lo = acc.left_out || { total: 0 };
      const nowMs = nowFn();

      const facts = [];
      if (isMicrosoftMailbox(snap)) {
        facts.push({
          key: 'connected_with',
          label: t('journal.window.sources.email.steady.fact.connected'),
          value: t('journal.window.sources.email.steady.fact.connected.microsoft'),
          sub: t('journal.window.sources.email.steady.fact.connected.microsoft.sub'),
        });
      } else if (isGmailMailbox(snap) && (isPasswordAuth(snap) || isGmailApiStatus(snap))) {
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
            ? t('journal.window.sources.email.steady.fact.sent.span', [['earliest', global.JournalFormat.namedMonth(scan.earliest_month)]])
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
        const typesStr = global.JournalI18n.list((choice.types || []).map(typeLabel));
        facts.push({
          key: 'choice',
          label: t('journal.window.sources.email.steady.fact.choice'),
          value: choiceRangeLabel(choice.range, choice) + (typesStr ? ' \u00b7 ' + typesStr : ''),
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
      }
      facts.push({
        key: 'last_added',
        label: t('journal.window.sources.email.steady.fact.last.added'),
        value: sync.last_added_at
          ? frame.relativeTime(sync.last_added_at, nowMs, timeZone)
          : t('journal.window.sources.copy.nothing.nothing.added.yet'),
      });
      if (syncingNow) {
        facts.push({
          key: 'last_checked',
          label: t('journal.window.sources.email.steady.fact.last.checked'),
          value: t('journal.window.settings.granola.checking.now'),
        });
      } else if (sync.last_checked_at) {
        facts.push({
          key: 'last_checked',
          label: t('journal.window.sources.email.steady.fact.last.checked'),
          value: frame.relativeTime(sync.last_checked_at, nowMs, timeZone),
        });
      }
      body.appendChild(frame.renderFactsList(doc, facts));

      // Quiet boundary notes
      const imapMode = isImapProvider(snap.provider);
      const msMode = isMicrosoftMailbox(snap);
      const notes = frame.el(doc, 'div', 'ss-boundary-notes');
      notes.appendChild(frame.text(doc, 'span', null, t(msMode
        ? 'journal.window.sources.email.microsoft.steady.boundary1'
        : (imapMode
          ? 'journal.window.sources.email.imap.steady.boundary1'
          : 'journal.window.sources.email.steady.boundary1'))));
      notes.appendChild(frame.text(doc, 'span', null, t('journal.window.sources.email.steady.boundary2')));
      notes.appendChild(frame.text(doc, 'span', null, t('journal.window.sources.email.steady.boundary3')));
      const fold = createFold(
        'steady-boundary',
        t('journal.window.sources.email.steady.boundary.fold.summary'),
        null,
        'ss-boundary-fold',
      );
      fold.appendChild(frame.text(doc, 'p', null, t(imapMode
        ? 'journal.window.sources.email.imap.steady.boundary.fold.body'
        : 'journal.window.sources.email.steady.boundary.fold.body')));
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
        fetchPreview();
        paint();
      });
      actions.appendChild(widenBtn);

      const checkingActive = syncingNow || state.busy === 'check';
      const checkBtn = frame.text(
        doc,
        'button',
        'ss-btn',
        checkingActive
          ? t('journal.window.settings.settings.feedback.checking')
          : t('journal.window.sources.email.steady.action.check'),
        {
          type: 'button',
          'data-email-action': 'check-now',
        }
      );
      if (state.busy || syncingNow) {
        checkBtn.disabled = true;
        checkBtn.setAttribute('disabled', 'disabled');
      }
      if (checkingActive) {
        checkBtn.setAttribute('aria-busy', 'true');
      }
      checkBtn.addEventListener('click', triggerSync);
      actions.appendChild(checkBtn);

      if (!isOAuthStatus(snap) && !isGmailApiStatus(snap) && !isMicrosoftMailbox(snap)) {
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

      if (microsoftSignInOffered(snap)) {
        const switchBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.email.steady.action.switch'), {
          type: 'button',
          'data-email-action': 'open-switch',
        });
        switchBtn.addEventListener('click', () => {
          enterSwitchMode();
        });
        actions.appendChild(switchBtn);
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
          onInput: (v) => { state.newPasswordInput = v; typed += 1; },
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
        card.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.connect.use.surface'), { 'data-email-use': 'true' }));
        renderGoogleTrustFold(card, snap);
        renderGmailSignInAction(card, 'switch', 'journal.window.sources.email.gmail.switch.action', false);
        body.appendChild(card);
      }

      // Collapsed `past syncs` disclosure (per-run Trash, never whole-source delete)
      const runs = Array.isArray(snap.runs) ? snap.runs : [];
      if (runs.length > 0) {
        const fold = createFold(
          'past-syncs',
          t('journal.window.sources.email.runs.summary'),
          { 'data-past-syncs': 'true' },
        );
        const foldBody = frame.el(doc, 'div', 'ss-fold-body');
        runs.forEach((run) => {
          const row = frame.el(doc, 'div', 'ss-batch-row', { 'data-run-id': run.id });
          const datePart = frame.formatShortDate(run.synced_at, timeZone);
          // Older runs only carry the preset. The present connection's
          // confirmation date cannot establish an earlier run's cutoff.
          const rangePart = run.range_label ? choiceRangeLabel(run.range_label, run) : '';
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
      const msMode = isMicrosoftMailbox(snap);
      const oauthMode = isOAuthStatus(snap);
      const reason = snap.attention_reason || (msMode ? 'general' : 'password_rejected');
      const appendSwitchMailboxBtn = (actionsEl) => {
        if (!microsoftSignInOffered(snap)) return;
        const switchBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.email.steady.action.switch'), {
          type: 'button',
          'data-email-action': 'open-switch',
        });
        switchBtn.addEventListener('click', () => {
          enterSwitchMode();
        });
        actionsEl.appendChild(switchBtn);
      };
      if (reason === 'keyring_locked') {
        storageNotice(body, storageText('journal.window.sources.email.keyring.detail'), true);
        if (state.errorMsg) body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
        const disconnect = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
          type: 'button', 'data-email-action': 'disconnect',
        });
        disconnect.addEventListener('click', askDisconnect);
        body.appendChild(disconnect);
        return;
      }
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
          alertKey = 'journal.window.sources.email.oauth.needed.alert';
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
        if (!(state.oauthWaiting && oauthOwned) && !cannotSave(body)) {
          fileDisclosure(body);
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
        appendSwitchMailboxBtn(actions);
        const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
          type: 'button',
          'data-email-action': 'disconnect',
        });
        discBtn.addEventListener('click', askDisconnect);
        actions.appendChild(discBtn);
        body.appendChild(actions);
        return;
      }

      if (reason === 'microsoft_sign_in_stopped' || reason === 'microsoft_sign_in_needed'
          || (msMode && (reason === 'auth_failed' || reason === 'password_rejected' || reason === 'auth_oauth_required' || reason === 'oauth_required'))) {
        renderMicrosoftRecovery(body, reason === 'microsoft_sign_in_needed' ? 'microsoft_sign_in_needed' : 'microsoft_sign_in_stopped');
        return;
      }

      if (reason === 'gmail_sign_in_stopped' || reason === 'gmail_sign_in_needed') {
        renderGmailRecovery(body, reason);
        return;
      }

      const isPassword = !oauthMode && !msMode && (reason === 'password_rejected'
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
          onInput: (v) => { state.newPasswordInput = v; typed += 1; },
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
        appendSwitchMailboxBtn(actions);

        const discBtn = frame.text(doc, 'button', 'ss-btn quiet', t('journal.window.sources.selective.action.disconnect'), {
          type: 'button',
          'data-email-action': 'disconnect',
        });
        discBtn.addEventListener('click', askDisconnect);
        actions.appendChild(discBtn);
        body.appendChild(actions);
        return;
      }

      // Non-password attention (IMAP blocked, web login, OAuth, TLS, storage):
      // distinct recovery notice + honest primary action (no retry theater when retry cannot fix it).
      const syncingNow = isSyncing(snap);
      body.appendChild(frame.renderNotice(doc, {
        tone: 'err',
        text: mapErrorCode(reason, msMode ? 'microsoft' : imapMode),
      }));
      if (syncingNow) {
        body.appendChild(frame.renderNotice(doc, { tone: 'ok', text: syncingNoticeText(snap) }));
      }
      if (state.errorMsg) {
        body.appendChild(frame.renderNotice(doc, { tone: 'err', text: state.errorMsg }));
      }
      const retryCannotFix = reason === 'tls_untrusted_cert'
        || reason === 'auth_oauth_required'
        || reason === 'oauth_required';
      const actions = frame.el(doc, 'div', 'ss-act-row');
      if (!retryCannotFix) {
        const checkingActive = syncingNow || state.busy === 'check';
        const retryBtn = frame.text(
          doc,
          'button',
          'ss-btn pri',
          checkingActive
            ? t('journal.window.settings.settings.feedback.checking')
            : t('journal.window.sources.selective.action.try.again'),
          {
            type: 'button',
            'data-email-action': 'retry-sync',
          }
        );
        if (state.busy || syncingNow) {
          retryBtn.disabled = true;
          retryBtn.setAttribute('disabled', 'disabled');
        }
        if (checkingActive) {
          retryBtn.setAttribute('aria-busy', 'true');
        }
        retryBtn.addEventListener('click', triggerSync);
        actions.appendChild(retryBtn);
      }
      appendSwitchMailboxBtn(actions);

      const discBtn = frame.text(
        doc,
        'button',
        retryCannotFix ? 'ss-btn pri' : 'ss-btn quiet',
        t('journal.window.sources.selective.action.disconnect'),
        {
          type: 'button',
          'data-email-action': 'disconnect',
        },
      );
      discBtn.addEventListener('click', askDisconnect);
      actions.appendChild(discBtn);
      body.appendChild(actions);
    }

    function renderDisconnectedScreen(body) {
      const snap = state.status || {};
      const imapMode = isImapProvider(snap.provider);
      const msMode = isMicrosoftMailbox(snap);
      const msOffered = microsoftSignInOffered(snap);
      const acc = snap.accounting || {};
      const inJournal = Number(acc.in_journal || 0);
      let note;
      if (msMode) {
        note = inJournal > 0
          ? t('journal.window.sources.email.microsoft.disconnected.note', [
            ['quantity', inJournal],
            ['count', frame.formatCount(inJournal)],
          ])
          : t('journal.window.sources.email.microsoft.disconnected.note.none');
      } else {
        note = inJournal > 0
          ? t(imapMode
            ? 'journal.window.sources.email.imap.disconnected.note'
            : 'journal.window.sources.email.disconnected.note', [
            ['quantity', inJournal],
            ['count', frame.formatCount(inJournal)],
          ])
          : t(imapMode
            ? 'journal.window.sources.email.imap.disconnected.note.none'
            : 'journal.window.sources.email.disconnected.note.none');
      }
      body.appendChild(frame.text(doc, 'p', 'ss-detail-lede', note));
      body.appendChild(frame.text(doc, 'p', 'ss-helper-note', t('journal.window.sources.email.disconnected.rescan'), {
        'data-email-rescan-note': 'true',
      }));
      if (msMode) {
        const revokeCard = frame.el(doc, 'section', 'ss-disc-card', { 'data-microsoft-revoke-card': 'true' });
        revokeCard.appendChild(frame.text(doc, 'p', null, t('journal.window.sources.email.microsoft.disconnected.revoke.note')));
        revokeCard.appendChild(frame.link(
          doc,
          'ss-inline-link',
          t('journal.window.sources.email.microsoft.consent.manage.link'),
          MICROSOFT_CONSENT_MANAGE_URL,
          { target: '_blank', rel: 'noopener noreferrer', 'data-microsoft-consent-link': 'true' }
        ));
        body.appendChild(revokeCard);
      }
      const actions = frame.el(doc, 'div', 'ss-act-row');
      const reconnectLabelKey = msMode
        ? (msOffered
          ? 'journal.window.sources.email.microsoft.disconnected.reconnect'
          : 'journal.window.sources.email.imap.disconnected.reconnect')
        : (imapMode
          ? 'journal.window.sources.email.imap.disconnected.reconnect'
          : 'journal.window.sources.email.disconnected.reconnect');
      const reconnectBtn = frame.text(doc, 'button', 'ss-btn pri', t(reconnectLabelKey), {
        type: 'button',
        'data-email-action': 'reconnect',
      });
      reconnectBtn.addEventListener('click', () => {
        clearConnectionFields();
        state.emailInput = snap.account || '';
        if (msMode && msOffered) {
          state.selectedProvider = 'microsoft';
        } else {
          state.selectedProvider = imapMode ? 'imap' : 'gmail';
        }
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
      state.paintDeferred = false;
      closeModal();
      const focusAgain = frame.holdFocus(doc, root);
      draw();
      focusAgain();
    }

    function draw() {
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
      if (state.switchMode && !microsoftSignInOffered(snap)) {
        state.switchMode = false;
      }
      const phase = snap.phase;
      const showConnect = phase === 'not_connected'
        || (phase === 'disconnected' && state.reconnectMode)
        || state.switchMode;

      const shell = frame.renderDetailShell(doc, {
        title: t('journal.window.sources.email.title'),
        subtitle: (showConnect && !state.switchMode) ? '' : accountSubtitle(snap),
        state: (showConnect && !state.switchMode) ? 'ready_to_set_up' : snap.state,
        lede: (showConnect && !state.switchMode) ? t('journal.window.sources.email.connect.lede') : '',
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
      renderSignInAside(shell.body);

      root.appendChild(shell.card);
      acknowledgeVisibleLock();
    }

    // One read, which starts the poll again: a poll reads on return by itself.
    ctx.onReturn(async () => {
      if (state.busy || signIn.out || state.oauthWaiting) return;
      acknowledgeVisibleLock();
      clearPoll();
      await fetchStatus(true);
    });

    fetchStatus(false).catch((error) => {
      if (!ended()) global.logError?.(error, { context: 'sources-email' });
    });

    return {
      dispose() {
        disposed = true;
        clearPoll();
        cancelEmailOAuth(true);
        // A change in doubt keeps hold of the page, and no secret may stay with it.
        state.passwordInput = '';
        state.newPasswordInput = '';
        root.querySelectorAll('#email-app-password, #email-new-password, #email-oauth-callback-url')
          .forEach((field) => { field.value = ''; });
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
