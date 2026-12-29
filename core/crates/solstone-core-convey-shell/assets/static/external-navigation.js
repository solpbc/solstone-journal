// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(() => {
  function getContract() {
    return window.solstoneJournalWebHost || null;
  }

  // The app opens it outside, and this page stays, so nothing is asked about it.
  function giveToHost(url) {
    const open = () => window.location.assign(url);
    if (window.solPlaces) window.solPlaces.handOver(open);
    else open();
  }

  function capableHost() {
    if (window.top !== window) return false;
    const contract = getContract();
    if (!contract || contract.version !== 1) return false;

    const capability = contract.javascriptCapability;
    if (typeof capability === 'string' && capability !== '' && window[capability] === contract.version) {
      return true;
    }

    const product = contract.userAgentProduct;
    if (typeof product === 'string' && product !== '') {
      const ua = typeof navigator !== 'undefined' && typeof navigator.userAgent === 'string'
        ? navigator.userAgent
        : '';
      const tokens = ua.split(' ');
      for (let i = 0; i < tokens.length; i++) {
        if (tokens[i] !== '' && tokens[i] === product) {
          return true;
        }
      }
    }

    return false;
  }

  function allowedUrl(value) {
    if (typeof value !== 'string') return false;
    if (!/^https?:\/\//i.test(value)) return false;

    try {
      const parsed = new URL(value);
      if (parsed.protocol !== 'http:' && parsed.protocol !== 'https:') return false;
      if (parsed.username || parsed.password) return false;
      const currentOrigin = window.location ? window.location.origin : '';
      if (currentOrigin && parsed.origin === currentOrigin) return false;
      return true;
    } catch (_err) {
      return false;
    }
  }

  function reserveBlank() {
    if (capableHost()) {
      return { kind: 'native' };
    }

    let popup;
    try {
      popup = window.open('about:blank', '_blank');
    } catch (_err) {
      return { kind: 'blocked' };
    }

    if (!popup || popup.closed) {
      return { kind: 'blocked' };
    }

    try {
      popup.opener = null;
    } catch (_err) {}

    return { kind: 'popup', popup };
  }

  const PORTAL_BASE_ATTR = 'data-solstone-portal-base-href';
  const SUPPORTED_PORTAL_LANGUAGES = new Set([
    'de',
    'es-419',
    'fr',
    'hi',
    'id',
    'it',
    'ja',
    'ko',
    'mr',
    'my',
    'pt-br',
    'te',
    'th',
    'zh-hans',
  ]);
  const PORTAL_API_FIRST_SEGMENTS = new Set([
    'handoff',
    'spp',
    'reach',
    'stripe',
    'api',
    'internal',
    'admin',
    'push',
  ]);
  let configuredPortalLanguage = null;

  function normalizePortalLanguage(value) {
    if (typeof value !== 'string') return null;
    const trimmed = value.trim().toLowerCase().replace(/_/g, '-');
    return SUPPORTED_PORTAL_LANGUAGES.has(trimmed) ? trimmed : null;
  }

  function isOwnerPortalUrl(value) {
    if (typeof value !== 'string' || !value.startsWith('https://')) return false;
    const rest = value.slice('https://'.length);
    let authorityEnd = rest.length;
    for (const sep of ['/', '?', '#']) {
      const idx = rest.indexOf(sep);
      if (idx !== -1 && idx < authorityEnd) authorityEnd = idx;
    }
    const authority = rest.slice(0, authorityEnd);
    if (!authority || authority.includes('@')) return false;
    const authorityLower = authority.toLowerCase();
    if (authorityLower !== 'services.solstone.app' && authorityLower !== 'services.solstone.app:443') {
      return false;
    }
    const afterAuthority = rest.slice(authorityEnd);
    if (afterAuthority.startsWith('/')) {
      let pathEnd = afterAuthority.length;
      for (const sep of ['?', '#']) {
        const idx = afterAuthority.indexOf(sep);
        if (idx !== -1 && idx < pathEnd) pathEnd = idx;
      }
      const path = afterAuthority.slice(1, pathEnd);
      const slash = path.indexOf('/');
      const firstSegment = (slash === -1 ? path : path.slice(0, slash)).toLowerCase();
      if (PORTAL_API_FIRST_SEGMENTS.has(firstSegment)) return false;
    }
    return true;
  }

  function hasLangQueryParam(query) {
    if (!query) return false;
    for (const part of query.split('&')) {
      if (!part) continue;
      const eq = part.indexOf('=');
      const key = eq === -1 ? part : part.slice(0, eq);
      if (key.toLowerCase() === 'lang') return true;
    }
    return false;
  }

  function portalUrl(value, overrideLanguage) {
    const lang = overrideLanguage === undefined
      ? configuredPortalLanguage
      : normalizePortalLanguage(overrideLanguage);
    if (!lang || !isOwnerPortalUrl(value)) return value;
    const hashIdx = value.indexOf('#');
    const beforeHash = hashIdx === -1 ? value : value.slice(0, hashIdx);
    const fragment = hashIdx === -1 ? '' : value.slice(hashIdx);
    const qIdx = beforeHash.indexOf('?');
    if (qIdx === -1) {
      return `${beforeHash}?lang=${lang}${fragment}`;
    }
    const query = beforeHash.slice(qIdx + 1);
    if (hasLangQueryParam(query)) return value;
    if (query === '' || beforeHash.endsWith('&')) {
      return `${beforeHash}lang=${lang}${fragment}`;
    }
    return `${beforeHash}&lang=${lang}${fragment}`;
  }

  function setPortalHref(anchor, baseUrl) {
    if (!anchor || typeof anchor.setAttribute !== 'function') return;
    const raw = typeof baseUrl === 'string' ? baseUrl : '';
    const getAttr = typeof anchor.getAttribute === 'function'
      ? (name) => anchor.getAttribute(name)
      : () => null;
    if (isOwnerPortalUrl(raw)) {
      if (getAttr(PORTAL_BASE_ATTR) !== raw) {
        anchor.setAttribute(PORTAL_BASE_ATTR, raw);
      }
      const next = portalUrl(raw);
      if (getAttr('href') !== next) {
        anchor.setAttribute('href', next);
      }
    } else {
      if (typeof anchor.removeAttribute === 'function' && getAttr(PORTAL_BASE_ATTR) !== null) {
        anchor.removeAttribute(PORTAL_BASE_ATTR);
      }
      if (getAttr('href') !== raw) {
        anchor.setAttribute('href', raw);
      }
    }
  }

  function rewriteAnchor(anchor) {
    if (!anchor || typeof anchor.getAttribute !== 'function' || typeof anchor.setAttribute !== 'function') {
      return;
    }
    const storedBase = anchor.getAttribute(PORTAL_BASE_ATTR);
    if (storedBase) {
      const next = portalUrl(storedBase);
      if (anchor.getAttribute('href') !== next) {
        anchor.setAttribute('href', next);
      }
      return;
    }
    const current = anchor.getAttribute('href');
    if (!isOwnerPortalUrl(current)) return;
    const next = portalUrl(current);
    if (next !== current) {
      anchor.setAttribute(PORTAL_BASE_ATTR, current);
      anchor.setAttribute('href', next);
    }
  }

  function rewritePortalLinks(root) {
    const scope = root || (typeof document !== 'undefined' ? document : null);
    if (!scope || typeof scope.querySelectorAll !== 'function') return;
    const anchors = scope.querySelectorAll('a');
    if (!anchors || typeof anchors[Symbol.iterator] !== 'function') return;
    for (const anchor of anchors) {
      rewriteAnchor(anchor);
    }
  }

  function setPortalLanguage(language) {
    configuredPortalLanguage = normalizePortalLanguage(language);
    rewritePortalLinks();
    return configuredPortalLanguage;
  }

  function portalLanguage() {
    return configuredPortalLanguage;
  }

  function navigateReserved(reservation, url, method) {
    const resolved = portalUrl(url);
    if (!allowedUrl(resolved)) return false;
    if (!reservation || reservation.kind === 'blocked') return false;

    if (reservation.kind === 'native') {
      giveToHost(resolved);
      return true;
    }

    if (reservation.kind === 'popup') {
      const popup = reservation.popup;
      if (!popup || popup.closed) return false;

      try {
        popup.opener = null;
      } catch (_err) {}

      if (method === 'replace' && popup.location && typeof popup.location.replace === 'function') {
        popup.location.replace(resolved);
      } else if (popup.location && 'href' in popup.location) {
        popup.location.href = resolved;
      } else {
        popup.location = resolved;
      }
      return true;
    }

    return false;
  }

  function openDelayed(url, features = 'noopener') {
    const resolved = portalUrl(url);
    if (!allowedUrl(resolved)) return false;

    if (capableHost()) {
      giveToHost(resolved);
      return true;
    }

    try {
      window.open(resolved, '_blank', features);
      return true;
    } catch (_err) {
      return false;
    }
  }

  if (typeof document !== 'undefined' && typeof document.addEventListener === 'function') {
    document.addEventListener('workspace:mounted', () => {
      rewritePortalLinks();
    });
    document.addEventListener(
      'click',
      (event) => {
        const target = event.target;
        const outsideAnchor = target && typeof target.closest === 'function'
          ? target.closest('a[data-solstone-outside]')
          : null;
        const anyAnchor = outsideAnchor || (target && typeof target.closest === 'function'
          ? target.closest('a[href]')
          : null);
        if (anyAnchor) {
          rewriteAnchor(anyAnchor);
        }
        if (!capableHost()) return;
        if (!outsideAnchor || typeof outsideAnchor.getAttribute !== 'function') return;

        event.preventDefault();
        const rawHref = outsideAnchor.getAttribute('href');
        if (allowedUrl(rawHref)) {
          giveToHost(portalUrl(rawHref));
        }
      },
      true,
    );
  }

  window.solstoneOutside = {
    capableHost,
    allowedUrl,
    reserveBlank,
    navigateReserved,
    openDelayed,
    portalLanguage,
    setPortalLanguage,
    portalUrl,
    setPortalHref,
    rewritePortalLinks,
  };
})();
