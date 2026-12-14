// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// A deliberate open can acknowledge a notice once the page it names is
// showing. The record is the id, the intent, and the target. A later visit
// with nothing stored does not count. An unknown target stays on the detail.
(function (global) {
  const INTENT_KEY = 'solstone:notice-intent';
  const PENDING_KEY = 'solstone:notice-pending';

  function memory() {
    const box = new Map();
    return {
      getItem(key) { return box.has(key) ? box.get(key) : null; },
      setItem(key, value) { box.set(key, String(value)); },
      removeItem(key) { box.delete(key); },
    };
  }

  function storageOf(global) {
    try {
      const store = global.sessionStorage;
      const probe = 'solstone:notice-probe';
      store.setItem(probe, '1');
      store.removeItem(probe);
      return { store, durable: true };
    } catch (_) {
      return { store: memory(), durable: false };
    }
  }

  function readJson(store, key) {
    try {
      const raw = store.getItem(key);
      return raw ? JSON.parse(raw) : null;
    } catch (_) {
      return null;
    }
  }

  function writeJson(store, key, value) {
    if (value == null) {
      store.removeItem(key);
      return;
    }
    store.setItem(key, JSON.stringify(value));
  }

  function hexId(value) {
    return typeof value === 'string' && /^[0-9a-f]{32}$/.test(value);
  }

  function operationId() {
    const bytes = new Uint8Array(16);
    if (global.crypto && typeof global.crypto.getRandomValues === 'function') {
      global.crypto.getRandomValues(bytes);
    } else {
      for (let i = 0; i < bytes.length; i += 1) bytes[i] = Math.floor(Math.random() * 256);
    }
    return Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
  }

  function barePath(path) {
    return String(path || '').replace(/\/$/, '') || '/';
  }

  function highlightTarget(path, query) {
    const params = new URLSearchParams(query);
    const names = Array.from(params.keys());
    if (names.length !== 1 || names[0] !== 'highlight') return null;
    const hex = params.get('highlight');
    if (!hexId(hex)) return null;
    const bare = barePath(path);
    if (bare !== '/app/network' && bare !== '/app/agents') return null;
    return { kind: bare === '/app/network' ? 'network' : 'agents', path: bare, highlight: hex };
  }

  function pageTarget(path) {
    if (path === '/app/backup/') return { kind: 'backup', path: '/app/backup' };
    if (path === '/app/home/') return { kind: 'home', path: '/app/home' };
    if (path === '/app/thinking') return { kind: 'thinking', path: '/app/thinking' };
    if (path === '/app/network') return { kind: 'network', path: '/app/network' };
    if (path === '/app/agents') return { kind: 'agents', path: '/app/agents' };
    return null;
  }

  function queryOf(location) {
    const params = new URLSearchParams(String(location && location.search || '').replace(/^\?/, ''));
    return { params, names: Array.from(params.keys()) };
  }

  function concealed(node) {
    return !node || node.hidden || (node.hasAttribute && node.hasAttribute('hidden'));
  }

  function highlightOccurrence(location) {
    const query = queryOf(location);
    if (query.names.length !== 1 || query.names[0] !== 'highlight') return '';
    const hex = query.params.get('highlight');
    return hexId(hex) ? hex : '';
  }

  function isClosedDetails(node) {
    if (!node || !node.tagName || String(node.tagName).toUpperCase() !== 'DETAILS') return false;
    if (typeof node.open === 'boolean') return !node.open;
    return !(node.hasAttribute && node.hasAttribute('open'));
  }

  function highlightVisible(node) {
    if (!node || concealed(node)) return false;
    if (node.isConnected === false) return false;
    const styleOf = typeof global.getComputedStyle === 'function' ? global.getComputedStyle : null;
    let at = node;
    while (at) {
      if (concealed(at)) return false;
      if (classList(at).has('hidden')) return false;
      if (at !== node && isClosedDetails(at)) return false;
      if (at.getAttribute && at.getAttribute('data-read-state') === 'unavailable') return false;
      if (styleOf && at.nodeType === 1) {
        try {
          const style = styleOf(at);
          if (style && (style.display === 'none' || style.visibility === 'hidden' || style.visibility === 'collapse')) {
            return false;
          }
        } catch (_) {}
      }
      at = at.parentElement || null;
    }
    if (typeof node.getClientRects === 'function') {
      try {
        if (node.getClientRects().length === 0) return false;
      } catch (_) {}
    }
    if (typeof node.checkVisibility === 'function') {
      try {
        if (!node.checkVisibility()) return false;
      } catch (_) {}
    }
    return true;
  }

  function parseTarget(target) {
    if (typeof target !== 'string' || target.includes('://') || target.startsWith('//')) return null;
    const hashAt = target.indexOf('#');
    const beforeHash = hashAt === -1 ? target : target.slice(0, hashAt);
    const hash = hashAt === -1 ? '' : target.slice(hashAt + 1);
    const queryAt = beforeHash.indexOf('?');
    const path = queryAt === -1 ? beforeHash : beforeHash.slice(0, queryAt);
    const query = queryAt === -1 ? '' : beforeHash.slice(queryAt + 1);
    if (queryAt !== -1) {
      if (hash || !query) return null;
      return highlightTarget(path, query);
    }
    const week = path.match(/^\/app\/home\/week\/(\d{8})\/?$/);
    if (week && !hash) return { kind: 'week', day: week[1], path: '/app/home/week/' + week[1] };
    if ((path === '/app/settings' || path === '/app/settings/') && hash === 'storage') {
      return { kind: 'storage', path: '/app/settings', hash: 'storage' };
    }
    if ((path === '/app/health' || path === '/app/health/') && hash === 'registeredClientsCard') {
      return { kind: 'health', path: '/app/health', hash: 'registeredClientsCard' };
    }
    if (hash) return null;
    return pageTarget(path);
  }

  function pathOf(location) {
    return String(location.pathname || '').replace(/\/$/, '') || '/';
  }

  function hashOf(location) {
    return String(location.hash || '').replace(/^#/, '');
  }

  function onTarget(location, parsed) {
    if (!parsed) return false;
    const path = pathOf(location);
    if (parsed.kind === 'week') return path === parsed.path;
    if (parsed.kind === 'storage') return path === '/app/settings' && hashOf(location) === 'storage';
    if (parsed.kind === 'health') return path === '/app/health' && hashOf(location) === 'registeredClientsCard';
    if (parsed.kind === 'backup' || parsed.kind === 'home' || parsed.kind === 'thinking') {
      return path === parsed.path && queryOf(location).names.length === 0;
    }
    if (parsed.kind === 'network' || parsed.kind === 'agents') {
      if (path !== parsed.path) return false;
      const query = queryOf(location);
      if (!parsed.highlight) return query.names.length === 0;
      return query.names.length === 1 && query.names[0] === 'highlight' && query.params.get('highlight') === parsed.highlight;
    }
    return false;
  }

  function classList(node) {
    if (!node) return [];
    if (node.classList && typeof node.classList.contains === 'function') {
      return {
        has: (name) => node.classList.contains(name),
      };
    }
    const names = String(node.className || '').split(/\s+/);
    return { has: (name) => names.includes(name) };
  }

  function ready(document, parsed) {
    if (!parsed || !document) return false;
    if (parsed.kind === 'week') {
      if (document.querySelector('.surface-state--error')) return false;
      const node = document.querySelector('.week-dashboard[data-week-day]');
      return Boolean(node && node.getAttribute('data-week-day') === parsed.day);
    }
    if (parsed.kind === 'storage') {
      const section = document.getElementById('section-storage');
      return Boolean(section && classList(section).has('active'));
    }
    if (parsed.kind === 'health') {
      const card = document.getElementById('registeredClientsCard');
      if (!card || classList(card).has('hidden')) return false;
      if (card.querySelector('[data-read-state="unavailable"]')) return false;
      return true;
    }
    if (parsed.kind === 'backup') {
      const root = document.querySelector('[data-backup-root]');
      const loading = root && root.querySelector('[data-backup-loading]');
      if (!root || !loading || root.querySelector('.surface-state--error')) return false;
      return concealed(loading);
    }
    if (parsed.kind === 'thinking') {
      const app = document.getElementById('thinkingApp');
      if (concealed(app) || app.querySelector('.surface-state--error')) return false;
      return true;
    }
    if (parsed.kind === 'home') {
      const banner = document.getElementById('security-banner');
      if (banner && !concealed(banner) && !banner.querySelector('.surface-state--error') && banner.querySelector('p')) {
        return true;
      }
      const surface = document.querySelector('[data-pulse-surface]');
      const vitals = document.getElementById('pulse-vitals');
      if (!surface || surface.querySelector('.surface-state--error') || surface.querySelector('[data-role="loading-status"]')) {
        return false;
      }
      return Boolean(vitals && !concealed(vitals) && !vitals.querySelector('.surface-state--error'));
    }
    if ((parsed.kind === 'network' || parsed.kind === 'agents') && !parsed.highlight) {
      if (parsed.kind === 'network') {
        const content = document.getElementById('link-dashboard-content');
        if (concealed(content) || content.querySelector('.surface-state--error')) return false;
        return true;
      }
      const view = document.getElementById('agents-view');
      if (!view || !view.querySelector('h1') || view.querySelector('.surface-state--error')) return false;
      const failed = view.querySelector('span.error.notice');
      const drawn = view.querySelector('.brandlock')
        || view.querySelector('.lanes')
        || view.querySelector('.card')
        || view.querySelector('a.back');
      if (failed && !drawn) return false;
      return true;
    }
    if (parsed.kind === 'network' || parsed.kind === 'agents') {
      if (document.querySelector('.surface-state--error')) return false;
      if (parsed.kind === 'agents') {
        if (document.querySelector('[data-agent-state-unreadable]')) return false;
        const view = typeof document.getElementById === 'function' ? document.getElementById('agents-view') : null;
        if (view) {
          const failed = view.querySelector('span.error.notice');
          const drawn = view.querySelector('.brandlock')
            || view.querySelector('.lanes')
            || view.querySelector('.card')
            || view.querySelector('a.back');
          if (failed && !drawn) return false;
        }
      }
      const nodes = Array.from(document.querySelectorAll('[data-notice-highlight]')).filter((node) => {
        return node.getAttribute('data-notice-highlight') === parsed.highlight;
      });
      if (nodes.length !== 1) return false;
      return highlightVisible(nodes[0]);
    }
    return false;
  }

  async function postNoticeWrite(env) {
    const operation_id = env.operationId || operationId();
    const body = {
      protocol_version: 1,
      generation: env.generation,
      operation_id,
      revision: env.revision,
      attention_revision: env.attention_revision,
    };
    if (env.op === 'read') body.read = env.read;
    const path = '/api/notifications/' + env.id + (env.op === 'delete' ? '' : '/' + env.op);
    const method = env.op === 'delete' ? 'DELETE' : 'POST';
    try {
      const response = await env.fetch(path, {
        method,
        headers: { 'content-type': 'application/json' },
        body: JSON.stringify(body),
      });
      let payload = null;
      try {
        payload = await response.json();
      } catch (_) {
        payload = null;
      }
      return { status: response.status, body: payload, request: body, uncertain: false };
    } catch (_) {
      return { status: 0, body: null, request: body, uncertain: true };
    }
  }

  function covered(document) {
    const root = document.documentElement;
    if (root && root.hasAttribute && root.hasAttribute('data-dashboard-covered')) return true;
    const lock = global.solDashboardLock;
    return Boolean(lock && lock.covered === true);
  }

  function embeddedHost(scope) {
    const root = scope || global;
    const contract = root.solstoneAuthContract;
    if (contract && contract.version === 2 && typeof contract.capability === 'string' && typeof root[contract.capability] !== 'undefined') {
      return true;
    }
    return Boolean(root.solstoneOutside && typeof root.solstoneOutside.capableHost === 'function' && root.solstoneOutside.capableHost());
  }

  function viewAllowed(document, host, scope) {
    if (!document || document.hidden) return false;
    if (covered(document)) return false;
    if (embeddedHost(scope)) return Boolean(host && host.visible === true);
    if (host && (host.visible === undefined || host.visible === null || host.visible === false)) return false;
    return true;
  }

  function create(env) {
    const bag = env.storage || storageOf(env.global || global);
    const store = bag.store || bag;
    const fetchImpl = env.fetch;
    let posting = false;
    let heldReady = false;

    function intent() {
      const row = readJson(store, INTENT_KEY);
      if (!row || !hexId(row.id) || !hexId(row.intent) || !parseTarget(row.target)) return null;
      return row;
    }

    function setIntent(row) {
      if (!row) {
        writeJson(store, INTENT_KEY, null);
        return;
      }
      const operation = hexId(row.operation_id) ? row.operation_id : (hexId(row.intent) ? row.intent : operationId());
      writeJson(store, INTENT_KEY, {
        id: row.id,
        intent: row.intent,
        target: row.target,
        operation_id: operation,
        generation: row.generation,
        revision: row.revision,
        attention_revision: row.attention_revision,
      });
    }

    function pending() {
      return readJson(store, PENDING_KEY);
    }

    function setPending(row) {
      writeJson(store, PENDING_KEY, row);
    }

    async function postView(row, opts) {
      const clearIntent = !opts || opts.clearIntent !== false;
      const body = {
        protocol_version: 1,
        generation: row.generation,
        operation_id: row.operation_id,
        revision: row.revision,
        attention_revision: row.attention_revision,
      };
      let response;
      try {
        response = await fetchImpl('/api/notifications/' + row.id + '/view', {
          method: 'POST',
          headers: { 'content-type': 'application/json' },
          body: JSON.stringify(body),
        });
      } catch (_) {
        setPending({ ...body, id: row.id, op: 'view' });
        return { kept: true };
      }
      if (!response || typeof response.json !== 'function') {
        setPending({ ...body, id: row.id, op: 'view' });
        return { kept: true };
      }
      let payload = null;
      try {
        payload = await response.json();
      } catch (_) {
        if (response.status !== 409 && response.status !== 404) {
          setPending({ ...body, id: row.id, op: 'view' });
          return { kept: true };
        }
      }
      if (response.status === 200) {
        setPending(null);
        if (clearIntent) setIntent(null);
        return { kept: false, body: payload };
      }
      if (response.status === 409 || response.status === 404) {
        setPending(null);
        if (clearIntent) setIntent(null);
        return { kept: false, status: response.status, body: payload };
      }
      setPending({ ...body, id: row.id, op: 'view' });
      return { kept: true, status: response.status, body: payload };
    }

    function onNotificationsPage(location) {
      const pathname = location && location.pathname ? String(location.pathname) : '';
      return pathname === '/app/notifications' || pathname.startsWith('/app/notifications/');
    }

    async function scan() {
      const row = intent();
      if (!row || posting) return { posted: false };
      const parsed = parseTarget(row.target);
      const location = env.location;
      if (onNotificationsPage(location)) {
        heldReady = false;
        return { posted: false };
      }
      if (!onTarget(location, parsed)) {
        setIntent(null);
        heldReady = false;
        return { posted: false, cleared: true };
      }
      if (!ready(env.document, parsed)) {
        heldReady = false;
        return { posted: false, waiting: true };
      }
      const root = env.global || global;
      const guard = root.__solstoneNoticeHost || null;
      if (!viewAllowed(env.document, guard, root)) {
        // No publication yet is not a held view. Hidden, covered, and an
        // explicit false still hold, including before the host object exists.
        const onlyUnpublished = embeddedHost(root) && !guard && env.document && !env.document.hidden && !covered(env.document);
        if (!onlyUnpublished) heldReady = true;
        return { posted: false, waiting: true };
      }
      if (heldReady) return { posted: false, waiting: true };
      const held = pending();
      const postRow = held && held.id === row.id && held.op === 'view'
        ? {
          ...row,
          operation_id: held.operation_id,
          generation: held.generation,
          revision: held.revision,
          attention_revision: held.attention_revision,
        }
        : row;
      posting = true;
      try {
        const result = await postView(postRow);
        return { posted: !result.kept, kept: result.kept, status: result.status, body: result.body };
      } finally {
        posting = false;
      }
    }

    return {
      intent,
      setIntent,
      pending,
      setPending,
      scan,
      postView,
      durable: bag.durable !== false,
    };
  }

  function registeredLabel(value) {
    const date = new Date(value);
    if (!value || Number.isNaN(date.getTime())) return String(value || '');
    return new Intl.DateTimeFormat(undefined, { dateStyle: 'medium', timeStyle: 'short' }).format(date);
  }

  function renderDevices(container, payload) {
    container.textContent = '';
    if (!payload || !Array.isArray(payload.items) || typeof payload.total !== 'number' || !('cursor' in payload)) {
      const fail = container.ownerDocument.createElement('p');
      fail.setAttribute('data-notice-devices', 'failed');
      fail.textContent = text('journal.window.notifications.devices.failed');
      container.appendChild(fail);
      return 'failed';
    }
    if (!payload.items.length) {
      const empty = container.ownerDocument.createElement('p');
      empty.setAttribute('data-notice-devices', 'empty');
      empty.textContent = text('journal.window.notifications.devices.empty');
      container.appendChild(empty);
      return 'empty';
    }
    const list = container.ownerDocument.createElement('ul');
    payload.items.forEach((item) => {
      const row = container.ownerDocument.createElement('li');
      row.textContent = String(item.platform || '') + ' ' + registeredLabel(item.registered_at);
      list.appendChild(row);
    });
    const note = container.ownerDocument.createElement('p');
    note.textContent = text('journal.window.notifications.registration');
    container.appendChild(list);
    container.appendChild(note);
    return 'ok';
  }

  function pairedHandle(value) {
    return typeof value === 'string' && /^[0-9a-f]{32}$/.test(value) ? value : '';
  }

  function renderPaired(container, payload) {
    container.textContent = '';
    const doc = container.ownerDocument;
    if (!payload || !Array.isArray(payload.items)) {
      const fail = doc.createElement('p');
      fail.setAttribute('data-notice-devices', 'failed');
      fail.textContent = text('journal.window.notifications.settings.devices.failed');
      container.appendChild(fail);
      return 'failed';
    }
    const lede = doc.createElement('p');
    lede.textContent = text('journal.window.notifications.settings.devices.lede');
    container.appendChild(lede);
    if (!payload.items.length) {
      const empty = doc.createElement('p');
      empty.setAttribute('data-notice-devices', 'empty');
      empty.textContent = text('journal.window.notifications.settings.devices.empty');
      container.appendChild(empty);
      return 'empty';
    }
    const list = doc.createElement('ul');
    payload.items.forEach((item) => {
      const row = doc.createElement('li');
      const name = doc.createElement('p');
      name.textContent = item && typeof item.label === 'string' ? item.label : '';
      row.appendChild(name);
      if (item && item.this_device === true) {
        const mark = doc.createElement('p');
        mark.setAttribute('data-notice-this-device', 'true');
        mark.textContent = text('journal.window.notifications.settings.devices.this');
        row.appendChild(mark);
      }
      const when = doc.createElement('p');
      when.textContent = text('journal.window.notifications.settings.devices.registered', [
        ['time', registeredLabel(item && item.registered_at)],
      ]);
      row.appendChild(when);
      const handle = item ? pairedHandle(item.handle) : '';
      const paused = item ? item.paused : null;
      if (handle && typeof paused === 'boolean') {
        if (paused) {
          const state = doc.createElement('p');
          state.textContent = text('journal.window.notifications.settings.devices.paused');
          const note = doc.createElement('p');
          note.textContent = text('journal.window.notifications.settings.devices.paused.note');
          row.appendChild(state);
          row.appendChild(note);
        }
        const button = doc.createElement('button');
        button.setAttribute('type', 'button');
        button.className = 'btn-secondary';
        button.setAttribute('data-notice-pause', handle);
        button.setAttribute('data-notice-paused', paused ? 'true' : 'false');
        button.textContent = text(paused
          ? 'journal.window.notifications.settings.devices.resume'
          : 'journal.window.notifications.settings.devices.pause');
        row.appendChild(button);
      } else {
        const ambiguous = doc.createElement('p');
        ambiguous.setAttribute('data-notice-ambiguous', 'true');
        ambiguous.textContent = text('journal.window.notifications.settings.devices.ambiguous');
        const note = doc.createElement('p');
        note.textContent = text('journal.window.notifications.settings.devices.ambiguous.note');
        row.appendChild(ambiguous);
        row.appendChild(note);
      }
      list.appendChild(row);
    });
    container.appendChild(list);
    const unpair = doc.createElement('p');
    unpair.textContent = text('journal.window.notifications.settings.devices.unpair');
    const link = doc.createElement('a');
    link.setAttribute('href', '/app/network');
    link.textContent = text('journal.window.notifications.settings.devices.network');
    container.appendChild(unpair);
    container.appendChild(link);
    return 'ok';
  }

  function bindNotices(env) {
    const doc = env.document;
    const fetchImpl = env.fetch;
    function mode() {
      if (typeof env.embedded === 'function' && env.embedded()) return 'skip';
      const perm = typeof env.permission === 'function' ? env.permission() : 'absent';
      if (perm == null || perm === '' || perm === 'absent') return 'skip';
      if (perm === 'granted' || perm === 'denied') return perm;
      return 'default';
    }
    function browserCopy(current) {
      const node = doc.getElementById('notice-browser-copy');
      if (!node) return;
      let id = 'journal.window.notifications.settings.browser.default';
      if (typeof env.embedded === 'function' && env.embedded()) id = 'journal.window.notifications.settings.browser.embedded';
      else if (current === 'skip') id = 'journal.window.notifications.settings.browser.unsupported';
      else if (current === 'denied') id = 'journal.window.notifications.settings.browser.denied';
      else if (current === 'granted') id = 'journal.window.notifications.settings.browser.granted';
      node.textContent = text(id);
    }
    function label() {
      const button = doc.getElementById('notice-permission');
      const testButton = doc.getElementById('notice-test');
      const current = mode();
      browserCopy(current);
      if (testButton) {
        testButton.hidden = current !== 'granted';
        testButton.textContent = text('journal.window.notifications.settings.browser.test');
      }
      if (!button) return;
      if (current === 'skip') {
        button.hidden = true;
        return;
      }
      button.hidden = false;
      const status = current !== 'default';
      button.disabled = status;
      if (status) button.setAttribute('aria-disabled', 'true');
      else button.removeAttribute('aria-disabled');
      const id = current === 'granted'
        ? 'journal.window.notifications.permission.allowed'
        : current === 'denied'
          ? 'journal.window.notifications.permission.blocked'
          : 'journal.window.notifications.settings.browser.turn.on';
      button.textContent = text(id);
    }
    function testResult(id) {
      const node = doc.getElementById('notice-test-result');
      if (!node) return;
      node.hidden = false;
      node.textContent = text(id);
    }
    let testBusy = false;
    async function sendTest() {
      if (testBusy || mode() !== 'granted') return;
      const testButton = doc.getElementById('notice-test');
      if (!testButton || typeof fetchImpl !== 'function') return;
      testBusy = true;
      testButton.disabled = true;
      try {
        const response = await fetchImpl('/api/notifications/test', {
          method: 'POST',
          headers: { 'content-type': 'application/json', accept: 'application/json' },
          body: JSON.stringify({ delivery: 'local' }),
        });
        let payload = null;
        try {
          payload = response && typeof response.json === 'function' ? await response.json() : null;
        } catch (_) {
          payload = null;
        }
        const id = payload && payload.id;
        const confirmed = Boolean(response && response.status === 200 && payload
          && payload.v === 1 && payload.requested === true && hexId(id));
        if (!confirmed) {
          testResult('journal.window.notifications.settings.browser.test.failed');
          return;
        }
        testResult('journal.window.notifications.settings.browser.test.saved');
        if (typeof env.presentTest === 'function') {
          try { await env.presentTest({ id }); } catch (_) {}
        }
      } catch (_) {
        testResult('journal.window.notifications.settings.browser.test.failed');
      } finally {
        testBusy = false;
        if (testButton) testButton.disabled = false;
      }
    }
    let busyHandle = '';
    let loadTicket = 0;
    function setPauseButtonsBusy(activeHandle) {
      const root = doc.getElementById('notice-devices');
      if (!root || typeof root.querySelectorAll !== 'function') return;
      root.querySelectorAll('[data-notice-pause]').forEach((node) => {
        if (activeHandle) {
          node.setAttribute('aria-disabled', 'true');
          if (node.getAttribute('data-notice-pause') === activeHandle) {
            node.setAttribute('aria-busy', 'true');
          } else {
            node.removeAttribute('aria-busy');
          }
        } else {
          node.removeAttribute('aria-disabled');
          node.removeAttribute('aria-busy');
        }
      });
    }
    async function postPause(handle, paused) {
      const clean = pairedHandle(handle);
      if (busyHandle || !clean || typeof paused !== 'boolean') return;
      if (typeof fetchImpl !== 'function') return;
      let confirmed = false;
      try {
        busyHandle = clean;
        setPauseButtonsBusy(busyHandle);
        try {
          const response = await fetchImpl('/api/push/paired-alerts', {
            method: 'POST',
            headers: { 'content-type': 'application/json', accept: 'application/json' },
            body: JSON.stringify({ handle: clean, paused }),
          });
          confirmed = response && response.status === 200;
        } catch (_) {
          // A lost reply can follow a successful write. Read back without resending.
        }
        const mine = await load();
        const root = doc.getElementById('notice-devices');
        if (!confirmed && mine === loadTicket && root && root.querySelector('li')) {
          const feedback = doc.createElement('p');
          feedback.setAttribute('role', 'status');
          feedback.textContent = text('journal.window.settings.settings.feedback.couldn.t.confirm.the.change.the');
          root.appendChild(feedback);
        }
      } finally {
        busyHandle = '';
        setPauseButtonsBusy('');
      }
    }
    async function load() {
      label();
      const root = doc.getElementById('notice-devices');
      const retry = doc.getElementById('notice-devices-retry');
      const mine = ++loadTicket;
      if (!root || typeof fetchImpl !== 'function') return mine;
      try {
        const response = await fetchImpl('/api/push/paired-alerts', { headers: { accept: 'application/json' } });
        if (mine !== loadTicket) return mine;
        if (response && response.status === 404) {
          const status = await fetchImpl('/api/push/status', { headers: { accept: 'application/json' } });
          if (mine !== loadTicket) return mine;
          if (!status || status.ok !== true) throw new Error('status');
          const statusBody = await status.json();
          if (mine !== loadTicket) return mine;
          const state = renderDevices(root, statusBody);
          if (retry) retry.hidden = state === 'ok';
          return mine;
        }
        if (!response || response.ok !== true) throw new Error('paired');
        const pairedBody = await response.json();
        if (mine !== loadTicket) return mine;
        const active = doc.activeElement;
        const restoreHandle = active && active.getAttribute && typeof root.contains === 'function' && root.contains(active)
          ? pairedHandle(active.getAttribute('data-notice-pause'))
          : '';
        const state = renderPaired(root, pairedBody);
        if (busyHandle) setPauseButtonsBusy(busyHandle);
        if (restoreHandle && typeof root.querySelector === 'function') {
          const next = root.querySelector('[data-notice-pause="' + restoreHandle + '"]');
          if (next && typeof next.focus === 'function') next.focus();
        }
        if (retry) retry.hidden = state === 'ok';
      } catch (_) {
        if (mine !== loadTicket) return mine;
        root.textContent = '';
        const fail = root.ownerDocument.createElement('p');
        fail.setAttribute('data-notice-devices', 'failed');
        fail.textContent = text('journal.window.notifications.settings.devices.failed');
        root.appendChild(fail);
        if (retry) retry.hidden = false;
      }
      return mine;
    }
    const button = doc.getElementById('notice-permission');
    if (button && button.addEventListener) {
      button.addEventListener('click', async () => {
        if (mode() !== 'default') return;
        if (typeof env.requestPermission === 'function') await env.requestPermission();
        label();
      });
    }
    const testButton = doc.getElementById('notice-test');
    if (testButton && testButton.addEventListener) {
      testButton.addEventListener('click', () => { sendTest(); });
    }
    const retry = doc.getElementById('notice-devices-retry');
    if (retry && retry.addEventListener) retry.addEventListener('click', () => { load(); });
    const devices = doc.getElementById('notice-devices');
    if (devices && devices.addEventListener) {
      devices.addEventListener('click', (event) => {
        let at = event && event.target;
        let button = null;
        while (at && at !== devices) {
          if (at.getAttribute && at.getAttribute('data-notice-pause')) {
            button = at;
            break;
          }
          at = at.parentElement || null;
        }
        if (!button || button.disabled || button.getAttribute('aria-disabled') === 'true') return;
        postPause(button.getAttribute('data-notice-pause'), button.getAttribute('data-notice-paused') !== 'true');
      });
    }
    return { load, label };
  }

  function doorText(id, args, fallback) {
    if (global.JournalI18n && typeof global.JournalI18n.render === 'function') {
      try {
        return global.JournalI18n.render(id, args || []);
      } catch (error) {
        if (!String(error && error.message || '').includes('Unknown message')) throw error;
      }
    }
    return fallback;
  }

  function bindStatusDoor(env) {
    const doc = env.document;
    const pane = doc.getElementById('status-pane');
    const slot = doc.getElementById('notice-history-count');
    const fetchImpl = env.fetch;
    if (!pane || !slot || typeof fetchImpl !== 'function') return { sync() {} };
    let shown = false;
    let ticket = 0;
    function paint(value) {
      slot.textContent = value || '';
    }
    async function load() {
      const mine = ++ticket;
      try {
        const response = await fetchImpl('/api/notifications?limit=1', { method: 'GET' });
        const body = response && typeof response.json === 'function' ? await response.json() : null;
        if (mine !== ticket) return;
        if (!body || typeof body.unread_total !== 'number') {
          paint(doorText('journal.window.notifications.door.unknown', [], 'recent notifications'));
          return;
        }
        if (body.unread_total === 0) {
          paint(doorText('journal.window.notifications.door.zero', [], 'all caught up'));
          return;
        }
        paint(doorText(
          'journal.window.notifications.door.count',
          [['count', body.unread_total]],
          String(body.unread_total) + ' unread in your journal',
        ));
      } catch (_) {
        if (mine !== ticket) return;
        paint(doorText('journal.window.notifications.door.unknown', [], 'recent notifications'));
      }
    }
    function sync() {
      const visible = !pane.hidden && !(pane.hasAttribute && pane.hasAttribute('hidden'));
      if (!visible) {
        shown = false;
        return;
      }
      if (shown) return;
      shown = true;
      load();
    }
    if (typeof global.MutationObserver === 'function') {
      try {
        const observer = new global.MutationObserver(sync);
        observer.observe(pane, { attributes: true, attributeFilter: ['hidden'] });
      } catch (_) {}
    }
    sync();
    return { sync };
  }

  const NATIVE_FOCUSABLE = new Set(['BUTTON', 'A', 'INPUT', 'SELECT', 'TEXTAREA']);

  function clearHighlightScope(scope) {
    if (!scope || typeof scope.querySelectorAll !== 'function') return;
    scope.querySelectorAll('.access-notice').forEach((el) => {
      if (el.classList && typeof el.classList.remove === 'function') el.classList.remove('access-notice');
    });
    scope.querySelectorAll('[data-notice-highlight]').forEach((el) => {
      if (typeof el.removeAttribute === 'function') el.removeAttribute('data-notice-highlight');
    });
    scope.querySelectorAll('[data-notice-tabindex]').forEach((el) => {
      if (typeof el.removeAttribute === 'function') {
        el.removeAttribute('tabindex');
        el.removeAttribute('data-notice-tabindex');
      }
    });
    scope.querySelectorAll('.access-notice-banner').forEach((el) => {
      if (typeof el.remove === 'function') el.remove();
      else if (el.parentElement && typeof el.parentElement.removeChild === 'function') {
        el.parentElement.removeChild(el);
      }
    });
  }

  function accessSentence(code) {
    if (code !== 'removed' && code !== 'still') return '';
    const id = code === 'removed'
      ? 'journal.window.access.notice.removed.body'
      : 'journal.window.access.notice.still.body';
    if (global.JournalI18n && typeof global.JournalI18n.render === 'function') {
      try {
        const rendered = String(global.JournalI18n.render(id) || '').trim();
        if (rendered && rendered !== id) return rendered;
      } catch (_) {}
    }
    return '';
  }

  function applyAccessHighlight(root, payload, options) {
    const opts = options || {};
    const bannerHost = opts.bannerContainer || null;
    clearHighlightScope(root);
    if (bannerHost && bannerHost !== root) {
      clearHighlightScope(bannerHost);
      bannerHost.hidden = true;
      if (typeof bannerHost.setAttribute === 'function') bannerHost.setAttribute('hidden', '');
    }
    const empty = { kind: 'none', node: null, acknowledged: false, revealed: false };
    if (!root || typeof root.querySelectorAll !== 'function' || opts.ready === false) return empty;
    if (!payload || typeof payload !== 'object') return empty;
    const occ = hexId(opts.occurrence) ? opts.occurrence : '';
    const card = typeof payload.card === 'string' ? payload.card : '';
    if (card) {
      const selector = opts.cardSelector;
      const attr = opts.attr;
      if (!selector || !attr) return empty;
      const match = Array.from(root.querySelectorAll(selector)).find((el) => el.getAttribute(attr) === card);
      if (!match) return empty;
      if (opts.revealDetails === true) {
        let at = match.parentElement || null;
        while (at) {
          if (isClosedDetails(at)) {
            at.open = true;
            if (typeof at.setAttribute === 'function') at.setAttribute('open', '');
          }
          at = at.parentElement || null;
        }
      }
      if (!highlightVisible(match)) {
        return { kind: 'card', node: match, acknowledged: false, revealed: false };
      }
      match.classList.add('access-notice');
      if (occ && typeof match.setAttribute === 'function') {
        match.setAttribute('data-notice-highlight', occ);
      }
      return { kind: 'card', node: match, acknowledged: Boolean(occ), revealed: true };
    }
    const code = payload.banner;
    if (code !== 'removed' && code !== 'still' && code !== 'quiet') return empty;
    const confirmed = code === 'removed' || code === 'still';
    const sentence = confirmed ? accessSentence(code) : '';
    if (confirmed && !sentence) return empty;
    const label = typeof payload.label === 'string' ? payload.label.trim() : '';
    const content = confirmed ? (label ? `${label}: ${sentence}` : sentence) : label;
    if (!content) {
      return { kind: confirmed ? 'none' : 'quiet', node: null, acknowledged: false, revealed: false };
    }
    const host = bannerHost || root;
    const doc = host.ownerDocument || root.ownerDocument || global.document;
    if (!doc || typeof doc.createElement !== 'function') return empty;
    const banner = doc.createElement('p');
    banner.className = 'access-notice-banner';
    banner.textContent = content;
    if (bannerHost && bannerHost !== root) {
      bannerHost.hidden = false;
      if (typeof bannerHost.removeAttribute === 'function') bannerHost.removeAttribute('hidden');
      bannerHost.appendChild(banner);
    } else if (typeof root.prepend === 'function') {
      root.prepend(banner);
    } else if (typeof root.insertBefore === 'function' && root.firstChild) {
      root.insertBefore(banner, root.firstChild);
    } else if (typeof root.appendChild === 'function') {
      root.appendChild(banner);
    }
    if (!highlightVisible(banner)) {
      if (typeof banner.remove === 'function') banner.remove();
      else if (banner.parentElement && typeof banner.parentElement.removeChild === 'function') {
        banner.parentElement.removeChild(banner);
      }
      if (bannerHost && bannerHost !== root) {
        bannerHost.hidden = true;
        if (typeof bannerHost.setAttribute === 'function') bannerHost.setAttribute('hidden', '');
      }
      return empty;
    }
    if (confirmed && occ && typeof banner.setAttribute === 'function') {
      banner.setAttribute('data-notice-highlight', occ);
    }
    return {
      kind: confirmed ? 'banner' : 'quiet',
      node: banner,
      acknowledged: Boolean(confirmed && occ),
      revealed: true,
    };
  }

  function focusAccessHighlight(node) {
    if (!highlightVisible(node)) return false;
    const tag = String(node.tagName || '').toUpperCase();
    const hasTabindex = typeof node.hasAttribute === 'function' && node.hasAttribute('tabindex');
    if (!NATIVE_FOCUSABLE.has(tag) && !hasTabindex && typeof node.setAttribute === 'function') {
      node.setAttribute('tabindex', '-1');
      node.setAttribute('data-notice-tabindex', '1');
    }
    if (typeof node.focus === 'function') {
      try {
        node.focus({ preventScroll: true });
      } catch (_) {
        node.focus();
      }
    }
    if (typeof node.scrollIntoView === 'function') {
      node.scrollIntoView({ block: 'center' });
    }
    return true;
  }

  function text(id, args) {
    if (global.JournalI18n && typeof global.JournalI18n.render === 'function') {
      return args ? global.JournalI18n.render(id, args) : global.JournalI18n.render(id);
    }
    return id;
  }

  const api = {
    INTENT_KEY,
    PENDING_KEY,
    parseTarget,
    onTarget,
    ready,
    highlightOccurrence,
    applyAccessHighlight,
    focusAccessHighlight,
    viewAllowed,
    embeddedHost,
    covered,
    create,
    renderDevices,
    bindNotices,
    operationId,
    hexId,
    postNoticeWrite,
    bindStatusDoor,
  };

  global.SolNotice = api;
  if (typeof module !== 'undefined' && module.exports) module.exports = api;

  function boot() {
    if (global.__solstoneNoticeBoot) return;
    if (!global.document || !global.location || typeof global.fetch !== 'function') return;
    global.__solstoneNoticeBoot = true;
    bindStatusDoor({ document: global.document, fetch: global.fetch.bind(global) });
    const ctx = create({ document: global.document, location: global.location, fetch: global.fetch.bind(global) });
    const run = () => { ctx.scan(); };
    if (global.document.readyState === 'loading') {
      global.document.addEventListener('DOMContentLoaded', run);
    } else {
      run();
    }
    if (typeof global.MutationObserver === 'function') {
      const observer = new global.MutationObserver(run);
      observer.observe(global.document.documentElement, {
        childList: true,
        subtree: true,
        attributes: true,
        attributeFilter: [
          'class',
          'hidden',
          'open',
          'data-week-day',
          'data-read-state',
          'data-dashboard-covered',
          'data-notice-highlight',
        ],
      });
    }
    if (typeof global.addEventListener === 'function') {
      global.addEventListener('hashchange', run);
      global.addEventListener('solstone:notice-host', run);
    }
    if (typeof global.dispatchEvent === 'function') {
      try {
        const readyEvent = typeof global.CustomEvent === 'function'
          ? new global.CustomEvent('solstone:notice-ready')
          : (typeof global.Event === 'function' ? new global.Event('solstone:notice-ready') : { type: 'solstone:notice-ready' });
        global.dispatchEvent(readyEvent);
      } catch (_) {
        // Synthetic test globals may not expose Event constructors.
      }
    }
  }

  if (typeof document !== 'undefined') boot();
})(typeof window !== 'undefined' ? window : globalThis);
