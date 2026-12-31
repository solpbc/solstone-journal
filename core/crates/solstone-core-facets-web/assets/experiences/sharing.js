// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// The experiences sharing screens, when the journal is built with social
// memory. The experiences page calls these hooks when this script is present;
// a build without it has none of these screens or the routes they call.
//
// Every call goes to the social endpoints. One that answers 501 with
// {"built": false} isn't built yet in this build, and the screen it feeds
// says so in one plain line instead of showing a control that can't work.

(() => {
  'use strict';

  const API = '/app/experiences/api/social';
  const ACTOR_HEADER = 'x-solstone-actor';
  const ACTOR_OWNER = 'owner';
  const TIERS = ['overview', 'moments', 'full'];
  const SIGNIN_POLL_MS = 1200;
  const SIGNIN_BROKER_PREFERENCES = Object.freeze([
    Object.freeze({ mode: 'loopback', host: '127.0.0.1', path: '/callback', port: 0 }),
    Object.freeze({ mode: 'custom_scheme', uri: 'app.solstone:/callback' }),
  ]);
  // A join waiting on sign-in survives a reload of this tab, and nothing else.
  const JOIN_PENDING_KEY = 'solstone.experiences.join';
  const SPACE_REF = /^at:space\/(did:[a-z0-9]+:[A-Za-z0-9._:%-]+)\/app\.solstone\.memory\.shared\/([A-Za-z0-9._~:-]{1,512})$/;
  const ATGRP_SPACE_REF = /^at:space\/(did:(?:plc|web):[A-Za-z0-9._:%-]+)\/org\.atgrp\.(?:meta|members)\/self$/;
  const ATPROTO_DID = /^did:(?:plc|web):[A-Za-z0-9._:%-]{1,2048}$/;
  const HANDLE_LABEL = /^[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?$/;

  let app = null;
  let root = null;
  let panel = null;
  let overlay = null;
  let tabBar = null;

  const S = {
    tab: 'yours',
    status: null, // { notBuilt } | { data }
    links: null, // { notBuilt } | { data: [Link] }
    shares: new Map(), // expKey -> { loading } | { notBuilt } | { data: [Share] }
    received: null, // { notBuilt } | { data: { items, access_lost } }
    recvSel: null,
    peopleSel: null,
    inviteOpen: null, // link id whose invite disclosure should start open (e.g. after adding a group member)
    flow: null,
    adding: new Map(), // link id -> the handle being typed in its form
    carried: new Map(), // expKey -> the choices for a new share, while the owner is adding someone
    invites: new Map(), // link id -> Invite, kept from when the link was made
    sheet: null,
    confirm: null,
    toast: null,
    join: null, // { ref, did, phase: 'ask' | 'joining' | 'done', error, link }
    signin: null,
  };

  function idleSignin(handle) {
    return { phase: 'idle', handle: handle || '', paste: '', pasteOpen: false, error: null, attemptId: null, authorizeUrl: null, callbackUrl: '', pasteResolver: null, controller: null };
  }
  S.signin = idleSignin();

  // ── helpers ────────────────────────────────────────────────────────────

  function t(suffix, args) {
    return window.JournalI18n.render(`journal.window.facets.experiences.${suffix}`, args);
  }

  function te(suffix, args) {
    return app.esc(t(suffix, args));
  }

  function count(n) {
    return app.countArgs(n);
  }

  function list(items) {
    if (items.length <= 1) return items.join('');
    try {
      return new Intl.ListFormat(window.JournalI18n.formatLocale, { type: 'conjunction' }).format(items);
    } catch (_) {
      return items.join(', ');
    }
  }

  function expKeyOf(exp) {
    return `${exp.anchor_day}/${exp.primary_facet}/${exp.id}`;
  }

  function refKey(ref, primaryFacet) {
    const facet = (ref.facet && ref.facet.trim()) ? ref.facet : primaryFacet;
    return `${ref.day}|${facet}|${ref.stream || ''}|${ref.id}`;
  }

  function sharingPath(exp, tail) {
    return `/experience/${encodeURIComponent(exp.anchor_day)}/${encodeURIComponent(exp.id)}/${tail}?facet=${encodeURIComponent(exp.primary_facet)}`;
  }

  function sharesPath(exp, linkId) {
    return sharingPath(exp, linkId ? `shares/${encodeURIComponent(linkId)}` : 'shares');
  }

  function send(ctx, method, path, body) {
    const headers = { [ACTOR_HEADER]: ACTOR_OWNER };
    if (body !== undefined) headers['Content-Type'] = 'application/json';
    return ctx.write(`${API}${path}`, {
      method,
      noAuthRedirect: true,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
    });
  }

  function unanswered(error, state) {
    const data = (error && error.payload) || null;
    const status = (error && error.status) || 0;
    const transient = Boolean(error) && window.readOutcome(error) === 'transient';
    return { ok: false, status, notBuilt: status === 501 && Boolean(data) && data.built === false, data, state, transient };
  }

  // Asks the journal something, or starts something it keeps nothing of. A
  // change goes through `change`.
  async function call(method, path, body) {
    const { ctx } = app;
    try {
      const data = method === 'GET'
        ? await ctx.read(`${API}${path}`, { fresh: true, noAuthRedirect: true })
        : await send(ctx, method, path, body);
      return { ok: true, status: 200, notBuilt: false, data };
    } catch (error) {
      // A page that has moved on hears nothing more from its calls.
      if (!app || ctx.disposed) return window.SolStore.never();
      return unanswered(error);
    }
  }

  // How many changes have been answered. What a read brings may be from before
  // one that was answered while it was out, so that read is made again.
  let answers = 0;
  async function ask(path) {
    for (;;) {
      const at = answers;
      const r = await call('GET', path);
      if (at === answers) return r;
    }
  }

  // Sends a change once. `refused` are the statuses the journal answers, with
  // a sentence, before it has changed anything. Without an answer, `from` is
  // read, and `pick` takes from it what the answer would have brought, or null;
  // `proves` says whether that can only have come from this change. `late` is
  // given the answer when it comes after all. `intent` stands for a body that
  // mustn't be kept.
  async function change(method, path, body, { subject, kind, intent = JSON.stringify(body), repeatable = false, refused = [], from, pick, proves = () => true, late }) {
    let read = null; // what was read last to tell, and after how many answers
    const shape = ({ state, value, error }) => {
      const seen = read && read.at === answers ? read.data : null;
      read = null;
      answers += 1;
      return state === 'saved'
        ? { ok: true, status: 200, notBuilt: false, data: value || (seen && pick(seen)), state, seen }
        : { ...unanswered(error, state), seen };
    };
    const { ctx } = app;
    const look = async () => {
      const at = answers;
      const data = await ctx.read(`${API}${from}`, { fresh: true, noAuthRedirect: true });
      read = { at, data };
      return data;
    };
    const result = await window.SolWrites.settle(ctx, {
      subject,
      kind,
      repeatable,
      intent: `${method} ${path} ${intent}`,
      refused: (error) => refused.includes(error.status) && Boolean(serverSentence({ data: error.payload })) && !error.reasonCode,
      send: () => send(ctx, method, path, body),
      check: from && look,
      shown: from && ((data) => {
        const found = pick(data);
        return found !== null && proves(found);
      }),
      late: late && ((answer) => late(shape(answer))),
    });
    if (result.state === 'dropped') return window.SolStore.never();
    // Some of it can be done by the time the journal asks for a sign-in.
    if (result.state === 'denied' && from) await look().catch(() => {});
    return shape(result);
  }

  function timeOf(iso) {
    const text = String(iso || '');
    if (/(?:Z|[+-]\d{2}:\d{2})$/.test(text)) {
      const at = new Date(text);
      if (!Number.isNaN(at.getTime())) {
        return at.toLocaleTimeString(window.JournalI18n.formatLocale, { hour: 'numeric', minute: '2-digit' });
      }
    }
    return app.formatTimeRange(text, text);
  }

  function rangeOf(startedAt, endedAt) {
    const zoned = /(?:Z|[+-]\d{2}:\d{2})$/;
    if (zoned.test(String(startedAt || '')) || zoned.test(String(endedAt || ''))) {
      return window.JournalFormat.clockSpan(timeOf(startedAt), timeOf(endedAt));
    }
    return app.formatTimeRange(startedAt, endedAt);
  }

  function dayOf(iso) {
    const at = new Date(String(iso || ''));
    if (Number.isNaN(at.getTime())) return '';
    const day = `${at.getFullYear()}${String(at.getMonth() + 1).padStart(2, '0')}${String(at.getDate()).padStart(2, '0')}`;
    return app.formatDayHeading(day);
  }

  function dateOf(iso) {
    const at = new Date(String(iso || ''));
    if (Number.isNaN(at.getTime())) return String(iso || '');
    return window.JournalI18n.dateInSentence(at.toLocaleDateString(window.JournalI18n.formatLocale, { month: 'long', day: 'numeric' }));
  }

  // A segment key `HHMMSS_LEN`: when it started and ended, as clock times.
  function segmentBounds(key) {
    const m = /^(\d{2})(\d{2})(\d{2})_(\d+)/.exec(String(key || ''));
    if (!m) return null;
    const start = Number(m[1]) * 3600 + Number(m[2]) * 60 + Number(m[3]);
    const end = start + Number(m[4]);
    const hm = (secs) => {
      const s = secs % 86400;
      return `${String(Math.floor(s / 3600)).padStart(2, '0')}:${String(Math.floor((s % 3600) / 60)).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
    };
    return { start: hm(start), end: hm(end) };
  }

  function segmentRange(key) {
    const b = segmentBounds(key);
    return b ? app.formatTimeRange(`T${b.start}`, `T${b.end}`) : app.formatSegmentTime(key);
  }

  function isoDay(day) {
    return /^\d{8}$/.test(String(day || '')) ? `${day.slice(0, 4)}-${day.slice(4, 6)}-${day.slice(6, 8)}` : '';
  }

  function initial(name) {
    return app.esc(String(name || '?').trim().charAt(0).toUpperCase() || '?');
  }

  function avatar(name, cls) {
    return `<span class="exp-share-av${cls ? ` ${cls}` : ''}" aria-hidden="true">${initial(name)}</span>`;
  }

  const ICONS = {
    up_to_date: '<path d="m5 12 5 5L20 7"/>',
    updating: '<path d="M20 11a8 8 0 0 0-14.6-4.5L4 8"/><path d="M4 3v5h5"/><path d="M4 13a8 8 0 0 0 14.6 4.5L20 16"/><path d="M20 21v-5h-5"/>',
    waiting: '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/>',
    signin: '<circle cx="12" cy="12" r="9"/><path d="M12 7v6"/><circle cx="12" cy="16.5" r=".6"/>',
    close: '<path d="M6 6l12 12M18 6 6 18"/>',
    share: '<path d="M4 12v7a1 1 0 0 0 1 1h14a1 1 0 0 0 1-1v-7"/><path d="M12 3v12"/><path d="m7 8 5-5 5 5"/>',
  };

  function icon(name) {
    return `<svg class="exp-share-ico" viewBox="0 0 24 24" aria-hidden="true" focusable="false" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">${ICONS[name] || ''}</svg>`;
  }

  function linkById(id) {
    const links = S.links && S.links.data;
    return Array.isArray(links) ? links.find((l) => l.id === id) || null : null;
  }

  function linkName(id) {
    const l = linkById(id);
    return l ? (l.name || l.handle || id) : id;
  }

  // ── loading ────────────────────────────────────────────────────────────

  // What a failed change says: the server's own sentence when its answer
  // carries one, so a partial or uncertain change is told as it is. A 500 says
  // only that something went wrong, which may be after the change was made.
  function serverSentence(r) {
    const said = r && r.data && typeof r.data.error === 'string' ? r.data.error.trim() : '';
    return said || null;
  }

  // Below that, the sentence is a reason for not making the change, so one that
  // may have been made all the same says that too.
  function failText(r, fallback) {
    const said = serverSentence(r);
    const unsure = window.SolWrites.unsettledText(r.state);
    if (unsure && r.status < 500) return [said, unsure].filter(Boolean).join(' ');
    if (said && r.status !== 500) return said;
    return unsure || said || fallback || t('social.error');
  }

  // `list` is what an answer must hold to be one.
  function settle(result, list) {
    if (result.notBuilt) return { notBuilt: true };
    if (!result.ok) return { failed: true, transient: result.transient };
    if (list && !Array.isArray(result.data && result.data[list])) return { failed: true };
    return { data: result.data };
  }

  // A read again that got no answer leaves what was read before.
  const newer = (known, r) => (r.failed && r.transient && known && known.data ? known : r);

  async function loadStatus(force) {
    if (S.status && !force) return S.status;
    const result = await ask('/status');
    const reason = result.status === 503 && serverSentence(result);
    S.status = reason ? { failed: true, reason } : newer(S.status, settle(result));
    return S.status;
  }

  // What a read brought, when it holds a list. A copy, as a change is put into it.
  function takeLinks(read) {
    if (read && Array.isArray(read.links)) S.links = { data: read.links.slice() };
  }

  function takeShares(exp, read) {
    if (read && Array.isArray(read.shares)) S.shares.set(expKeyOf(exp), { data: read.shares.slice() });
  }

  async function loadLinks(force) {
    if (S.links && !force && !S.links.failed) return S.links;
    const r = settle(await ask('/links'), 'links');
    if (r.data) takeLinks(r.data);
    else S.links = newer(S.links, r);
    return S.links;
  }

  async function loadShares(exp, force) {
    const key = expKeyOf(exp);
    const known = S.shares.get(key);
    if (known && !force && !known.failed) return known;
    if (!known || !known.data) S.shares.set(key, { loading: true });
    const r = settle(await ask(sharesPath(exp)), 'shares');
    if (r.data) takeShares(exp, r.data);
    else S.shares.set(key, newer(known, r));
    return r.data ? S.shares.get(key) : r;
  }

  async function loadReceived() {
    const r = settle(await ask('/received?limit=30'), 'items');
    S.received = r.data
      ? { data: { items: r.data.items.slice(), access_lost: Array.isArray(r.data.access_lost) ? r.data.access_lost : [] } }
      : newer(S.received, r);
    return S.received;
  }

  // Once back, reads again what is on screen, and draws it only if it changed.
  async function readAgain() {
    const exp = (S.sheet && S.sheet.exp) || app.detail();
    const key = exp && expKeyOf(exp);
    const known = () => JSON.stringify([S.status, S.links, S.received, key && S.shares.get(key)]);
    const before = known();
    const people = S.tab === 'people' || S.sheet || S.join;
    await Promise.all([
      people && S.status && loadStatus(true),
      (people || S.shares.has(key)) && S.links && loadLinks(true),
      key && S.shares.has(key) && loadShares(exp, true),
      S.tab === 'received' && S.received && loadReceived(),
    ]);
    if (known() === before) return;
    const sheet = S.sheet;
    if (sheet?.link && !sheet.loading && !sheet.sending && !sheet.stopped && S.shares.get(key)?.data && sameExperience(exp)) {
      const current = sharesFor(exp).find((s) => s.link_id === sheet.link);
      if ((current ? current.share_version : 'new') !== sheet.version) {
        stopReview(sheet, t('error.share.changed.review'));
      }
    }
    if (S.sheet || S.confirm || S.join) renderOverlay();
    if (S.tab === 'yours') {
      if (app.detail()) app.renderDetail();
    } else {
      redrawPanel();
    }
  }

  // ── what a read shows of a change ──────────────────────────────────────

  const linksIn = (read) => (Array.isArray(read.links) ? read.links : []);
  const sameHandle = (a, b) => String(a || '').toLowerCase() === String(b || '').toLowerCase();
  const hasMember = (link, handle) => (link.members || []).some((m) => sameHandle(m.handle, handle));

  function sameShare(share, tier, mask, exp) {
    const parts = (one) => JSON.stringify(['people', 'places', 'moments', 'media'].map((part) => [...((one && one[part]) || [])].sort())
      .concat([((one && one.activities) || []).map((ref) => refKey(ref, exp.primary_facet)).sort()]));
    return share.tier === tier && parts(share.mask) === parts(mask);
  }

  // ── the detail pane: share action and shared-with block ────────────────

  function detailActionsHtml(exp) {
    if (!exp || exp.hidden) return '';
    return `<button type="button" class="exp-btn exp-btn--sm exp-btn--primary exp-share-target" data-share-open>${icon('share')}${te('action.share')}</button>`;
  }

  // One that is hidden can only be unshared. Hiding takes the copy back, and the row
  // stays until the owner unshares it.
  function stateRowHtml(share, exp) {
    const state = ['up_to_date', 'updating', 'waiting', 'signin'].includes(share.state) ? share.state : 'waiting';
    if (share.removing) {
      const reason = state === 'signin'
        ? 'error.sign.atmosphere.account.you.used.link.so.finish.removing.shared.copy'
        : 'error.will.retry.confirm.shared.copy.removed';
      return `<li class="exp-share-srow exp-share-srow--${state}"><div class="exp-share-srow-main">`
        + `<button type="button" class="exp-link-btn exp-share-srow-name" data-share-goto-link="${app.esc(share.link_id)}">${app.esc(linkName(share.link_id))}</button>`
        + `<p class="exp-share-srow-body">${te(reason)}</p>`
        + (state === 'signin' ? `<button type="button" class="exp-btn exp-share-target" data-share-goto-signin>${te('people.account.signin')}</button>` : '')
        + `</div><button type="button" class="exp-btn exp-btn--quiet exp-share-target" data-share-unshare="${app.esc(share.link_id)}">${te('shared.action.unshare')}</button></li>`;
    }
    const label = { up_to_date: 'shared.state.ok', updating: 'shared.state.updating', waiting: 'shared.state.waiting', signin: 'shared.state.signin' }[state];
    const name = linkName(share.link_id);
    // Beside what waits, "up to date" would only say that the last send worked. And
    // where some may have gone already, what the journal writes next waits as well.
    const pending = exp.hidden ? null : share.pending;
    const beside = pending && (state === 'up_to_date' || (state === 'updating' && pending.may_have_gone));
    let body = '';
    if (state === 'updating' && !beside) body = t('shared.state.updating.body', [['name', name]]);
    else if (state === 'waiting') body = t('shared.state.waiting.body');
    else if (state === 'signin') body = t('shared.state.signin.body');
    else if (state === 'up_to_date' && share.omitted_photos > 0) body = t('receipt.photos.omitted', [['name', name], ['count', window.JournalI18n.cardinalQuantity(share.omitted_photos)]]);
    const tier = TIERS.includes(share.tier) ? share.tier : 'overview';
    const leftOut = Number(share.left_out) || 0;
    const meta = [t(`shared.tier.${tier}`)];
    const { rest, deleted } = waitsIn(pending);
    const [parts, could] = [rest, deleted].map((some) => pendingParts(some, exp));
    const more = Boolean(pending && pending.may_have_gone);
    // Until it can be sent again, the copy that is there is the one from before the delete.
    const cut = `shared.state.review.deleted${state === 'waiting' || state === 'signin' ? '.unsent' : ''}`;
    if (leftOut) meta.push(t('shared.left.out', count(leftOut)));
    return `<li class="exp-share-srow exp-share-srow--${state}">`
      + avatar(name)
      + `<div class="exp-share-srow-main">`
      + `<button type="button" class="exp-link-btn exp-share-srow-name" data-share-goto-link="${app.esc(share.link_id)}">${app.esc(name)}</button>`
      + `<span class="exp-share-muted">${app.esc(meta.join(' · '))}</span>`
      + (beside ? '' : `<span class="exp-share-srow-state">${icon(state)}<span>${te(label)}</span></span>`)
      + (body ? `<p class="exp-share-srow-body">${app.esc(body)}</p>` : '')
      + (state === 'signin' ? `<div><button type="button" class="exp-btn exp-btn--sm exp-btn--primary exp-share-target" data-share-goto-signin>${te('people.account.signin')}</button></div>` : '')
      + (pending ? `<span class="exp-share-srow-state exp-share-srow-review" data-share-review-state>${icon('signin')}<span>${te('shared.state.review')}</span></span>`
        + (parts.length || !could.length ? `<p class="exp-share-srow-body">${app.esc(t(more ? 'shared.state.review.body.more' : 'shared.state.review.body', [['parts', list(parts)], ['name', name]]))}</p>` : '')
        + (could.length ? `<p class="exp-share-srow-body" data-share-deleted>${app.esc(t(cut, [['parts', list(could)], ['name', name]]))}</p>` : '')
        + (more ? `<p class="exp-share-srow-body exp-share-sent">${app.esc(t('shared.state.review.sent', [['name', name]]))}</p>` : '')
        + `<div><button type="button" class="exp-btn exp-btn--sm exp-btn--primary exp-share-target" data-share-review="${app.esc(share.link_id)}">${te('shared.action.review')}</button></div>` : '')
      + `</div>`
      + `<div class="exp-share-srow-actions">`
      + (exp.hidden ? '' : `<button type="button" class="exp-btn exp-btn--quiet exp-share-target" data-share-change="${app.esc(share.link_id)}">${te('shared.action.change')}</button>`)
      + `<button type="button" class="exp-btn exp-btn--quiet exp-share-target" data-share-unshare="${app.esc(share.link_id)}">${te('shared.action.unshare')}</button>`
      + `</div></li>`;
  }

  function detailSharedHtml(exp) {
    if (!exp) return '';
    const key = expKeyOf(exp);
    const entry = S.shares.get(key);
    if (!entry) {
      Promise.all([loadShares(exp), loadLinks()]).then(() => {
        const current = app && app.detail();
        if (current && expKeyOf(current) === key) app.renderDetail();
      });
      return '';
    }
    if (entry.failed) return `<p class="exp-error" role="alert">${te('load.error')}</p>`;
    if (!entry.data || !entry.data.length) return '';
    // Without the links there is no telling who it is shared with.
    if (S.links && S.links.failed) return `<p class="exp-error" role="alert">${te('load.error')}</p>`;
    return `<section class="exp-section exp-share-shared" aria-labelledby="exp-share-shared-h">`
      + `<h3 class="exp-section-heading" id="exp-share-shared-h">${te('shared.heading')}</h3>`
      + `<ul class="exp-share-srows">${entry.data.map((share) => stateRowHtml(share, exp)).join('')}</ul>`
      + (exp.hidden ? '' : `<div><button type="button" class="exp-btn exp-btn--quiet exp-share-target" data-share-open>${te('shared.action.another')}</button></div>`)
      + `</section>`;
  }

  // ── the share sheet ────────────────────────────────────────────────────

  function emptyMask() {
    return { people: new Set(), places: new Set(), moments: new Set(), media: new Set(), activities: new Set() };
  }

  function maskFromShare(share, exp) {
    const mask = emptyMask();
    const m = share && share.mask ? share.mask : {};
    (m.people || []).forEach((v) => mask.people.add(v));
    (m.places || []).forEach((v) => mask.places.add(v));
    (m.moments || []).forEach((v) => mask.moments.add(v));
    (m.media || []).forEach((v) => mask.media.add(v));
    (m.activities || []).forEach((ref) => mask.activities.add(refKey(ref, exp.primary_facet)));
    return mask;
  }

  // What waits, in two: what the journal wrote or found since the owner last shared, and
  // what was there before something the experience was made from was deleted. That can
  // tell what it was, so it waits until the journal writes it again, or the owner looks.
  function waitsIn(pending) {
    const { after_delete: cut, title, people, places, ...others } = pending || {};
    return cut ? { rest: others, deleted: { title, people, places } } : { rest: pending || {}, deleted: {} };
  }

  // Either of them, in counts.
  function pendingParts(pending, exp) {
    const parts = [];
    const n = (xs) => (Array.isArray(xs) ? xs.length : 0);
    if (n(pending.activities)) parts.push(t('review.activities', count(n(pending.activities))));
    if (n(pending.headings)) parts.push(t('review.headings', count(n(pending.headings))));
    if (n(pending.moments)) parts.push(t('scope.moments', count(n(pending.moments))));
    if (n(pending.media)) parts.push(t('scope.photos', count(n(pending.media))));
    const named = (pending.people || []).filter(hasName);
    const subjects = named.filter((p) => isSubject(exp, p));
    const people = named.length - subjects.length;
    if (people) parts.push(t('scope.people', count(people)));
    if (subjects.length) parts.push(t('meta.about', [['names', window.JournalI18n.list(subjects.map((p) => p.name))]]));
    if (n(pending.places)) parts.push(t('scope.places', count(n(pending.places))));
    if (pending.title) parts.push(t('review.title'));
    if (pending.summary) parts.push(t('review.summary'));
    return parts;
  }

  // A share's tier and leave-outs, and what waits for review: each pending
  // item starts left out, so it goes only if the owner checks it.
  function applyShare(sheet, share) {
    sheet.tier = TIERS.includes(share.tier) ? share.tier : sheet.tier;
    sheet.version = share.share_version;
    sheet.mask = maskFromShare(share, sheet.exp);
    sheet.leftOut = (share.mask && share.mask.activities) || [];
    // The two reads can straddle an activity becoming available again.
    const primary = sheet.exp.primary_facet;
    const waiting = new Set((share.unfound || []).map((ref) => refKey(ref, primary)));
    const { activities = [] } = share.pending || {};
    activities.forEach((a) => waiting.delete(refKey(a.ref, primary)));
    const back = liveActivities(sheet.exp).filter((a) => waiting.has(refKey(a.ref, primary)));
    sheet.pending = back.length ? { ...share.pending, activities: [...activities, ...back] } : share.pending || null;
    sheet.revision = share.revision;
    const p = sheet.pending;
    if (!p) return;
    (p.activities || []).forEach((a) => a && a.ref && sheet.mask.activities.add(refKey(a.ref, sheet.exp.primary_facet)));
    (p.moments || []).forEach((m) => m && m.id && sheet.mask.moments.add(m.id));
    (p.media || []).forEach((m) => m && m.media_ref && sheet.mask.media.add(m.media_ref));
    (p.people || []).forEach((one) => one && one.entity_id && sheet.mask.people.add(one.entity_id));
    (p.places || []).forEach((name) => name && sheet.mask.places.add(name));
  }

  function pendingKeys(sheet) {
    const p = sheet.pending;
    const keys = { activities: new Set(), moments: new Set(), media: new Set(), people: new Set(), places: new Set() };
    if (!p) return keys;
    (p.activities || []).forEach((a) => a && a.ref && keys.activities.add(refKey(a.ref, sheet.exp.primary_facet)));
    (p.moments || []).forEach((m) => m && m.id && keys.moments.add(m.id));
    (p.media || []).forEach((m) => m && m.media_ref && keys.media.add(m.media_ref));
    (p.people || []).forEach((one) => one && one.entity_id && keys.people.add(one.entity_id));
    (p.places || []).forEach((name) => name && keys.places.add(name));
    return keys;
  }

  function maskForWire(sheet) {
    const exp = sheet.exp;
    const refs = listedIn(sheet);
    // One it already leaves out stays out, whether or not it's here to be seen.
    sheet.leftOut.forEach((ref) => refs.set(refKey(ref, exp.primary_facet), ref));
    return {
      people: [...sheet.mask.people],
      places: [...sheet.mask.places],
      moments: [...sheet.mask.moments],
      media: [...sheet.mask.media],
      activities: [...refs].filter(([key]) => sheet.mask.activities.has(key)).map(([, ref]) => ref),
      activity_text: [],
      segment_text: [],
    };
  }

  function leftOutCount(mask) {
    return mask.people.size + mask.places.size + mask.moments.size + mask.media.size + mask.activities.size;
  }

  // Whether that experience is still the one open.
  function sameExperience(exp) {
    const here = app.detail();
    return Boolean(here) && expKeyOf(here) === expKeyOf(exp);
  }

  // The photos there are to send now.
  function photosIn(exp) {
    return new Set((exp.hydrated?.media || []).filter((m) => m && m.live && m.image_url).map((m) => m.media_ref));
  }

  function liveActivities(exp) {
    return (exp.hydrated?.activities || []).filter((a) => a && !a.missing && !a.hidden);
  }

  function sharesFor(exp) {
    const entry = S.shares.get(expKeyOf(exp));
    return entry && Array.isArray(entry.data) ? entry.data : [];
  }

  // What is chosen in the sheet now, in no order, to compare with how it opened or
  // what was sent.
  const chosenIn = (sheet) => JSON.stringify([sheet.link, sheet.tier, Object.entries(maskForWire(sheet))
    .map(([kind, out]) => [kind, Array.isArray(out) ? out.map((one) => JSON.stringify(one)).sort() : out])]);

  // Choices the owner made that nobody has been sent, or null. What is on its
  // way isn't lost by leaving: what becomes of it is told.
  function sheetUnsaved(sheet = S.sheet) {
    if (!sheet || sheet.stopped) return null;
    if (sheet.loading) return sheet.carried?.changed ? sheet.carried.opened : null;
    const now = chosenIn(sheet);
    return now === sheet.opened || (sheet.sending && now === sheet.sent) ? null : now;
  }

  // What is half typed about a person or a group, or null.
  function flowUnsaved(f = S.flow) {
    if (!f || f.done || f.busy) return null;
    return f.handle || f.name || f.adding || f.ref || f.handles.length ? typedIn(f) : null;
  }


  // What leaving the view would lose.
  function unsaved() {
    const adding = [...S.adding].filter(([, typed]) => typed.trim());
    const carried = [...S.carried.values()].find((choices) => choices.changed);
    return sheetUnsaved() || flowUnsaved() || carried?.opened || (adding.length ? JSON.stringify(adding) : null);
  }

  // Goes on at once, or on a yes when `work` would be lost.
  async function onceItMayGo(work, go) {
    if (work) {
      const at = document.activeElement;
      const may = await app.ctx.confirmLoss();
      if (!app) return;
      if (!may) {
        if (at?.isConnected) at.focus({ preventScroll: true });
        return;
      }
    }
    go();
  }

  // Everything in an experience that can be left out, by the kind of choice, each
  // with the words that would go. A photo goes with its moment, so with one that was
  // left out it was never chosen: in another moment it is a new one.
  function choicesIn(exp) {
    const moments = exp.moments || [];
    const captions = new Map((exp.hydrated?.media || []).map((m) => [m.media_ref, m.caption || '']));
    const homes = (ref) => moments.filter((m) => (m.media_refs || []).includes(ref)).map((m) => m.id);
    return {
      people: new Map(allNames(exp).map((one) => [one.entity_id, JSON.stringify(shownName(exp, one))])),
      places: new Map((Array.isArray(exp.locations) ? exp.locations : []).map((name) => [name, ''])),
      moments: new Map(moments.map((m) => [m.id, m.summary || ''])),
      media: new Map(moments.flatMap((m) => m.media_refs || []).map((ref) => [ref, JSON.stringify([captions.get(ref) || '', homes(ref)])])),
      activities: new Map(liveActivities(exp).map((a) => [refKey(a.ref, exp.primary_facet), headingOf(a)])),
    };
  }

  // What was left out for one person is left out for the next, until the owner puts it
  // back. Only what the experience no longer has is dropped, as the journal takes no first
  // share that names it. That is asked of the experience and not of the rows: with less of
  // it shared, its moment left out, or its file out of reach for now, a photo has no row
  // and was left out all the same.
  function keepLeftOut(sheet) {
    const has = choicesIn(sheet.exp);
    Object.entries(sheet.mask).forEach(([kind, out]) => {
      out.forEach((one) => {
        if (!has[kind].has(one)) out.delete(one);
      });
    });
    sheet.leftOut = [];
  }

  // Takes the choices the owner made before they went to add someone. What the
  // journal added or worded anew meanwhile they haven't seen, so it starts left out.
  function takeCarried(sheet, carried) {
    const now = choicesIn(sheet.exp);
    const then = choicesIn(carried.exp);
    sheet.tier = carried.tier;
    // The title and the summary always go, so a change of any kind is said. A heading
    // or a photo's description can change without a new revision.
    sheet.changed = (sheet.exp.revision || 0) !== (carried.exp.revision || 0);
    Object.keys(now).forEach((kind) => {
      now[kind].forEach((said, one) => {
        const anew = then[kind].get(one) !== said;
        if (anew || carried.mask[kind].has(one)) sheet.mask[kind].add(one);
        if (anew) sheet.changed = true;
      });
    });
    // With nothing chosen before, there is nothing of the owner's to lose in it.
    if (!carried.changed) sheet.opened = chosenIn(sheet);
  }

  // A sheet for a new share takes up the choices the owner made before they went to
  // add someone, whichever way they came back. `returning` is the way back itself,
  // which can be to the share of the one who was added.
  async function openSheet(linkId, opener, returning = false) {
    const exp = app.detail();
    if (!exp) return;
    const carried = (!linkId || returning) && S.carried.get(expKeyOf(exp)) || null;
    const existing = linkId ? sharesFor(exp).find((s) => s.link_id === linkId) : null;
    const sheet = {
      exp,
      link: linkId || null,
      editing: Boolean(existing),
      version: 'new',
      tier: 'moments',
      mask: emptyMask(),
      leftOut: [], // the activities its share leaves out, as the share has them
      pending: null,
      revision: null,
      actOpen: new Set(),
      pane: 'choose',
      error: null,
      validation: false,
      sending: null, // the link its last change is on its way to
      sent: null, // and what was chosen then
      opened: null, // what was chosen as it opened
      changed: false, // the experience was rewritten while the owner was adding someone
      previews: {},
      recordOpen: false,
      record: null, // { asked, value, failed }: the record itself, for the choice asked about, or why not
      opener: opener || null,
      loading: true,
      carried,
    };
    S.sheet = sheet;
    if (existing) applyShare(sheet, existing);
    renderOverlay();
    // One that is shared is read again, and so is the experience, as it is when the
    // owner comes back from adding someone: what is known here can be from before
    // the journal's last rewrite.
    const [now, , , listed] = await Promise.all([(linkId || carried) && app.readDetail(exp), loadStatus(), loadLinks(), loadShares(exp, Boolean(linkId))]);
    // It can have been closed since, and another opened: that one reads its own.
    if (S.sheet !== sheet) return;
    if (now) sheet.exp = now;
    // Never turn an edit into a new share, even when the list still on
    // screen is from before a failed read.
    const share = linkId && listed.data?.find((s) => s.link_id === linkId);
    if (linkId && !listed.data) return stopReview(sheet, t('load.error'));
    if (share?.removing || (linkId && !share && (!returning || existing))) return stopReview(sheet, t('error.share.changed.review'));
    sheet.editing = Boolean(share);
    if (share) applyShare(sheet, share);
    sheet.opened = chosenIn({ ...sheet, link: share ? linkId : null });
    // The choices made for a new share. One that is there has its own.
    if (carried && !share) takeCarried(sheet, carried);
    letCarriedGo(sheet);
    sheet.loading = false;
    renderOverlay(true);
    loadPreview(sheet.tier);
  }

  async function loadPreview(tier) {
    const sheet = S.sheet;
    if (!sheet || sheet.previews[tier]) return;
    sheet.previews[tier] = { loading: true };
    const exp = sheet.exp;
    const url = `/app/activities/api/day/${encodeURIComponent(exp.anchor_day)}/experience/${encodeURIComponent(exp.id)}/share-preview?facet=${encodeURIComponent(exp.primary_facet)}&tier=${encodeURIComponent(tier)}`;
    let entry;
    try {
      const data = await app.readJson(url, { fresh: true });
      entry = { data: data && data.preview ? data.preview : null };
    } catch (_) {
      entry = { failed: true };
    }
    if (S.sheet !== sheet) return;
    sheet.previews[tier] = entry;
    renderOverlay();
  }

  // The choices are in the sheet by now, or went with it.
  function letCarriedGo(sheet) {
    if (sheet?.carried) S.carried.delete(expKeyOf(sheet.exp));
    if (sheet) sheet.carried = null;
  }

  function closeSheet() {
    const opener = S.sheet && S.sheet.opener;
    letCarriedGo(S.sheet);
    S.sheet = null;
    renderOverlay();
    if (opener && opener.isConnected) opener.focus();
    else root?.querySelector('[data-share-open]')?.focus();
  }

  // What the recipient gets: the share preview for the tier, with this
  // sheet's leave-outs applied, and activities as headings and times only.
  function allNames(exp) {
    return [...(exp.hydrated?.people || []), ...(exp.hydrated?.about || [])];
  }

  function shownName(exp, p) {
    return [p.type || 'Person', p.name, Object.hasOwn(exp.hydrated?.name_sources || {}, p.entity_id)];
  }

  // Something with no name is known by its id, which is never sent.
  function hasName(p) {
    return !!p.name && p.name !== p.entity_id;
  }

  // Whether a name is of something the experience was about. Any other is a person's,
  // also one it no longer has.
  function isSubject(exp, p) {
    return (exp.hydrated?.about || []).some((one) => one.entity_id === p.entity_id);
  }

  function namesThatGo(sheet, group) {
    const exp = sheet.exp;
    const live = new Set(liveActivities(exp).map((a) => refKey(a.ref, exp.primary_facet)));
    return (exp.hydrated?.[group] || []).filter((p) => {
      if (!hasName(p) || sheet.mask.people.has(p.entity_id)) return false;
      const sources = exp.hydrated?.name_sources?.[p.entity_id];
      return !sources || sources.some((a) => {
        const key = refKey(a, exp.primary_facet);
        return live.has(key) && !sheet.mask.activities.has(key);
      });
    }).slice(0, 100);
  }

  // When the whole of it was, as the journal sends it: from the activities still in,
  // which count at every tier, and the moments that go. The experience's own times
  // count activities the owner hid, so they are never shown here.
  function timesThatGo(sheet, moments) {
    const exp = sheet.exp;
    const at = (time) => new Date(String(time || '').replace(' ', 'T')).getTime();
    const known = (time) => !Number.isNaN(at(time));
    const inOrder = (times) => [...times].sort((a, b) => at(a) - at(b));
    const going = [...activitiesIn(sheet).filter((a) => !sheet.mask.activities.has(refKey(a.ref, exp.primary_facet))), ...moments]
      .filter((one) => known(one.started_at) && (!one.ended_at || known(one.ended_at)));
    // Noon of its day, when nothing that goes says when it was.
    if (!going.length) return { started_at: `${isoDay(exp.anchor_day)}T12:00:00`, ended_at: '' };
    return {
      started_at: inOrder(going.map((one) => one.started_at))[0],
      ended_at: going.some((one) => one.ended_at) ? inOrder(going.map((one) => one.ended_at || one.started_at)).pop() : '',
    };
  }

  function maskedRecord(sheet) {
    const entry = sheet.previews[sheet.tier];
    const preview = entry && entry.data;
    if (!preview) return null;
    const exp = sheet.exp;
    const moments = (preview.moments || []).filter((m) => !sheet.mask.moments.has(m.id));
    const record = {
      title: preview.title,
      summary: preview.summary,
      ...timesThatGo(sheet, moments),
    };
    for (const group of ['people', 'about']) {
      const names = namesThatGo(sheet, group).map((p) => [...p.name].slice(0, 120).join('').trim());
      if (names.length) record[group] = names;
    }
    const places = (preview.locations || []).filter((name) => !sheet.mask.places.has(name));
    if (places.length) record.locations = places;
    const mediaByRef = new Map((preview.media || []).filter((m) => m.image_url).map((m) => [m.media_ref, m]));
    const keptActs = new Set();
    const listed = listedIn(sheet);
    if (Array.isArray(preview.activities)) {
      preview.activities.forEach((a) => {
        const key = refKey(a.ref, exp.primary_facet);
        if (listed.has(key) && !sheet.mask.activities.has(key)) keptActs.add(key);
      });
    }
    if (moments.length) {
      record.moments = moments.map((m) => {
        const out = { started_at: m.started_at, ended_at: m.ended_at, summary: m.summary };
        const photos = (m.media_refs || [])
          .filter((ref) => !sheet.mask.media.has(ref) && mediaByRef.has(ref))
          .map((ref) => ({ ref, alt: mediaByRef.get(ref).caption || '' }));
        if (photos.length) out.photos = photos;
        return out;
      });
    }
    if (Array.isArray(preview.activities)) {
      const acts = preview.activities
        .filter((a) => keptActs.has(refKey(a.ref, exp.primary_facet)))
        .map((a) => ({
          title: headingOf(a),
          started_at: a.started_at,
          ended_at: a.ended_at,
          segments: (a.segment_evidence || []).map((ev) => {
            const b = segmentBounds(ev.segment);
            const day = isoDay(ev.day);
            return b && day ? { started_at: `${day}T${b.start}`, ended_at: `${day}T${b.end}` } : { segment: ev.segment };
          }),
        }));
      if (acts.length) record.activities = acts;
    }
    return { record, mediaByRef };
  }

  // A photo and the description beside it: the preview's once that is here, as
  // that is what goes.
  function photoRow(sheet, ref, known) {
    const entry = sheet.previews[sheet.tier];
    const previewed = ((entry && entry.data && entry.data.media) || []).find((m) => m.media_ref === ref);
    const hydrated = (sheet.exp.hydrated?.media || []).find((m) => m && m.media_ref === ref);
    const media = previewed || hydrated || {};
    const text = media.caption || (previewed ? '' : known);
    const label = text ? app.esc(text) : `<span class="exp-share-muted">${te('media.photo.alt')}</span>`;
    return checkRow('media', ref, label, '', !sheet.mask.media.has(ref), media.image_url);
  }

  // The photos that go, each with the description shown beside it.
  function photosThatGo(sheet) {
    const masked = maskedRecord(sheet);
    return ((masked && masked.record.moments) || []).flatMap((m) => m.photos || []);
  }

  // An activity with the words the preview has for it, once that is here, as those
  // are what goes.
  function previewedActivity(sheet, act) {
    const facet = sheet.exp.primary_facet;
    const entry = sheet.previews.full;
    const known = ((entry && entry.data && entry.data.activities) || []).find((a) => a && a.ref && refKey(a.ref, facet) === refKey(act.ref, facet));
    return known ? { ...act, title: known.title, description: known.description } : act;
  }

  // The heading an activity goes with. One that is only its description stays
  // here, and the activity goes with its times.
  function headingOf(act) {
    return act.title && act.title !== act.description ? act.title : '';
  }

  // The activities the sheet is made from, whether or not it has rows for them at how
  // much is shared. One the journal can read again since then isn't among them, so it
  // isn't shown as one that goes, and the journal keeps it back.
  function activitiesIn(sheet) {
    const all = [...liveActivities(sheet.exp), ...((sheet.pending && sheet.pending.activities) || [])];
    return all.filter((a) => a && a.ref);
  }

  function listedIn(sheet) {
    return new Map(activitiesIn(sheet).map((a) => [refKey(a.ref, sheet.exp.primary_facet), a.ref]));
  }

  // Each heading the preview shows as one that goes.
  function headingsThatGo(sheet) {
    const listed = listedIn(sheet);
    const entry = sheet.tier === 'full' ? sheet.previews.full : null;
    return ((entry && entry.data && entry.data.activities) || [])
      .filter((a) => a && a.ref && headingOf(a) && listed.has(refKey(a.ref, sheet.exp.primary_facet)) && !sheet.mask.activities.has(refKey(a.ref, sheet.exp.primary_facet)))
      .map((a) => ({ ref: a.ref, title: a.title }));
  }

  // What is sent for the sheet as it stands, with each photo's description as
  // it was shown, or empty for one without. The journal sends no other. The
  // revision says how much was shown, and what is later waits: the lower one, when
  // the experience and its share were read on either side of a rewrite.
  function choiceOf(sheet) {
    const shown = sheet.exp.revision || 0;
    return {
      tier: sheet.tier,
      mask: maskForWire(sheet),
      names: Object.fromEntries(['people', 'about'].flatMap((group) => namesThatGo(sheet, group)
        .map((p) => [p.entity_id, shownName(sheet.exp, p)]))),
      photo_text: Object.fromEntries(photosThatGo(sheet).map((p) => [p.ref, p.alt])),
      headings: headingsThatGo(sheet),
      share_version: sheet.version,
      listed: [...listedIn(sheet).values()],
      reviewed_revision: Math.min(shown, sheet.revision ?? shown),
    };
  }

  // Neither a new record nor a save can be based on this review. Only
  // reopening the sheet reads the new choices into a new review.
  function stopReview(sheet, reason) {
    sheet.stopped = reason;
    sheet.record = null;
    renderOverlay(true);
    if (sheet.loading) {
      app.renderDetail();
      return;
    }
    loadShares(sheet.exp, true).then(() => {
      if (app && sameExperience(sheet.exp)) app.renderDetail();
    });
  }

  // Ask the journal for just the record that goes with this choice.
  async function loadRecord(sheet, asked, choice) {
    const request = { asked };
    sheet.record = request;
    const link = sheet.link ? `&link=${encodeURIComponent(sheet.link)}` : '';
    const r = await call('POST', `${sharingPath(sheet.exp, 'record')}${link}`, choice);
    if (S.sheet !== sheet || sheet.record !== request) return;
    if (r.status === 412 || r.status === 428) return stopReview(sheet, failText(r, t('error.share.changed.review')));
    sheet.record = r.ok && r.data && r.data.record ? { asked, value: r.data.record } : { asked, failed: failText(r, t('load.error')) };
    renderOverlay();
  }

  function recordHtml(sheet) {
    if (!sheet.recordOpen) return '';
    if (sheet.link && sheet.sending === sheet.link) return `<p class="exp-share-muted">${te('loading')}</p>`;
    const choice = choiceOf(sheet);
    const asked = JSON.stringify([sheet.link, choice]);
    if (!sheet.record || sheet.record.asked !== asked) loadRecord(sheet, asked, choice);
    if (sheet.record.failed) return `<p class="exp-error" role="alert">${app.esc(sheet.record.failed)}</p>`;
    if (!sheet.record.value) return `<p class="exp-share-muted">${te('loading')}</p>`;
    return `<pre>${app.esc(JSON.stringify(sheet.record.value, null, 2))}</pre>`;
  }

  function namedIn(sheet, words) {
    const exp = sheet.exp;
    const patterns = words.filter(Boolean).map((w) => new RegExp(`(^|[^\\p{L}\\p{N}])${w.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}($|[^\\p{L}\\p{N}])`, 'iu'));
    const has = (text) => Boolean(text) && patterns.some((p) => p.test(text));
    const where = [];
    const fixes = [];
    if (has(exp.title)) where.push(t('where.title'));
    if (has(exp.summary)) where.push(t('where.summary'));
    if (sheet.tier !== 'overview' && (exp.moments || []).some((m) => !sheet.mask.moments.has(m.id) && has(m.summary))) where.push(t('where.moment'));
    if (where.length) fixes.push(t('sheet.named.fix.words'));
    if (photosThatGo(sheet).some((p) => has(p.alt))) {
      where.push(t('where.photo'));
      fixes.push(t('sheet.named.fix.photo'));
    }
    if (sheet.tier === 'full' && liveActivities(exp).some((a) => !sheet.mask.activities.has(refKey(a.ref, exp.primary_facet)) && has(headingOf(previewedActivity(sheet, a))))) {
      where.push(t('where.activity'));
      fixes.push(t('sheet.named.fix.activity'));
    }
    return { where, fixes };
  }

  function namedNoteHtml(sheet, label, words) {
    const { where, fixes } = namedIn(sheet, words);
    if (!where.length) return '';
    const sentences = [t('sheet.named', [['first', label], ['where', list(where)]]), ...fixes];
    return `<span class="exp-share-warn">${icon('signin')}<span>${app.esc(sentences.join(' '))}</span></span>`;
  }

  function checkRow(group, value, labelHtml, noteHtml, kept, imageUrl) {
    return `<label class="exp-share-inc${kept ? '' : ' exp-share-inc--out'}">`
      + `<input type="checkbox" data-share-mask="${group}" value="${app.esc(value)}" data-share-focus="mask-${group}-${app.esc(value)}"${kept ? ' checked' : ''}>`
      + (imageUrl ? `<img class="exp-share-thumb" src="${app.esc(imageUrl)}" alt="" loading="lazy">` : '')
      + `<span class="exp-share-inc-main"><span>${labelHtml}</span>${noteHtml ? `<span class="exp-share-inc-note">${noteHtml}</span>` : ''}</span>`
      + `</label>`;
  }

  function sheetActivityHtml(sheet, known, who) {
    const exp = sheet.exp;
    const act = previewedActivity(sheet, known);
    const key = refKey(act.ref, exp.primary_facet);
    const kept = !sheet.mask.activities.has(key);
    const open = sheet.actOpen.has(key);
    const time = app.formatTimeRange(act.started_at, act.ended_at);
    const at = (exp.hydrated?.activities || []).findIndex((one) => one?.ref && refKey(one.ref, exp.primary_facet) === key);
    const source = app.formatStream(act.stream || act.ref?.stream || exp.activity_sources?.[at]);
    const title = act.title || act.description || act.activity || '';
    const segs = Array.isArray(act.segment_evidence) ? act.segment_evidence : [];
    // Keep inspection in the disclosure while sharing choices are still unsaved.
    let html = `<div class="exp-share-act${kept ? '' : ' exp-share-inc--out'}">`
      + `<label class="exp-share-act-head"><input type="checkbox" data-share-mask="activities" value="${app.esc(key)}" data-share-focus="mask-activities-${app.esc(key)}"${kept ? ' checked' : ''}>`
      + `<span class="exp-share-inc-main"><span class="exp-share-act-title">${app.esc(title)}</span><span class="exp-share-muted">${app.esc([time, source].filter(Boolean).join(' · '))}</span></span></label>`;
    if (kept) {
      const heading = headingOf(act);
      const panelId = `exp-share-act-${encodeURIComponent(key).replace(/%/g, '_')}`;
      html += `<div class="exp-share-act-links">`
        + `<button type="button" class="exp-link-btn" data-share-act-toggle="${app.esc(key)}" aria-expanded="${open}" aria-controls="${panelId}" data-share-focus="act-${app.esc(key)}">${te(open ? 'sheet.act.hide' : 'sheet.act.show')}</button>`
        + `</div>`;
      if (open) {
        const goes = [
          ...(heading ? [t('sheet.act.goes.heading', [['title', heading]])] : []),
          t('sheet.act.goes.times', [['time', time]]),
          t('sheet.act.goes.parts', count(segs.length)),
        ];
        const stays = (act.description ? `<p class="exp-share-stays">${app.esc(act.description)}</p>` : '')
          + segs.filter((ev) => ev.summary).map((ev) => `<p class="exp-share-stays"><span class="exp-share-muted">${app.esc(segmentRange(ev.segment))}</span> ${app.esc(ev.summary)}</p>`).join('');
        html += `<div class="exp-share-act-split${stays ? '' : ' exp-share-act-split--one'}" id="${panelId}">`
          + `<div class="exp-share-act-goes"><span class="exp-share-inc-h">${app.esc(t('sheet.act.goes', [['name', who]]))}</span><ul>${goes.map((g) => `<li>${app.esc(g)}</li>`).join('')}</ul></div>`
          + (stays ? `<div class="exp-share-act-stays"><span class="exp-share-inc-h">${te('sheet.act.stays')}</span>${stays}</div>` : '')
          + `</div>`;
      }
    }
    return `${html}</div>`;
  }

  function sheetWithHtml(sheet) {
    const links = S.links;
    if (!links || (!links.data && !links.notBuilt && !links.failed)) {
      return `<p class="exp-share-muted">${te('loading')}</p>`;
    }
    if (links.notBuilt) return `<p class="exp-share-note">${te('sheet.with.unbuilt')}</p>`;
    if (links.failed) return `<p class="exp-error" role="alert">${te('load.error')}</p>`;
    if (!links.data.length) {
      return `<p class="exp-share-muted">${te('sheet.with.empty')}</p>`
        + `<div><button type="button" class="exp-btn" data-share-flow="person" data-share-return="1">${te('sheet.with.link')}</button></div>`;
    }
    const shared = sharesFor(sheet.exp);
    return `<div class="exp-share-picks">${links.data.map((l) => {
      const already = shared.some((s) => s.link_id === l.id) && !(sheet.editing && sheet.link === l.id);
      const isGroup = l.kind === 'group';
      const meta = [isGroup ? t('sheet.group.members', count((l.members || []).length + 1)) : (l.handle || '')];
      const disabled = already || l.role === 'reader';
      if (already) meta.push(t('sheet.with.already'));
      if (l.role === 'reader') meta.push(t('member.can.see'));
      return `<label class="exp-share-pick${sheet.link === l.id ? ' exp-share-pick--on' : ''}${disabled ? ' exp-share-pick--dis' : ''}">`
        + `<input type="radio" name="exp-share-with" value="${app.esc(l.id)}" data-share-pick data-share-focus="pick-${app.esc(l.id)}"${sheet.link === l.id ? ' checked' : ''}${disabled ? ' disabled' : ''}>`
        + avatar(l.name || l.handle)
        + `<span class="exp-share-pick-main"><span class="exp-share-pick-name">${app.esc(l.name || l.handle || '')}</span><span class="exp-share-muted">${app.esc(meta.filter(Boolean).join(' · '))}</span></span>`
        + `</label>`;
    }).join('')}</div>`;
  }

  function sheetControlsHtml(sheet, who) {
    const exp = sheet.exp;
    const tierOpt = (id) => {
      const help = id === 'full' ? 'sheet.tier.full.help.times' : `sheet.tier.${id}.help`;
      return `<label class="exp-share-tier${sheet.tier === id ? ' exp-share-tier--on' : ''}">`
        + `<input type="radio" name="exp-share-tier" value="${id}" data-share-tier data-share-focus="tier-${id}"${sheet.tier === id ? ' checked' : ''}>`
        + `<span class="exp-share-inc-main"><span class="exp-share-tier-name">${te(`sheet.tier.${id}`)}</span><span class="exp-share-muted">${te(help)}</span></span></label>`;
    };
    const people = allNames(exp);
    const personRow = (p) => {
      const kept = !sheet.mask.people.has(p.entity_id);
      // Someone can be written about by their first name alone. "The" of a subject is no name.
      const short = isSubject(exp, p) ? p.name : String(p.name || '').split(/\s+/)[0];
      const note = kept ? '' : namedNoteHtml(sheet, short, [p.name, short, ...(p.aliases || [])]);
      const same = people.filter((other) => other.name === p.name);
      const label = same.length > 1 ? `${p.name} (${window.JournalFormat.entityType(p.type || 'Person')} ${same.indexOf(p) + 1})` : p.name;
      return checkRow('people', p.entity_id, app.esc(label), note, kept);
    };
    const placeRow = (name) => {
      const kept = !sheet.mask.places.has(name);
      const note = kept ? te('sheet.place.help') : (namedNoteHtml(sheet, name, [name]) || te('sheet.place.help'));
      return checkRow('places', name, app.esc(name), note, kept);
    };
    const groups = [];
    const waiting = pendingKeys(sheet);
    if (sheet.pending) {
      const { rest, deleted } = waitsIn(sheet.pending);
      const whom = [['name', who || t('sheet.them')]];
      const note = (text) => `<p class="exp-share-muted">${app.esc(text)}</p>`;
      const rowsOf = (p, goes) => {
        const rows = [];
        (p.activities || []).filter((a) => a && a.ref).map((a) => previewedActivity(sheet, a)).forEach((a) => {
          const key = refKey(a.ref, exp.primary_facet);
          const time = app.formatTimeRange(a.started_at, a.ended_at);
          rows.push(checkRow('activities', key, `<strong>${app.esc(a.title || '')}</strong>${time ? ` <span class="exp-share-muted">· ${app.esc(time)}</span>` : ''}`, '', !sheet.mask.activities.has(key)));
        });
        (p.moments || []).forEach((m) => {
          if (!m || !m.id) return;
          const time = app.formatTimeRange(m.started_at, m.started_at);
          rows.push(checkRow('moments', m.id, `${time ? `<span class="exp-share-muted">${app.esc(time)}</span> ` : ''}${app.esc(m.summary || '')}`, '', !sheet.mask.moments.has(m.id)));
        });
        (p.media || []).forEach((m) => {
          if (!m || !m.media_ref) return;
          rows.push(photoRow(sheet, m.media_ref, m.alt));
        });
        const names = (p.people || []).filter((one) => one && one.entity_id)
          .map((one) => people.find((known) => known.entity_id === one.entity_id) || one).filter(hasName);
        const subjects = names.filter((one) => isSubject(exp, one));
        rows.push(...names.filter((one) => !subjects.includes(one)).map(personRow), ...(p.places || []).filter(Boolean).map(placeRow));
        if (subjects.length) rows.push(`<span class="exp-share-inc-h">${te('sheet.group.about')}</span>`, ...subjects.map(personRow));
        if (rows.length) rows.unshift(note(t('sheet.review.help', whom)));
        // The words about the whole experience can't be left out, only changed.
        const words = [['field.title', p.title], ['field.summary', p.summary]].filter(([, text]) => text);
        words.forEach(([label, text]) => rows.push(`<div class="exp-share-review-words"><span class="exp-share-muted">${te(label)}</span><p>${app.esc(text)}</p></div>`));
        if (words.length) rows.push(note(t(goes, whom)));
        return rows;
      };
      const rows = rowsOf(rest, 'sheet.review.words');
      const headings = sheet.tier === 'full' ? (rest.headings || []).filter((a) => a && a.ref).map((a) => previewedActivity(sheet, a)).filter(headingOf) : [];
      headings.forEach((a) => rows.push(`<div class="exp-share-review-words"><span class="exp-share-muted">${app.esc(app.formatTimeRange(a.started_at, a.ended_at))}</span><p>${app.esc(a.title)}</p></div>`));
      if (headings.length) rows.push(note(t('sheet.review.headings', whom)));
      const could = rowsOf(deleted, 'sheet.deleted.title');
      if (could.length) could.unshift(note(t('sheet.deleted.why')));
      // The share is read again as the sheet opens, so this can be news here. It holds
      // too for a heading that this much of the experience doesn't show.
      let sent = sheet.pending.may_have_gone ? `<p class="exp-share-muted exp-share-sent">${app.esc(t('shared.state.review.sent', whom))}</p>` : '';
      const group = (of, heading, inside) => {
        groups.push(`<div class="exp-share-group exp-share-review" data-share-review-group="${of}">${heading ? `<span class="exp-share-inc-h">${te(heading)}</span>` : ''}${sent}${inside.join('')}</div>`);
        sent = '';
      };
      if (rows.length) group('new', 'sheet.review.heading', rows);
      if (could.length) group('deleted', 'sheet.deleted.heading', could);
      if (sent) group('sent', '', []);
    }
    for (const group of ['people', 'about']) {
      const seen = (exp.hydrated?.[group] || []).filter((p) => hasName(p) && !waiting.people.has(p.entity_id));
      if (seen.length) groups.push(`<div class="exp-share-group"><span class="exp-share-inc-h">${te(`sheet.group.${group}`)}</span>${seen.map(personRow).join('')}</div>`);
    }
    const places = (Array.isArray(exp.locations) ? exp.locations : []).filter((name) => name && !waiting.places.has(name));
    if (places.length) {
      groups.push(`<div class="exp-share-group"><span class="exp-share-inc-h">${te('sheet.group.places')}</span>${places.map(placeRow).join('')}</div>`);
    }
    if (sheet.tier !== 'overview') {
      const moments = (Array.isArray(exp.moments) ? exp.moments : []).filter((m) => !waiting.moments.has(m.id));
      if (moments.length) {
        groups.push(`<div class="exp-share-group"><span class="exp-share-inc-h">${te('sheet.group.moments')}</span>${moments.map((m) => {
          const time = app.formatTimeRange(m.started_at, m.ended_at);
          const label = `${time ? `<span class="exp-share-muted">${app.esc(time)}</span> ` : ''}${app.esc(m.summary || '')}`;
          return checkRow('moments', m.id, label, '', !sheet.mask.moments.has(m.id));
        }).join('')}</div>`);
      }
      const live = photosIn(exp);
      const photos = [];
      // One waiting for review can hold photos that were here before.
      (exp.moments || []).filter((m) => !sheet.mask.moments.has(m.id)).forEach((m) => {
        (m.media_refs || []).forEach((ref) => {
          if (live.has(ref) && !waiting.media.has(ref) && !photos.includes(ref)) photos.push(ref);
        });
      });
      if (photos.length) {
        groups.push(`<div class="exp-share-group"><span class="exp-share-inc-h">${te('sheet.group.photos')}</span>${photos.map((ref) => photoRow(sheet, ref)).join('')}<p class="exp-share-muted">${te('sheet.photo.text')}</p><p class="exp-share-muted">${te('sheet.photo.help')}</p></div>`);
      }
    }
    if (sheet.tier === 'full') {
      const acts = liveActivities(exp).filter((a) => !waiting.activities.has(refKey(a.ref, exp.primary_facet)));
      if (acts.length) {
        groups.push(`<div class="exp-share-group"><span class="exp-share-inc-h">${te('sheet.group.activities')}</span>${acts.map((a) => sheetActivityHtml(sheet, a, who || t('sheet.them'))).join('')}</div>`);
      }
    }
    return `<fieldset class="exp-share-fs"><legend>${te('sheet.with')}</legend>${sheetWithHtml(sheet)}`
      + (sheet.validation ? `<p class="exp-error" role="alert">${te('sheet.validation.pick')}</p>` : '')
      + `</fieldset>`
      + `<fieldset class="exp-share-fs"><legend>${te('sheet.tier')}</legend>${TIERS.map(tierOpt).join('')}</fieldset>`
      + `<fieldset class="exp-share-fs"><legend>${te('sheet.whats.in')}</legend><p class="exp-share-muted">${te('sheet.whats.in.help')}</p>${groups.join('')}`
      + `<p class="exp-share-muted" data-share-markup="edit-words"></p></fieldset>`;
  }

  function recipientCardHtml(sheet, masked) {
    if (!masked) {
      const entry = sheet.previews[sheet.tier];
      if (entry && entry.failed) return `<p class="exp-error" role="alert">${te('load.error')}</p>`;
      return `<p class="exp-share-muted">${te('loading')}</p>`;
    }
    const { record, mediaByRef } = masked;
    const exp = sheet.exp;
    const names = record.people || [];
    const meta = [app.formatDayHeading(exp.anchor_day), app.formatTimeRange(record.started_at, record.ended_at)];
    // Where it happened comes first, apart from the places it was only about.
    if (record.locations) meta.push(window.JournalI18n.list(record.locations));
    if (names.length) meta.push(t('preview.with', [['names', window.JournalI18n.list(names)]]));
    if (record.about) meta.push(t('meta.about', [['names', window.JournalI18n.list(record.about)]]));
    let html = `<div class="exp-share-rcard">`
      + `<h4 class="exp-share-rcard-title">${app.esc(record.title || '')}</h4>`
      + `<p class="exp-share-muted">${app.esc(meta.filter(Boolean).join(' · '))}</p>`
      + (record.summary ? `<p class="exp-share-rcard-sum">${app.esc(record.summary)}</p>` : '');
    if (record.moments) {
      html += `<ol class="exp-share-rcard-moments">${record.moments.map((m) => `<li><p>${app.esc(m.summary || '')}</p>${(m.photos || []).length
        ? `<div class="exp-share-rcard-photos">${m.photos.map((p) => `<figure class="exp-share-rcard-photo"><img class="exp-share-thumb" src="${app.esc(mediaByRef.get(p.ref).image_url)}" alt="${p.alt ? '' : te('media.photo.alt')}" loading="lazy">${p.alt ? `<figcaption>${app.esc(p.alt)}</figcaption>` : ''}</figure>`).join('')}</div>`
        : ''}</li>`).join('')}</ol>`;
    }
    if (record.activities) {
      html += `<div class="exp-share-rcard-acts"><span class="exp-share-inc-h">${te('preview.made.from')}</span><ul>${record.activities.map((a) => `<li><details class="exp-share-disclosure"><summary>${a.title ? `${app.esc(a.title)} ` : ''}<span class="exp-share-muted">${a.title ? '· ' : ''}${app.esc([app.formatTimeRange(a.started_at, a.ended_at), t('preview.parts', count(a.segments.length))].filter(Boolean).join(' · '))}</span></summary>`
        + `<ol class="exp-share-rparts">${a.segments.map((s) => `<li class="exp-share-muted">${app.esc(s.started_at ? app.formatTimeRange(s.started_at, s.ended_at) : app.formatSegmentTime(s.segment))}</li>`).join('')}</ol></details></li>`).join('')}</ul></div>`;
    }
    return `${html}</div>`;
  }

  function scopeLineHtml(sheet, masked, who) {
    if (!masked) return '';
    const r = masked.record;
    const parts = [];
    if (r.about) parts.push(t('meta.about', [['names', window.JournalI18n.list(r.about)]]));
    if (r.people) parts.push(t('scope.people', count(r.people.length)));
    if (r.locations) parts.push(t('scope.places', count(r.locations.length)));
    if (r.moments) parts.push(t('scope.moments', count(r.moments.length)));
    const photos = (r.moments || []).reduce((n, m) => n + (m.photos || []).length, 0);
    if (photos) parts.push(t('scope.photos', count(photos)));
    if (r.activities) parts.push(t('scope.activities', count(r.activities.length)));
    const sentences = [parts.length
      ? t('sheet.scope', [['name', who], ['parts', list(parts)]])
      : t('sheet.scope.only', [['name', who]])];
    const leftOut = leftOutCount(sheet.mask);
    if (leftOut) sentences.push(t('sheet.scope.left', count(leftOut)));
    // The title goes with any save, and the list that says so can be out of sight.
    if (waitsIn(sheet.pending).deleted.title) sentences.push(t('sheet.scope.deleted'));
    return `<p class="exp-share-scope">${app.esc(sentences.join(' '))}</p>`;
  }

  function sheetHtml() {
    const sheet = S.sheet;
    const head = `<header class="exp-share-sheet-head"><h2 id="exp-share-sheet-h">${te('sheet.title')}</h2>`
      + `<button type="button" class="exp-btn exp-btn--icon exp-share-target" data-share-close aria-label="${app.esc(t('action.cancel'))}" data-share-focus="close">${icon('close')}</button></header>`;
    const frame = (body, foot, compact = false) => `<div class="exp-share-scrim" data-share-close></div>`
      + `<div class="exp-share-sheet${compact ? ' exp-share-sheet--compact' : ''}" role="dialog" aria-modal="true" aria-labelledby="exp-share-sheet-h" tabindex="-1" data-share-dialog>`
      + `${head}<div class="exp-share-sheet-body" data-share-scroll>${body}</div>${foot || ''}</div>`;
    if (sheet.stopped) return frame(`<p class="exp-error" role="alert">${app.esc(sheet.stopped)}</p>`,
      `<footer class="exp-share-sheet-foot"><button type="button" class="exp-btn" data-share-close data-share-cancel>${te('action.cancel')}</button></footer>`, true);
    if (sheet.loading) return frame(`<p class="exp-share-muted">${te('loading')}</p>`, '', true);
    const status = S.status && S.status.data;
    if (status && status.signed_in === false) {
      return frame(`<div class="exp-share-signin"><h3>${te('sheet.signin.heading')}</h3><p>${te('sheet.signin.body')}</p>`
        + `${signInPanelHtml('sheet', 'sheet.signin.action')}</div>`, '', true);
    }
    const l = sheet.link ? linkById(sheet.link) : null;
    const who = l ? (l.name || l.handle) : null;
    const whoOr = who || t('sheet.them');
    const masked = maskedRecord(sheet);
    const preview = `<aside class="exp-share-preview" aria-labelledby="exp-share-preview-h">`
      + `<h3 class="exp-share-preview-h" id="exp-share-preview-h">${who ? app.esc(t('sheet.preview', [['name', who]])) : te('sheet.preview.none')}</h3>`
      + `<p class="exp-share-muted">${app.esc(t('sheet.preview.help', [['name', whoOr]]))}</p>`
      + recipientCardHtml(sheet, masked)
      + (masked ? `<details class="exp-share-raw exp-share-disclosure" data-share-record${sheet.recordOpen ? ' open' : ''}><summary data-share-focus="record">${te('sheet.preview.record')}</summary>${recordHtml(sheet)}</details>` : '')
      + `<div class="exp-share-custody"><p>${te('sheet.custody')}</p><details class="exp-share-disclosure"><summary>${te('sheet.custody.more')}</summary>`
      + `<p>${te('sheet.custody.hosts')}</p><p>${te('sheet.custody.signed')}</p><p>${te('sheet.custody.unshare')}</p></details></div>`
      + `</aside>`;
    const pane = sheet.pane === 'preview' ? 'preview' : 'choose';
    const body = `<div class="exp-share-pane-switch" role="tablist" aria-label="${app.esc(t('sheet.title'))}">`
      + `<button type="button" role="tab" class="exp-share-pane-tab" aria-selected="${pane === 'choose'}" data-share-pane="choose" data-share-focus="pane-choose">${te('sheet.pane.choose')}</button>`
      + `<button type="button" role="tab" class="exp-share-pane-tab" aria-selected="${pane === 'preview'}" data-share-pane="preview" data-share-focus="pane-preview">${te('sheet.pane.preview')}</button></div>`
      + (sheet.changed ? `<p class="exp-share-note" role="status">${te('sheet.changed.meanwhile')}</p>` : '')
      + `<div class="exp-share-cols exp-share-cols--${pane}"><form class="exp-share-controls" data-share-form novalidate>${sheetControlsHtml(sheet, who)}</form>${preview}</div>`;
    const submit = sheet.error
      ? t('sheet.action.retry')
      : (who ? t(sheet.editing ? 'sheet.submit.update' : 'sheet.submit', [['name', who]]) : t('sheet.submit.none'));
    const selected = sheet.link ? linkById(sheet.link) : null;
    const previewed = sheet.previews[sheet.tier];
    const submitDisabled = (sheet.link && (sheet.sending === sheet.link || (previewed && previewed.loading))) || (selected && selected.role === 'reader');
    const foot = `<footer class="exp-share-sheet-foot">`
      + (who ? scopeLineHtml(sheet, masked, who) : '')
      + (sheet.error ? `<p class="exp-error" role="alert">${app.esc(sheet.error)}</p>` : '')
      + `<div class="exp-share-row-actions"><button type="button" class="exp-btn exp-btn--primary" data-share-send data-share-focus="send"${submitDisabled ? ' disabled' : ''}>${app.esc(submit)}</button>`
      + `<button type="button" class="exp-btn" data-share-close data-share-cancel>${te('action.cancel')}</button></div></footer>`;
    return frame(body, foot);
  }

  async function sendShare() {
    const sheet = S.sheet;
    if (!sheet || sheet.stopped || sheet.loading) return;
    if (!sheet.link) {
      sheet.validation = true;
      renderOverlay();
      return;
    }
    if (sheet.sending === sheet.link) return;
    // What goes has to have been shown first.
    if (!maskedRecord(sheet)) {
      const { tier } = sheet;
      if (sheet.previews[tier] && sheet.previews[tier].loading) return;
      delete sheet.previews[tier];
      sheet.error = null;
      await loadPreview(tier);
      if (S.sheet !== sheet || sheet.tier !== tier || maskedRecord(sheet)) return;
      sheet.error = t('load.error');
      renderOverlay();
      return;
    }
    const { exp, link } = sheet;
    // An outstanding preview belongs to the old review, even if its
    // answer comes after this save. Ask again once we know the version.
    sheet.record = null;
    sheet.sending = link;
    sheet.error = null;
    renderOverlay();
    const body = choiceOf(sheet);
    const chosen = () => chosenIn(sheet);
    const sent = chosen();
    sheet.sent = sent;
    const listed = S.shares.get(expKeyOf(exp));
    const before = sharesFor(exp).find((s) => s.link_id === link);
    const tell = (r) => {
      const here = S.sheet === sheet;
      // Someone else may have been picked in it since.
      const open = here && !sheet.stopped && sheet.link === link;
      if (sheet.sending === link) sheet.sending = null;
      if (!r.ok) {
        const said = r.notBuilt ? t('sheet.error.send') : failText(r, t('sheet.error.send'));
        takeShares(exp, r.seen);
        if (open && (r.status === 412 || r.status === 428)) return stopReview(sheet, said);
        if (open) {
          sheet.error = said;
          sheet.editing = sharesFor(exp).some((s) => s.link_id === link && !s.removing);
        } else {
          app.notice(said, exp);
        }
        if (here) renderOverlay();
        app.renderDetail();
        return;
      }
      const name = linkName(link);
      const share = r.data && r.data.share;
      const entry = S.shares.get(expKeyOf(exp));
      if (share && entry && Array.isArray(entry.data)) {
        const at = entry.data.findIndex((s) => s.link_id === share.link_id);
        if (at >= 0) entry.data[at] = share;
        else entry.data.push(share);
      } else {
        // Read again, to show what became of it.
        S.shares.delete(expKeyOf(exp));
      }
      if (share && share.state === 'up_to_date' && share.omitted_photos > 0) {
        showToast(t('receipt.photos.omitted', [['name', name], ['count', window.JournalI18n.cardinalQuantity(share.omitted_photos)]]));
      } else if (share && share.state === 'up_to_date') {
        showToast(t(before ? 'receipt.saved' : 'receipt.shared', [['name', name]]));
      } else if (share && share.state === 'updating') {
        showToast(t('shared.state.updating.body', [['name', name]]));
      } else if (share) {
        showToast(t(share.state === 'signin' ? 'shared.state.signin.body' : 'shared.state.waiting.body'));
      }
      if (open) {
        sheet.error = null;
        sheet.editing = true;
        sheet.opened = sent;
        // Only the direct reply proves which version our save made.
        if (!r.seen && share?.share_version) sheet.version = share.share_version;
        // What was chosen since is still to be sent.
        if (chosen() === sent) S.sheet = null;
        else if (share) {
          // A row can have disappeared at save time. A second save from this
          // sheet must not count that old row as a fresh review.
          const waiting = [...(share.unfound || []), ...(share.pending?.activities || []).map((a) => a.ref)];
          const shown = listedIn(sheet);
          if (waiting.some((ref) => shown.has(refKey(ref, exp.primary_facet)))) {
            return stopReview(sheet, t('error.share.changed.review'));
          }
        }
      }
      if (here) renderOverlay();
      app.renderDetail();
    };
    tell(await change('PUT', sharesPath(exp, link), body, {
      subject: `share ${expKeyOf(exp)} ${link}`,
      kind: 'share',
      // A new share is taken back when the journal refuses it. One that was
      // there can keep its new settings, whatever the reason given, unless the
      // journal can't find what it is about.
      refused: listed && listed.data && !before ? [400, 404, 409, 412, 428] : [404, 412, 428],
      from: sharesPath(exp),
      pick: ({ shares }) => {
        const share = Array.isArray(shares) && shares.find((one) => one.link_id === link);
        return share ? { share } : null;
      },
      // One still on its way out can yet be taken back, and one that looks as
      // it did before proves nothing.
      proves: ({ share }) => share.state !== 'updating' && sameShare(share, body.tier, body.mask, exp)
        && (!before || !sameShare(before, body.tier, body.mask, exp)
          || Boolean(before.pending && body.reviewed_revision !== undefined && !share.pending)),
      late: tell,
    }));
  }

  // ── unshare and other confirms ─────────────────────────────────────────

  function confirmHtml() {
    const c = S.confirm;
    const name = c.name;
    let title = '';
    let body = '';
    let confirm = '';
    let keep = t('action.cancel');
    if (c.kind === 'unshare') {
      title = t('unshare.title', [['name', name]]);
      body = t('unshare.body');
      confirm = t('unshare.confirm');
      keep = t('unshare.keep');
    } else if (c.kind === 'member') {
      title = t('member.remove.title', [['name', name], ['group', c.group]]);
      body = t('member.remove.body');
      confirm = t('member.remove');
    }
    return `<div class="exp-share-scrim"></div>`
      + `<div class="exp-share-dialog" role="alertdialog" aria-modal="true" aria-labelledby="exp-share-cf-h" aria-describedby="exp-share-cf-b" tabindex="-1" data-share-dialog>`
      + `<h2 id="exp-share-cf-h">${app.esc(title)}</h2><p id="exp-share-cf-b">${app.esc(body)}</p>`
      + (c.error ? `<p class="exp-error" role="alert">${app.esc(c.error)}</p>` : '')
      + `<div class="exp-share-row-actions"><button type="button" class="exp-btn exp-share-danger" data-share-confirm data-share-focus="confirm">${app.esc(confirm)}</button>`
      + `<button type="button" class="exp-btn" data-share-confirm-cancel data-share-focus="keep">${app.esc(keep)}</button></div></div>`;
  }

  async function runConfirm() {
    const c = S.confirm;
    if (!c || c.busy) return;
    c.busy = true;
    const unshare = c.kind === 'unshare';
    const tell = (r) => {
      const open = S.confirm === c;
      c.busy = false;
      if (!r.ok) {
        c.error = failText(r);
        if (unshare) takeShares(c.exp, r.seen);
        else takeLinks(r.seen);
        if (open) renderOverlay();
        else app.notice(c.error, c.exp);
      } else {
        if (unshare) {
          const entry = S.shares.get(expKeyOf(c.exp));
          if (entry && entry.data) entry.data = entry.data.filter((s) => s.link_id !== c.linkId);
          showToast(t('receipt.unshared', [['name', c.name]]));
        } else {
          takeLink(r.data);
        }
        if (open) {
          S.confirm = null;
          renderOverlay();
        }
      }
      if (unshare) app.renderDetail();
      else redrawPanel();
    };
    tell(await (unshare
      ? change('DELETE', sharesPath(c.exp, c.linkId), undefined, {
        subject: `share ${expKeyOf(c.exp)} ${c.linkId}`,
        kind: 'unshare',
        // Not shared is not shared, so the same again does no harm.
        repeatable: true,
        // Not found is what a second one would be told as well: the read says.
        refused: [409],
        from: sharesPath(c.exp),
        pick: ({ shares }) => (Array.isArray(shares) && !shares.some((s) => s.link_id === c.linkId) ? {} : null),
        late: tell,
      })
      : change('DELETE', `/links/${encodeURIComponent(c.linkId)}/members/${encodeURIComponent(c.handle)}`, undefined, {
        subject: `member ${c.linkId} ${c.handle}`,
        kind: 'remove-member',
        refused: [409],
        from: '/links',
        pick: (read) => {
          const link = linksIn(read).find((l) => l.id === c.linkId && !hasMember(l, c.handle));
          return link ? { link } : null;
        },
        late: tell,
      })));
  }

  // ── toast ──────────────────────────────────────────────────────────────

  function showToast(text) {
    S.toast = text;
    renderToast();
  }

  function renderToast() {
    let el = root && root.querySelector('[data-share-toast]');
    if (!root) return;
    if (!el) {
      el = document.createElement('div');
      el.className = 'exp-share-toast';
      el.setAttribute('role', 'status');
      el.setAttribute('data-share-toast', '');
      root.appendChild(el);
    }
    el.hidden = !S.toast;
    el.innerHTML = S.toast
      ? `<span>${app.esc(S.toast)}</span><button type="button" class="exp-btn exp-btn--quiet exp-share-target" data-share-toast-done>${te('action.done')}</button>`
      : '';
  }

  // ── overlay rendering ──────────────────────────────────────────────────

  function fillMarkup(scope) {
    scope.querySelectorAll('[data-share-markup="edit-words"]').forEach((el) => {
      const button = document.createElement('button');
      button.type = 'button';
      button.className = 'exp-link-btn';
      button.setAttribute('data-share-edit', '');
      button.setAttribute('data-share-close', '');
      el.replaceChildren(...window.JournalI18n.renderMarkup(
        'journal.window.facets.experiences.sheet.edit.words', [], { elements: { edit: button } },
      ));
    });
  }

  // Runs `draw`, which replaces what `area` holds. A section the owner opened
  // stays open while `what` is still what `area` shows, and the control they
  // were on, which it gives back, keeps the focus.
  const drawn = new WeakMap();
  function redraw(area, what, draw) {
    const sections = () => [...area.querySelectorAll('details')];
    const title = (section) => section.querySelector('summary')?.textContent;
    const same = (drawn.get(area) || []).every((one, i) => one === what[i]);
    const opened = same ? sections().filter((section) => section.open).map(title) : [];
    const kept = app.keepFocus(area, draw);
    drawn.set(area, what);
    sections().forEach((section) => { if (opened.includes(title(section))) section.open = true; });
    return kept;
  }

  function renderOverlay(focusFirst) {
    if (!overlay) return;
    const scrollers = () => [...overlay.querySelectorAll('[data-share-dialog], [data-share-scroll]')];
    const scrolled = scrollers().map((el) => el.scrollTop);
    let html = '';
    if (S.sheet) html += sheetHtml();
    if (S.join) html += joinHtml();
    if (S.confirm) html += confirmHtml();
    const kept = redraw(overlay, [S.sheet, S.join, S.confirm], () => { overlay.innerHTML = html; });
    overlay.hidden = !html;
    if (!html) {
      window.ConveyModalLayer?.reconcile?.({ restore: false });
      return;
    }
    placeOverlay();
    window.ConveyModalLayer?.reconcile?.({ restore: false });
    fillMarkup(overlay);
    scrollers().forEach((el, i) => { el.scrollTop = scrolled[i] || 0; });
    const dialogs = overlay.querySelectorAll('[data-share-dialog]');
    const top = dialogs[dialogs.length - 1];
    if (!top?.contains(kept) && (focusFirst || !top?.contains(document.activeElement))) {
      (top?.querySelector('[data-share-focus="keep"], [data-share-focus="join-go"], [data-share-focus="join-open"], [data-share-focus^="signin-where-"], [data-share-focus^="signin-paste-"], [data-share-focus="close"]') || top)?.focus();
    }
  }

  // The overlay covers the full viewport so the scrim dims the left rail and
  // bottom dock consistently with the rest of the shell's managed dialogs.
  function placeOverlay() {
    if (!overlay || overlay.hidden) return;
    overlay.style.removeProperty('--exp-share-left');
    overlay.style.removeProperty('--exp-share-top');
    overlay.style.removeProperty('--exp-share-width');
    overlay.style.removeProperty('--exp-share-height');
  }

  function trapFocus(e) {
    const dialogs = overlay ? overlay.querySelectorAll('[data-share-dialog]') : [];
    const top = dialogs[dialogs.length - 1];
    if (!top) return;
    const focusable = [...top.querySelectorAll('button:not([disabled]), [href], input:not([disabled]), select, textarea, summary, [tabindex]:not([tabindex="-1"])')]
      .filter((el) => el.offsetParent !== null || el === document.activeElement);
    if (!focusable.length) return;
    const first = focusable[0];
    const last = focusable[focusable.length - 1];
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault();
      last.focus();
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault();
      first.focus();
    }
  }

  // ── tabs: yours, shared with you, people and groups ────────────────────

  function renderTabs() {
    if (!tabBar) return;
    const tabs = [['yours', 'tab.yours'], ['received', 'tab.received'], ['people', 'tab.people']];
    tabBar.innerHTML = tabs.map(([id, key]) => `<button type="button" role="tab" class="exp-share-tab" id="exp-share-tab-${id}" aria-selected="${S.tab === id}" aria-controls="${id === 'yours' ? 'exp-share-yours' : 'exp-share-panel'}" tabindex="${S.tab === id ? '0' : '-1'}" data-share-tab="${id}">${te(key)}</button>`).join('');
  }

  function selectTab(id, focus) {
    if (S.sheet || S.confirm) {
      S.sheet = null;
      S.confirm = null;
      renderOverlay();
    }
    S.tab = id;
    root.classList.toggle('exp-shell--share-tab', id !== 'yours');
    renderTabs();
    panel.hidden = id === 'yours';
    if (id !== 'yours') {
      panel.setAttribute('aria-labelledby', `exp-share-tab-${id}`);
      renderPanel();
      if (id === 'received' && (!S.received || S.received.failed)) loadReceived().then(redrawPanel);
      if (id === 'people') Promise.all([loadStatus(), loadLinks()]).then(redrawPanel);
    }
    if (focus) tabBar.querySelector(`[data-share-tab="${id}"]`)?.focus();
  }

  function renderPanel() {
    if (!panel || S.tab === 'yours') return;
    redraw(panel, [S.tab, S.flow, S.peopleSel, S.recvSel], () => {
      panel.innerHTML = S.tab === 'received' ? receivedHtml() : peopleHtml();
    });
  }

  // After a read, or an answer to something else: the field the owner is typing
  // in stays as it is, with all that is around it.
  function redrawPanel() {
    const field = document.activeElement;
    if (field?.tagName !== 'INPUT' || field.type === 'checkbox' || !panel?.contains(field)) renderPanel();
  }

  // ── shared with you ────────────────────────────────────────────────────

  function receivedHtml() {
    const r = S.received;
    if (!r) return `<p class="exp-share-muted exp-share-pad">${te('loading')}</p>`;
    if (r.notBuilt) return `<p class="exp-share-note exp-share-pad">${te('received.unbuilt')}</p>`;
    if (r.failed) return `<p class="exp-error exp-share-pad" role="alert">${te('load.error')}</p>`;
    const items = r.data.items;
    if (!items.length) {
      return `<div class="exp-empty-card exp-share-pad"><h2 class="exp-empty-heading">${te('received.empty.heading')}</h2><p class="exp-empty-body">${te('received.empty.body')}</p></div>`;
    }
    const sel = items.find((it) => it.id === S.recvSel) || null;
    const cards = items.map((it) => {
      const by = [t('cue.shared.by', [['name', it.by?.name || it.by?.handle || '']])];
      if (it.group) by.push(t('received.from.group', [['group', it.group]]));
      const meta = [rangeOf(it.started_at, it.ended_at), t('meta.moments.count', count((it.moments || []).length))].filter(Boolean);
      return `<button type="button" class="exp-card${sel === it ? ' exp-card--selected' : ''}" aria-pressed="${sel === it}" data-share-recv="${app.esc(it.id)}" data-share-focus="recv-${app.esc(it.id)}">`
        + `<span class="exp-card-top">${avatar(it.by?.name)}<span>${app.esc(by.join(' · '))}</span></span>`
        + `<span class="exp-card-title">${app.esc(it.title || dayOf(it.started_at))}</span>`
        + `<span class="exp-card-summary">${app.esc(it.summary || '')}</span>`
        + `<span class="exp-card-foot">${app.esc(meta.join(' · '))}</span></button>`;
    }).join('');
    return `<div class="exp-share-split${sel ? ' exp-share-split--open' : ''}"><div class="exp-share-list">${cards}</div>`
      + `<div class="exp-share-detail">${sel ? receivedDetailHtml(sel, r.data.access_lost) : `<div class="exp-detail-placeholder">${te('detail.placeholder')}</div>`}</div></div>`;
  }

  function receivedDetailHtml(it, accessLost) {
    const name = it.by?.name || it.by?.handle || '';
    const lost = accessLost.includes(it.link_id);
    const moments = Array.isArray(it.moments) ? it.moments : [];
    const made = Array.isArray(it.made_from) ? it.made_from : [];
    const saysAnything = made.some((a) => a.summary || (a.segments || []).some((s) => s.summary));
    // Where it happened comes first, apart from the places it was only about.
    const context = [
      it.locations?.length && window.JournalI18n.list(it.locations),
      it.people?.length && t('meta.with', [['people', window.JournalI18n.list(it.people)]]),
      it.about?.length && t('meta.about', [['names', window.JournalI18n.list(it.about)]]),
    ].filter(Boolean);
    let html = `<article class="exp-share-recv" aria-labelledby="exp-share-recv-h">`
      + `<button type="button" class="exp-btn exp-btn--sm exp-back-btn exp-share-target" data-share-recv-back>← ${te('action.back.to.list')}</button>`
      + `<div class="exp-share-by">${avatar(name)}<div><strong>${app.esc(t('cue.shared.by', [['name', name]]))}</strong>`
      + (it.group ? `<span class="exp-share-muted"> · ${app.esc(t('received.from.group', [['group', it.group]]))}</span>` : '')
      + `</div></div>`
      + (lost ? `<div class="exp-status-banner exp-status-banner--hidden" role="status">${app.esc(t('received.lost', [['name', name]]))}</div>` : '')
      + `<p class="exp-detail-meta">${app.esc([dayOf(it.started_at), rangeOf(it.started_at, it.ended_at)].filter(Boolean).join(' · '))}</p>`
      + `<h2 class="exp-detail-title" id="exp-share-recv-h">${app.esc(it.title || dayOf(it.started_at))}</h2>`
      + (context.length ? `<div class="exp-detail-context">${context.map((line) => `<span>${app.esc(line)}</span>`).join('')}</div>` : '')
      + (it.summary ? `<p class="exp-summary">${app.esc(it.summary)}</p>` : '');
    if (moments.length) {
      html += `<section class="exp-section"><h3 class="exp-section-heading">${te('heading.moments')}</h3><ol class="exp-moments-list">${moments.map((m) => `<li class="exp-moment">`
        + `<span class="exp-moment-time">${app.esc(timeOf(m.started_at))}</span><p class="exp-moment-text">${app.esc(m.summary || '')}</p>`
        + ((m.media || []).length ? `<div class="exp-media-grid">${m.media.map((p) => p.url ? `<div class="exp-media-card"><img class="exp-media-thumb" src="${app.esc(p.url)}" alt="${app.esc(p.alt || t('media.photo.alt'))}" loading="lazy"></div>` : `<span>${app.esc(p.alt || t('media.photo.alt'))}</span>`).join('')}</div>` : '')
        + `</li>`).join('')}</ol></section>`;
    }
    if (made.length) {
      html += `<details class="exp-provenance"><summary class="exp-provenance-summary">${te('provenance.summary', count(made.length))}</summary><div class="exp-provenance-body">`
        + made.map((a) => `<div class="exp-prov-card"><h4 class="exp-prov-title">${app.esc(a.title || '')}</h4>`
          + (a.summary ? `<p class="exp-prov-desc">${app.esc(a.summary)}</p>` : '')
          + `<p class="exp-share-muted">${app.esc([rangeOf(a.started_at, a.ended_at), t('preview.parts', count((a.segments || []).length))].filter(Boolean).join(' · '))}</p>`
          + `<ul class="exp-ev-list">${(a.segments || []).map((s) => `<li class="exp-ev-row"><span>${app.esc(rangeOf(s.started_at, s.ended_at))}</span>${s.summary ? `<p class="exp-ev-summary">${app.esc(s.summary)}</p>` : ''}</li>`).join('')}</ul></div>`).join('')
        + (saysAnything ? '' : `<p class="exp-helper">${app.esc(t('received.made.from.help', [['name', name]]))}</p>`)
        + `</div></details>`;
    }
    html += `<div class="exp-share-recv-foot"><p>${app.esc(t('received.footer', [['name', name]]))}</p><p>${te('received.private')}</p>`
      + `<p class="exp-share-muted">${te('received.no.reshare')}</p>`
      + `<div><button type="button" class="exp-btn" data-share-recv-hide="${app.esc(it.id)}">${te('action.hide')}</button></div></div>`;
    return `${html}</article>`;
  }

  async function hideReceived(id) {
    const tell = (r) => {
      if (!r.ok) {
        showToast(failText(r));
        return;
      }
      if (S.received && S.received.data) {
        S.received.data.items = S.received.data.items.filter((it) => it.id !== id);
      }
      if (S.recvSel === id) S.recvSel = null;
      redrawPanel();
    };
    tell(await change('POST', `/received/${encodeURIComponent(id)}/hide`, {}, {
      subject: `received ${id}`,
      kind: 'hide-received',
      repeatable: true,
      refused: [404],
      from: '/received?limit=30',
      // A full page can have lost it to a newer one.
      pick: ({ items }) => (Array.isArray(items) && items.length < 30 && !items.some((it) => it.id === id) ? {} : null),
      late: tell,
    }));
  }

  // ── people and groups ──────────────────────────────────────────────────

  function accountHtml() {
    const st = S.status.data;
    if (!st.signed_in) {
      return `<section class="exp-share-acct" id="exp-share-acct"><h2 class="exp-share-sec-h">${te('people.account')}</h2><p>${te('people.account.none')}</p>`
        + `${signInPanelHtml('people', 'people.account.signin')}</section>`;
    }
    return `<section class="exp-share-acct" id="exp-share-acct"><h2 class="exp-share-sec-h">${te('people.account')}</h2>`
      + `<p><strong>${app.esc(t('people.account.signed', [['handle', st.handle || '']]))}</strong></p>`
      + (st.renew_by ? `<p class="exp-share-muted">${app.esc(t('people.account.renew', [['date', dateOf(st.renew_by)]]))}</p>` : '')
      + signInPanelHtml('people', 'people.account.signin')
      + `<div class="exp-share-row-actions"><button type="button" class="exp-btn exp-btn--quiet exp-share-target" data-share-signout>${te('people.account.signout')}</button></div></section>`;
  }

  function linkRowHtml(l) {
    const on = S.peopleSel === l.id && !S.flow;
    const sent = Number(l.sent) || 0;
    const got = Number(l.received) || 0;
    let meta;
    if (l.kind === 'group') {
      const people = (l.members || []).length + 1;
      meta = t('people.row.counts.members', [
        ['people_quantity', window.JournalI18n.cardinalQuantity(people)], ['people', String(people)],
        ['sent_quantity', window.JournalI18n.cardinalQuantity(sent)], ['sent', String(sent)],
      ]);
    }
    else if (l.invited_at && !sent && !got) meta = t('people.row.invited', [['date', dateOf(l.invited_at)]]);
    else {
      meta = t('people.row.counts.both', [
        ['sent_quantity', window.JournalI18n.cardinalQuantity(sent)], ['sent', String(sent)],
        ['got_quantity', window.JournalI18n.cardinalQuantity(got)], ['got', String(got)],
      ]);
    }
    const parts = l.kind === 'person' && l.handle ? [l.handle, meta] : [meta];
    return `<li><button type="button" class="exp-share-lrow${on ? ' exp-share-lrow--on' : ''}" aria-pressed="${on}" data-share-link="${app.esc(l.id)}" data-share-focus="link-${app.esc(l.id)}">`
      + avatar(l.name || l.handle)
      + `<span class="exp-share-pick-main"><span class="exp-share-pick-name">${app.esc(l.name || l.handle || '')}</span><span class="exp-share-muted">${app.esc(parts.join(' · '))}</span></span></button></li>`;
  }

  function peopleHtml() {
    if (!S.status || !S.links) return `<p class="exp-share-muted exp-share-pad">${te('loading')}</p>`;
    if (S.status.notBuilt || S.links.notBuilt) return `<p class="exp-share-note exp-share-pad">${te('people.unbuilt')}</p>`;
    if (S.status.failed || S.links.failed) return `<p class="exp-error exp-share-pad" role="alert">${app.esc(S.status.reason || t('load.error'))}</p>`;
    const links = S.links.data;
    const signedIn = Boolean(S.status.data && S.status.data.signed_in);
    const people = links.filter((l) => l.kind !== 'group');
    const groups = links.filter((l) => l.kind === 'group');
    const signInHint = !signedIn
      ? `<p class="exp-share-muted">${te('people.signin.required')}</p>`
      : '';
    const listHtml = accountHtml()
      + signInHint
      + `<section><div class="exp-share-sec-row"><h2 class="exp-share-sec-h">${te('people.people')}</h2><button type="button" class="exp-btn exp-btn--sm exp-share-target" data-share-flow="person"${signedIn ? '' : ' disabled'}>${te('people.link.person')}</button></div>`
      + (people.length ? `<ul class="exp-share-lrows">${people.map(linkRowHtml).join('')}</ul>` : `<p class="exp-share-muted">${te('people.empty.people')}</p>`)
      + `</section><section><div class="exp-share-sec-row"><h2 class="exp-share-sec-h">${te('people.groups')}</h2><button type="button" class="exp-btn exp-btn--sm exp-share-target" data-share-flow="group"${signedIn ? '' : ' disabled'}>${te('people.start.group')}</button></div>`
      + (groups.length ? `<ul class="exp-share-lrows">${groups.map(linkRowHtml).join('')}</ul>` : `<p class="exp-share-muted">${te('people.empty.groups')}</p>`)
      + `</section><section><button type="button" class="exp-btn exp-btn--sm exp-share-target" data-share-flow="join">${te('people.join.invite')}</button></section>`;
    const open = Boolean(S.flow || linkById(S.peopleSel));
    return `<div class="exp-share-split${open ? ' exp-share-split--open' : ''}"><div class="exp-share-list">${listHtml}</div><div class="exp-share-detail">${linkDetailHtml()}</div></div>`;
  }

  function inviteHtml(l, invite, headed = true) {
    const heading = headed
      ? `<h3 class="exp-share-sec-h" id="exp-share-invite-h">${app.esc(t('invite.heading', [['name', l.name || l.handle || '']]))}</h3>`
      : '';
    return `<section class="exp-share-invite"${headed ? ' aria-labelledby="exp-share-invite-h"' : ''}>`
      + heading
      + `<p>${te('invite.body')}</p>`
      + `<div class="exp-share-invite-link"><code>${app.esc(invite.url || '')}</code><button type="button" class="exp-btn exp-btn--sm exp-share-target" data-share-copy="${app.esc(invite.url || '')}">${te('invite.copy')}</button></div>`
      + `<p class="exp-share-muted">${te('invite.privacy')}</p>`
      + (invite.space_ref ? `<details class="exp-share-disclosure"><summary>${te('invite.more')}</summary><p>${te('invite.more.body')}</p><code class="exp-share-raw-ref">${app.esc(invite.space_ref)}</code></details>` : '')
      + `</section>`;
  }

  function linkDetailHtml() {
    if (S.flow) return flowHtml();
    const l = linkById(S.peopleSel);
    if (!l) {
      const hasLinks = Boolean(S.links && Array.isArray(S.links.data) && S.links.data.length > 0);
      return `<div class="exp-detail-placeholder">${te(hasLinks ? 'people.detail.placeholder' : 'people.empty.detail')}</div>`;
    }
    const isGroup = l.kind === 'group';
    const owner = S.status && S.status.data;
    const canManage = isGroup && l.role === 'authority';
    const members = Array.isArray(l.members) ? l.members : [];
    let roster = '';
    if (isGroup && owner && owner.handle) {
      roster += `<li class="exp-share-mrow">${avatar(owner.handle)}<span class="exp-share-pick-main"><span>${app.esc(owner.handle)} <span class="exp-share-muted">(${te('member.you')})</span></span></span><span class="exp-share-muted">${te(l.role === 'reader' ? 'member.can.see' : 'member.can.share')}</span></li>`;
    }
    roster += members.map((m) => `<li class="exp-share-mrow">${avatar(m.name || m.handle)}<span class="exp-share-pick-main"><span>${app.esc(m.name || m.handle || '')}</span><span class="exp-share-muted">${app.esc(m.handle || '')}</span></span>`
      + `<span class="exp-share-muted">${te(m.can_share ? 'member.can.share' : 'member.can.see')}</span>`
      + (canManage ? `<button type="button" class="exp-btn exp-btn--quiet exp-share-target" data-share-member-remove="${app.esc(m.handle || '')}" data-share-member-name="${app.esc(String(m.name || m.handle || '').split(/\s+/)[0])}">${te('member.remove')}</button>` : '')
      + `</li>`).join('');
    const sent = Number(l.sent) || 0;
    const got = Number(l.received) || 0;
    const invite = l.invite || S.invites.get(l.id);
    let html = `<article class="exp-share-link" aria-labelledby="exp-share-link-h">`
      + `<button type="button" class="exp-btn exp-btn--sm exp-back-btn exp-share-target" data-share-link-back>← ${te('action.back.to.list')}</button>`
      + `<div class="exp-share-by">${avatar(l.name || l.handle, 'exp-share-av--lg')}<div><h2 class="exp-detail-title" id="exp-share-link-h">${app.esc(l.name || l.handle || '')}</h2>`
      + (!isGroup && l.handle ? `<p class="exp-share-muted">${app.esc(l.handle)}</p>` : '')
      + `</div></div>`
      + `<h3 class="exp-section-heading">${te('member.heading')}</h3><ul class="exp-share-mrows">${roster}</ul>`;
    if (canManage) {
      html += `<form class="exp-share-form" data-share-member-form>`
        + `<label class="exp-label" for="exp-share-member-add">${te('group.add')}</label>`
        + `<div class="exp-share-input-row"><input id="exp-share-member-add" class="exp-input" name="handle" autocomplete="off" value="${app.esc(S.adding.get(l.id) || '')}" placeholder="${app.esc(t('link.handle.placeholder'))}">`
        + `<button type="submit" class="exp-btn">${te('member.add')}</button></div>`
        + `<p class="exp-share-muted">${te('member.add.help')}</p></form>`;
    }
    if (invite) {
      if (l.invited_at && !sent && !got) html += inviteHtml(l, invite);
      else html += `<details class="exp-share-disclosure"${S.inviteOpen === l.id ? ' open' : ''}><summary>${app.esc(t('invite.heading', [['name', l.name || l.handle || '']]))}</summary>${inviteHtml(l, invite, false)}</details>`;
    }
    if (!sent) {
      html += `<h3 class="exp-section-heading">${te('link.shared.list')}</h3><p class="exp-share-muted">${te('link.shared.none')}</p>`;
    }
    let danger;
    let dangerBody;
    let action;
    if (!isGroup) {
      danger = t('link.unlink', [['name', l.name || l.handle || '']]);
      dangerBody = t('link.unlink.body', [['name', l.name || l.handle || '']]);
      action = 'unlink';
    } else if (l.role === 'authority') {
      danger = t('link.close.group');
      dangerBody = t('link.close.group.body');
      action = 'close';
    } else {
      danger = t('link.leave.group');
      dangerBody = t('link.leave.group.body');
      action = 'leave';
    }
    html += `<details class="exp-share-danger-zone exp-share-disclosure"><summary>${app.esc(danger)}</summary><p>${app.esc(dangerBody)}</p>`
      + `<button type="button" class="exp-btn exp-share-danger" data-share-link-end="${action}">${app.esc(danger)}</button></details>`;
    return `${html}</article>`;
  }

  function flowHtml() {
    const f = S.flow;
    if (f.done) {
      const l = linkById(f.done) || f.link;
      const invite = (l && l.invite) || S.invites.get(f.done);
      return `<article class="exp-share-link">`
        + `<div class="exp-share-by">${avatar(l.name || l.handle, 'exp-share-av--lg')}<div><h2 class="exp-detail-title">${app.esc(l.name || l.handle || '')}</h2>`
        + (l.handle ? `<p class="exp-share-muted">${app.esc(l.handle)}</p>` : '') + `</div></div>`
        + (invite ? inviteHtml(l, invite) : '')
        + `<div class="exp-share-row-actions">`
        + (f.returnTo ? `<button type="button" class="exp-btn exp-btn--primary" data-share-return-to-sheet>${app.esc(t('invite.back', [['title', f.returnTo.title || '']]))}</button>` : '')
        + `<button type="button" class="exp-btn" data-share-flow-close>${te('action.done')}</button></div></article>`;
    }
    if (f.kind === 'join') {
      return `<article class="exp-share-link"><h2 class="exp-detail-title">${te('people.join.invite')}</h2>`
        + `<form class="exp-share-form" data-share-join-form novalidate>`
        + `<label class="exp-label" for="exp-share-join-ref">${te('join.paste.label')}</label>`
        + `<input id="exp-share-join-ref" class="exp-input" name="ref" autocomplete="off" autocapitalize="none" spellcheck="false" value="${app.esc(f.ref || '')}" aria-describedby="exp-share-join-ref-help${f.error ? ' exp-share-join-ref-error' : ''}"${f.error ? ' aria-invalid="true"' : ''} data-share-focus="join-ref" data-share-join-ref>`
        + `<p class="exp-share-muted" id="exp-share-join-ref-help">${te('join.paste.help')}</p>`
        + (f.error ? `<p class="exp-error" id="exp-share-join-ref-error" role="alert">${app.esc(f.error)}</p>` : '')
        + `<div class="exp-share-row-actions"><button type="submit" class="exp-btn exp-btn--primary">${te('join.paste.open')}</button>`
        + `<button type="button" class="exp-btn" data-share-flow-close>${te('action.cancel')}</button></div></form></article>`;
    }
    if (f.kind === 'group') {
      return `<article class="exp-share-link"><h2 class="exp-detail-title">${te('group.title')}</h2>`
        + `<form class="exp-share-form" data-share-group-form>`
        + `<label class="exp-label" for="exp-share-gname">${te('group.name')}</label>`
        + `<input id="exp-share-gname" class="exp-input" name="name" required value="${app.esc(f.name || '')}" data-share-focus="gname">`
        + `<p class="exp-share-muted">${te('group.name.help')}</p>`
        + `<label class="exp-label" for="exp-share-gadd">${te('group.add')}</label>`
        + `<div class="exp-share-input-row"><input id="exp-share-gadd" class="exp-input" name="handle" autocomplete="off" value="${app.esc(f.adding)}" placeholder="${app.esc(t('link.handle.placeholder'))}" data-share-focus="gadd">`
        + `<button type="button" class="exp-btn" data-share-group-add data-share-focus="gadd-btn"${f.busy ? ' disabled' : ''}>${te('member.add')}</button></div>`
        + `<p class="exp-share-muted">${te('member.add.help')}</p>`
        + (f.handles.length ? `<ul class="exp-share-mrows">${f.handles.map((h, i) => `<li class="exp-share-mrow">${avatar(h)}<span class="exp-share-pick-main"><span>${app.esc(h)}</span></span><button type="button" class="exp-btn exp-btn--quiet exp-share-target" data-share-group-drop="${i}"${f.busy ? ' disabled' : ''}>${te('member.remove')}</button></li>`).join('')}</ul>` : '')
        + `<p class="exp-share-muted">${te('group.roster.note')}</p>`
        + (f.error ? `<p class="exp-error" role="alert">${app.esc(f.error)}</p>` : '')
        + `<div class="exp-share-row-actions"><button type="submit" class="exp-btn exp-btn--primary"${f.busy ? ' disabled' : ''}>${te('group.submit')}</button>`
        + `<button type="button" class="exp-btn" data-share-flow-close>${te('action.cancel')}</button></div></form></article>`;
    }
    return `<article class="exp-share-link"><h2 class="exp-detail-title">${te('link.title')}</h2>`
      + `<form class="exp-share-form" data-share-person-form>`
      + `<label class="exp-label" for="exp-share-handle">${te('link.handle')}</label>`
      + `<input id="exp-share-handle" class="exp-input" name="handle" required autocomplete="off" value="${app.esc(f.handle || '')}" placeholder="${app.esc(t('link.handle.placeholder'))}" aria-describedby="exp-share-handle-help" data-share-focus="handle">`
      + `<p class="exp-share-muted" id="exp-share-handle-help">${te('link.handle.help')}</p>`
      + (f.error ? `<p class="exp-error" role="alert">${app.esc(f.error)}</p>` : '')
      + `<label class="exp-check-row"><input type="checkbox" name="share_back"${f.shareBack ? ' checked' : ''}><span><span>${te('link.shareback')}</span><span class="exp-share-muted exp-share-block">${te('link.shareback.help')}</span></span></label>`
      + `<div class="exp-share-row-actions"><button type="submit" class="exp-btn exp-btn--primary"${f.busy ? ' disabled' : ''}>${te('link.title')}</button>`
      + `<button type="button" class="exp-btn" data-share-flow-close>${te('action.cancel')}</button></div></form></article>`;
  }

  function replaceLink(link) {
    if (!S.links || !Array.isArray(S.links.data) || !link) return;
    const at = S.links.data.findIndex((l) => l.id === link.id);
    if (at >= 0) S.links.data[at] = link;
    else S.links.data.push(link);
  }

  // The link a change made or changed. An answer that doesn't say what it is
  // has the links read again, for `draw`.
  function takeLink(data, draw = redrawPanel) {
    const link = (data && data.link) || null;
    if (!link) loadLinks(true).then(draw);
    replaceLink(link);
    if (link && data.invite) S.invites.set(link.id, data.invite);
    return link;
  }

  function startFlow(kind, returnTo) {
    S.flow = { kind, handle: '', ref: '', shareBack: true, name: '', adding: '', handles: [], error: null, busy: false, returnTo: returnTo || null };
    if (S.tab !== 'people') selectTab('people');
    else renderPanel();
    panel.querySelector({ group: '#exp-share-gname', join: '#exp-share-join-ref' }[kind] || '#exp-share-handle')?.focus();
  }

  async function submitPerson(form) {
    const f = S.flow;
    const handle = String(form.elements.handle.value || '').trim().replace(/^@/, '');
    f.handle = handle;
    f.shareBack = Boolean(form.elements.share_back.checked);
    if (!handle) {
      form.elements.handle.focus();
      return;
    }
    f.busy = true;
    f.error = null;
    renderPanel();
    const known = new Set(((S.links && S.links.data) || []).map((l) => l.id));
    const tell = tellFlow(f, typedIn(f), (r) => (r.status === 404 ? t('link.notfound', [['handle', handle]]) : null));
    tell(await change('POST', '/links/person', { handle, share_back: f.shareBack }, {
      subject: `link ${handle}`,
      kind: 'link',
      refused: [400, 404, 409],
      from: '/links',
      pick: (read) => {
        const link = linksIn(read).find((l) => l.kind !== 'group' && (sameHandle(l.handle, handle) || hasMember(l, handle)));
        return link ? { link } : null;
      },
      proves: ({ link }) => !known.has(link.id),
      late: tell,
    }));
  }

  const typedIn = ({ handle, shareBack, name, adding, handles }) => JSON.stringify({ handle, shareBack, name, adding, handles });

  // What became of a new link, said in the form it was asked for in. `sent` is
  // what was typed there then: with something else in it by now, it stays.
  function tellFlow(f, sent, fallback) {
    return (r) => {
      f.busy = false;
      const open = S.flow === f && S.tab === 'people';
      if (r.ok) {
        f.error = null;
        const link = takeLink(r.data);
        if (link) showToast(t('receipt.linked', [['name', link.name || link.handle || '']]));
        // A group is made only once: who is being named goes on in its own form.
        if (S.flow === f && f.kind === 'group' && link && f.adding) S.adding.set(link.id, f.adding);
        if (S.flow === f && (f.kind === 'group' || typedIn(f) === sent)) finishFlow(f, link);
      } else {
        f.error = failText(r, fallback(r));
        takeLinks(r.seen);
        if (!open) app.notice(f.error);
      }
      if (open) renderPanel();
      else redrawPanel();
    };
  }

  async function submitGroup(form) {
    const f = S.flow;
    f.name = String(form.elements.name.value || '').trim();
    if (!f.name) {
      form.elements.name.focus();
      return;
    }
    f.busy = true;
    f.error = null;
    renderPanel();
    const known = new Set(((S.links && S.links.data) || []).map((l) => l.id));
    const { name, handles } = f;
    const tell = tellFlow(f, typedIn(f), () => null);
    tell(await change('POST', '/links/group', { name, handles }, {
      subject: `group ${name}`,
      kind: 'group',
      refused: [400, 404, 409],
      from: '/links',
      pick: (read) => {
        const link = linksIn(read).find((l) => !known.has(l.id) && l.name === name && handles.every((one) => hasMember(l, one)));
        return link ? { link } : null;
      },
      late: tell,
    }));
  }

  function finishFlow(f, link) {
    // It was made, but there is nothing to show of it until the links are read.
    if (!link) {
      S.flow = null;
      return;
    }
    f.done = link.id;
    f.link = link;
    S.peopleSel = link.id;
  }

  async function addMembers(form) {
    const l = linkById(S.peopleSel);
    const typed = String(form.elements.handle.value || '');
    const handle = typed.trim().replace(/^@/, '');
    if (!l || !handle) return;
    S.adding.set(l.id, typed);
    const tell = (r) => {
      if (!r.ok) {
        showToast(failText(r, r.status === 404 ? t('link.notfound', [['handle', handle]]) : null));
        return;
      }
      if (S.adding.get(l.id) === typed) S.adding.delete(l.id);
      const draw = S.peopleSel === l.id && !S.flow ? renderPanel : redrawPanel;
      if (takeLink(r.data, draw)) S.inviteOpen = l.id;
      draw();
    };
    tell(await change('POST', `/links/${encodeURIComponent(l.id)}/members`, { handles: [handle] }, {
      subject: `member ${l.id} ${handle}`,
      kind: 'add-member',
      refused: [400, 404, 409],
      from: '/links',
      pick: (read) => {
        const link = linksIn(read).find((one) => one.id === l.id && hasMember(one, handle));
        return link ? { link } : null;
      },
      late: tell,
    }));
  }

  async function endLink(action) {
    const l = linkById(S.peopleSel);
    if (!l) return;
    const tell = (r) => {
      if (!r.ok) {
        showToast(failText(r));
        return;
      }
      if (S.links && S.links.data) S.links.data = S.links.data.filter((x) => x.id !== l.id);
      const shown = S.peopleSel === l.id && !S.flow;
      if (S.peopleSel === l.id) S.peopleSel = null;
      S.shares.clear();
      // What they shared goes with the link, so the list of it is read again.
      S.received = null;
      if (S.tab === 'received') loadReceived().then(redrawPanel);
      if (shown) renderPanel();
      else redrawPanel();
      app.renderDetail();
    };
    const path = `/links/${encodeURIComponent(l.id)}`;
    tell(await change(action === 'leave' ? 'POST' : 'DELETE', action === 'leave' ? `${path}/leave` : path, action === 'leave' ? {} : undefined, {
      subject: `link ${l.id}`,
      kind: 'end-link',
      refused: [409],
      from: '/links',
      pick: ({ links }) => (Array.isArray(links) && !links.some((one) => one.id === l.id) ? {} : null),
      late: tell,
    }));
  }

  // ── sign in with Atmosphere ────────────────────────────────────────────

  // Its own form is drawn again whatever is being typed in it, and no other.
  function repaintSignin() {
    renderOverlay();
    if (document.activeElement?.closest('[data-share-signin-form], [data-share-signin-paste]')) renderPanel();
    else redrawPanel();
  }

  function signInPanelHtml(where, actionKey) {
    const si = S.signin;
    const id = `exp-share-signin-${where}`;
    if (si.phase === 'waiting' || si.phase === 'paste' || si.phase === 'finishing') {
      const busy = si.phase === 'finishing';
      // The paste fallback: the way to finish when the sign-in page ran on
      // another computer. While this computer may still hear back, it waits
      // behind a disclosure; when pasting is the only way, it is open.
      const paste = `<form class="exp-share-form" data-share-signin-paste novalidate>`
        + `<p class="exp-share-muted" id="${id}-paste-help">${te('signin.paste.body')}</p>`
        + `<label class="exp-label" for="${id}-paste">${te('signin.paste.label')}</label>`
        + `<input id="${id}-paste" class="exp-input" name="callback" autocomplete="off" autocapitalize="none" spellcheck="false" value="${app.esc(si.paste)}" aria-describedby="${id}-paste-help" data-share-focus="signin-paste-${where}" data-share-signin-paste-input>`
        + (si.error ? `<p class="exp-error" role="alert">${app.esc(si.error)}</p>` : '')
        + `<div class="exp-share-row-actions"><button type="submit" class="exp-btn${si.phase === 'paste' ? ' exp-btn--primary' : ''}"${busy ? ' disabled' : ''} data-share-focus="signin-finish-${where}">${te('signin.paste.submit')}</button></div>`
        + `</form>`;
      const open = si.phase === 'paste' || si.pasteOpen || Boolean(si.error) || Boolean(si.paste);
      return `<div class="exp-share-signin-wait" data-share-signin-panel>`
        + (si.phase === 'paste' ? '' : `<p class="exp-share-note" role="status">${te('signin.waiting')}</p>`)
        + (si.authorizeUrl ? `<p><a class="exp-inline-link exp-share-target" href="${app.esc(si.authorizeUrl)}" target="_blank" rel="noreferrer">${te('signin.open')}</a></p>` : '')
        + `<details class="exp-share-disclosure" data-share-signin-more${open ? ' open' : ''}><summary data-share-focus="signin-more-${where}">${te('signin.paste.more')}</summary>${paste}</details>`
        + `<div class="exp-share-row-actions"><button type="button" class="exp-btn" data-share-signin-cancel data-share-focus="signin-cancel-${where}">${te('action.cancel')}</button></div>`
        + `</div>`;
    }
    const atmosphere = window.SOL_SHELL_REGISTRY?.apps?.some(item => item.name === 'atmosphere')
      ? `<p><a class="exp-inline-link exp-share-target" href="/app/atmosphere/">${window.JournalI18n.renderHtml('journal.window.atmosphere.entry.new.title')}</a></p>` : '';
    return atmosphere + `<form class="exp-share-form" data-share-signin-form novalidate>`
      + (si.error ? `<p class="exp-error" role="alert">${app.esc(si.error)}</p>` : '')
      + `<label class="exp-label" for="${id}-where">${te('signin.where.label')}</label>`
      + `<input id="${id}-where" class="exp-input" name="handle" autocomplete="username" autocapitalize="none" spellcheck="false" value="${app.esc(si.handle)}" aria-describedby="${id}-where-help" data-share-focus="signin-where-${where}" data-share-signin-handle>`
      + `<p class="exp-share-muted" id="${id}-where-help">${te('signin.where.help')}</p>`
      + `<div class="exp-share-row-actions"><button type="submit" class="exp-btn exp-btn--primary"${si.phase === 'starting' ? ' disabled' : ''} data-share-focus="signin-go-${where}">${te(actionKey)}</button></div>`
      + `</form>`;
  }

  function later(fn, ms) {
    return app && app.ctx && typeof app.ctx.setTimeout === 'function' ? app.ctx.setTimeout(fn, ms) : window.setTimeout(fn, ms);
  }

  // Wait for the journal to hear back from the sign-in page.
  function pollSignin(attemptId, signal) {
    return new Promise((resolve) => {
      let misses = 0;
      const tick = async () => {
        if (!app || signal.aborted) {
          resolve({ cancelled: true });
          return;
        }
        const r = await call('GET', `/signin/status/${encodeURIComponent(attemptId)}`);
        if (signal.aborted) {
          resolve({ cancelled: true });
          return;
        }
        if (r.ok && r.data) {
          misses = 0;
          if (r.data.state === 'signed_in') {
            resolve({ ok: true, status: r.data.status || null });
            return;
          }
          if (r.data.state === 'failed' || r.data.state === 'expired') {
            resolve({ ok: false, error: serverSentence(r) });
            return;
          }
        } else if (r.status === 0 && (misses += 1) < 5) {
          // A brief blip: keep waiting.
        } else {
          resolve({ ok: false, error: serverSentence(r) });
          return;
        }
        later(tick, SIGNIN_POLL_MS);
      };
      tick();
    });
  }

  // Hands the sign-in page's answer to the journal, which takes it only once.
  // It works like a password, so what is remembered of the change tells one
  // address from the next by a count.
  function finishSignin(signin, attemptId, callbackUrl) {
    if (signin.given !== callbackUrl) {
      signin.given = callbackUrl;
      signin.givenCount = (signin.givenCount || 0) + 1;
    }
    const was = S.status && S.status.data;
    return change('POST', '/signin/finish', { attempt_id: attemptId, callback_url: callbackUrl }, {
      subject: 'sign-in',
      kind: 'sign-in',
      intent: `${attemptId} ${signin.givenCount}`,
      // Once taken, a second one is told so with a 409: the read says.
      refused: [400, 410],
      from: '/status',
      pick: (read) => (read.signed_in ? { status: read } : null),
      proves: ({ status }) => !was || !was.signed_in || status.handle !== was.handle,
      late: (r) => {
        const si = S.signin;
        // Another try is under way by now, and says how it ended itself.
        if (si.phase !== 'idle' && si.attemptId !== attemptId) return;
        if (r.ok) {
          signedIn(r.data && r.data.status);
          return;
        }
        si.error = failText(r, t('signin.failed'));
        repaintSignin();
        if (![...document.querySelectorAll('.exp-error')].some((one) => one.textContent === si.error)) app.notice(si.error);
      },
    });
  }

  async function signedIn(status) {
    S.signin = idleSignin(S.signin.handle);
    S.shares.clear();
    S.status = null;
    if (status && typeof status === 'object' && 'signed_in' in status) S.status = { data: status };
    else await loadStatus(true);
    repaintSignin();
    if (app && app.detail()) app.renderDetail();
  }

  async function startSignin() {
    const prev = S.signin;
    if (prev.phase !== 'idle') return;
    const controller = new AbortController();
    const si = Object.assign(idleSignin(prev.handle), { phase: 'starting', controller, still: window.solContinuity.visit() });
    S.signin = si;
    repaintSignin();
    const handle = si.handle.trim();
    const live = () => S.signin === si && !controller.signal.aborted;
    // Once the PIN was needed after the owner's press, nothing more goes.
    const NOT_SENT = { ok: false, status: 0, state: 'not_sent' };
    const start = async ({ redirectUri } = {}) => {
      const body = {};
      if (handle) body.handle = handle;
      if (redirectUri) body.broker_redirect_uri = redirectUri;
      const r = si.still() ? await call('POST', '/signin', body) : NOT_SENT;
      if (!r.ok || !r.data || !r.data.attempt_id || !r.data.authorize_url) {
        si.error = failText(r, t('signin.failed'));
        return { available: false, reason: 'start_failed' };
      }
      si.error = null;
      si.attemptId = r.data.attempt_id;
      si.authorizeUrl = r.data.authorize_url;
      return {
        available: true,
        attemptId: r.data.attempt_id,
        authorizeUrl: r.data.authorize_url,
        expectedState: r.data.expected_state || '',
        redirectUri: r.data.redirect_uri || '',
      };
    };
    const finish = async ({ attemptId, callbackUrl }) => {
      if (live()) {
        si.phase = 'finishing';
        si.error = null;
        repaintSignin();
      }
      const r = si.still() ? await finishSignin(si, attemptId || si.attemptId, callbackUrl) : NOT_SENT;
      if (r.state === 'not_sent') si.callbackUrl = callbackUrl;
      return r.ok ? { ok: true, status: r.data && r.data.status } : { ok: false, error: failText(r, t('signin.failed')) };
    };
    let result = null;
    try {
      const broker = window.solstoneOAuthBroker;
      if (broker && typeof broker.run === 'function') {
        const out = await broker.run({
          preferences: SIGNIN_BROKER_PREFERENCES,
          signal: controller.signal,
          allowDeviceCode: false,
          start,
          finish,
          waitForCompletion: async ({ attemptId }) => {
            if (live()) {
              si.phase = 'waiting';
              repaintSignin();
            }
            return pollSignin(attemptId || si.attemptId, controller.signal);
          },
          onPasteFallback: ({ attemptId, authorizeUrl }) => new Promise((resolve) => {
            si.attemptId = attemptId || si.attemptId;
            si.authorizeUrl = authorizeUrl || si.authorizeUrl;
            si.pasteResolver = resolve;
            si.phase = 'paste';
            repaintSignin();
          }),
        });
        if (out && out.ok) result = out.result || null;
        else if (out && out.outcome === 'cancelled') result = { cancelled: true };
      } else {
        // No broker on this page: open the sign-in page and wait, with the
        // paste fallback beside it.
        const started = await start();
        if (started.available) {
          try { window.open(started.authorizeUrl, '_blank', 'noopener,noreferrer'); } catch (_) {}
          si.phase = 'waiting';
          repaintSignin();
          result = await pollSignin(started.attemptId, controller.signal);
        }
      }
    } catch (_) {
      result = null;
    }
    if (!live()) return;
    if (result && result.ok) {
      await signedIn(result.status);
      return;
    }
    if (result && result.cancelled) {
      S.signin = idleSignin(si.handle);
      repaintSignin();
      return;
    }
    // Signed in, and the journal hasn't been sent the address: the owner's next
    // press of "finish" sends it. It works like a password, so it is held here
    // only, never shown, and goes with this sign-in.
    if (si.callbackUrl) {
      si.phase = 'paste';
      si.error = result.error;
      repaintSignin();
      return;
    }
    S.signin = Object.assign(idleSignin(si.handle), { error: (result && result.error) || si.error || t('signin.failed') });
    repaintSignin();
  }

  async function submitSigninPaste() {
    const si = S.signin;
    const { callbackUrl: held, phase } = si;
    const url = String(si.paste || '').trim() || held;
    if (!url || !si.attemptId || phase === 'finishing') return;
    si.still = window.solContinuity.visit();
    if (typeof si.pasteResolver === 'function') {
      const resolve = si.pasteResolver;
      si.pasteResolver = null;
      resolve({ callbackUrl: url });
      return;
    }
    // Still waiting on this computer: finish by hand from the address.
    si.phase = 'finishing';
    si.error = null;
    repaintSignin();
    const r = await finishSignin(si, si.attemptId, url);
    if (S.signin !== si) return;
    if (r.ok) {
      const controller = si.controller;
      S.signin = idleSignin(si.handle);
      controller?.abort();
      await signedIn(r.data && r.data.status);
      return;
    }
    const error = failText(r, t('signin.failed'));
    // Nothing waits for the journal any more once the address has been held.
    if (held && r.state !== 'not_sent') S.signin = Object.assign(idleSignin(si.handle), { error });
    else Object.assign(si, { phase, error });
    repaintSignin();
  }

  function cancelSignin() {
    const si = S.signin;
    if (si.phase === 'idle') return;
    const resolve = si.pasteResolver;
    si.pasteResolver = null;
    S.signin = idleSignin(si.handle);
    if (typeof resolve === 'function') resolve({ outcome: 'cancelled' });
    const broker = window.solstoneOAuthBroker;
    if (broker && typeof broker.cancelActive === 'function') Promise.resolve(broker.cancelActive()).catch(() => {});
    si.controller?.abort();
    // The page may be on its way out, and nothing waits for the answer.
    if (si.attemptId) send({ write: window.apiJson }, 'POST', '/signin/cancel', { attempt_id: si.attemptId }).catch(() => {});
    repaintSignin();
  }

  // ── joining someone's space ────────────────────────────────────────────

  // An invite as pasted or handed over: the solstone.app link, the app's
  // own link, or the space's address itself. Deep-link arrival only ever
  // accepts a well-formed shared-memories space address.
  function unwrapInviteText(raw) {
    let text = String(raw || '').trim();
    if (!text) return null;
    text = text.replace(/^https?:\/\/(?:www\.)?solstone\.app\/join\/?#/i, '');
    if (/^solstone:\/\/social\/join\?/i.test(text)) {
      try {
        text = new URLSearchParams(text.slice(text.indexOf('?') + 1)).get('space') || '';
      } catch (_) {
        return null;
      }
    }
    if (/%[0-9a-f]{2}/i.test(text)) {
      try {
        text = decodeURIComponent(text);
      } catch (_) {
        return null;
      }
    }
    text = text.trim();
    return text || null;
  }

  function parseInvite(raw) {
    const text = unwrapInviteText(raw);
    if (!text) return null;
    const m = SPACE_REF.exec(text);
    return m ? { ref: text, did: m[1] } : null;
  }

  function normalizeHandle(raw) {
    const handle = String(raw || '').trim().replace(/^@+/, '').toLowerCase();
    if (!handle || handle.length > 253) return null;
    const labels = handle.split('.');
    if (labels.length < 2) return null;
    return labels.every((label) => HANDLE_LABEL.test(label)) ? handle : null;
  }

  // Manual paste in "Join with an invite": accepts everything parseInvite()
  // does plus an Atmosphere Group space address, DID, or handle so the
  // journal's org.atgrp.space discovery can resolve it.
  function parseManualJoin(raw) {
    const exact = parseInvite(raw);
    if (exact) return exact;
    const text = unwrapInviteText(raw);
    if (!text) return null;
    const grp = ATGRP_SPACE_REF.exec(text);
    if (grp) return { ref: text, did: grp[1] };
    if (ATPROTO_DID.test(text)) return { ref: text, did: text };
    const handle = normalizeHandle(text);
    return handle ? { ref: handle, did: handle } : null;
  }

  function rememberJoin(ref) {
    try {
      if (ref) window.sessionStorage?.setItem(JOIN_PENDING_KEY, ref);
      else window.sessionStorage?.removeItem(JOIN_PENDING_KEY);
    } catch (_) {}
  }

  function pendingJoin() {
    try {
      return window.sessionStorage?.getItem(JOIN_PENDING_KEY) || null;
    } catch (_) {
      return null;
    }
  }

  function openJoin(invite) {
    S.sheet = null;
    S.confirm = null;
    S.join = { ref: invite.ref, did: invite.did, phase: 'ask', error: null, link: null };
    rememberJoin(invite.ref);
    renderOverlay(true);
    if (!S.status || S.status.failed) {
      loadStatus(true).then(() => {
        if (S.join && S.join.ref === invite.ref) renderOverlay(true);
      });
    }
  }

  function closeJoin() {
    if (!S.join) return;
    if (S.join.phase !== 'done' && S.signin.phase !== 'idle') cancelSignin();
    S.join = null;
    rememberJoin(null);
    renderOverlay();
  }

  // Arrival from an invite: `?join=<space address>` on this page, read once
  // and taken out of the address so a reload doesn't ask again; or a join
  // that was waiting on sign-in when this tab reloaded.
  function checkArrival() {
    let raw = null;
    try {
      const url = new URL(window.location.href);
      if (url.searchParams.has('join')) {
        raw = url.searchParams.get('join');
        url.searchParams.delete('join');
        window.history.replaceState(window.history.state, '', `${url.pathname}${url.search}${url.hash}`);
      }
    } catch (_) {
      raw = null;
    }
    const invite = raw !== null ? parseInvite(raw) : parseManualJoin(pendingJoin());
    if (invite) openJoin(invite);
    else rememberJoin(null);
  }

  async function runJoin() {
    const j = S.join;
    if (!j || j.phase !== 'ask') return;
    j.phase = 'joining';
    j.error = null;
    renderOverlay();
    const tell = async (r) => {
      const open = S.join === j;
      if (r.ok) {
        j.phase = 'done';
        j.link = takeLink(r.data);
        if (pendingJoin() === j.ref) rememberJoin(null);
        if (open) {
          if (!j.link) S.join = null;
          renderOverlay(true);
        } else if (j.link) {
          showToast(t('join.done', [['name', j.link.name || j.link.handle || j.did]]));
        }
        // What they shared is there to read now.
        if (S.tab === 'received') loadReceived().then(redrawPanel);
        else S.received = null;
        redrawPanel();
        return;
      }
      j.phase = 'ask';
      j.error = failText(r);
      if (open) renderOverlay();
      else app.notice(j.error);
      // No read says which invite a link came from, so the owner sees the list.
      if (r.state === 'unconfirmed') {
        await loadLinks(true);
        redrawPanel();
      }
    };
    await tell(await change('POST', '/links/join', { space_ref: j.ref }, {
      subject: `join ${j.ref}`,
      kind: 'join',
      refused: [404, 409, 502],
      late: tell,
    }));
  }

  function joinHtml() {
    const j = S.join;
    const status = S.status && S.status.data;
    const link = j.link;
    // A name only once the journal has one; until then the invite carries
    // just the sharer's account id, which never goes in the heading.
    const known = link ? (link.name || link.handle || '') : '';
    const name = known || j.did;
    const account = (link && link.handle) || j.did;
    let body = '';
    if (j.phase === 'done') {
      const canShare = link.role === 'writer' || link.role === 'authority';
      const members = Array.isArray(link.members) ? link.members : [];
      body = `<div class="exp-share-note" role="status">${app.esc(t('join.done', [['name', name]]))}</div>`
        + (canShare ? `<p>${app.esc(t('join.shareback', [['name', name]]))}</p>` : '')
        + (members.length ? `<h3 class="exp-section-heading">${te('join.who')}</h3><ul class="exp-share-mrows">${members.map((m) => `<li class="exp-share-mrow">${avatar(m.name || m.handle)}`
          + `<span class="exp-share-pick-main"><span>${app.esc(m.name || m.handle || '')}</span><span class="exp-share-muted">${app.esc(m.handle || '')}</span></span>`
          + `<span class="exp-share-muted">${te(m.can_share ? 'member.can.share' : 'member.can.see')}</span></li>`).join('')}</ul>` : '')
        + `<div class="exp-share-row-actions"><button type="button" class="exp-btn exp-btn--primary" data-share-join-open data-share-focus="join-open">${te('join.open')}</button>`
        + `<button type="button" class="exp-btn" data-share-join-close>${te('action.done')}</button></div>`;
    } else {
      body = `<p>${app.esc(known ? t('join.body', [['name', known]]) : t('join.body.someone'))}</p>`
        + `<p class="exp-share-muted exp-share-join-from">${app.esc(t('join.from', [['account', account]]))}</p>`;
      if (!S.status) {
        body += `<p class="exp-share-muted">${te('loading')}</p>`;
      } else if (S.status.failed) {
        body += `<p class="exp-error" role="alert">${app.esc(S.status.reason || t('load.error'))}</p>`;
      } else if (!status || !status.signed_in) {
        body += `<p>${te('join.signin')}</p>${signInPanelHtml('join', 'sheet.signin.action')}`;
      }
      if (j.error) body += `<p class="exp-error" role="alert">${app.esc(j.error)}</p>`;
      const ready = Boolean(status && status.signed_in);
      body += `<div class="exp-share-row-actions">`
        + (ready ? `<button type="button" class="exp-btn exp-btn--primary" data-share-join-go data-share-focus="join-go"${j.phase === 'joining' ? ' disabled' : ''}>${te('join.action')}</button>` : '')
        + `<button type="button" class="exp-btn" data-share-join-close data-share-focus="join-later">${te('join.later')}</button></div>`;
    }
    return `<div class="exp-share-scrim"></div>`
      + `<div class="exp-share-dialog exp-share-join" role="dialog" aria-modal="true" aria-labelledby="exp-share-join-h" tabindex="-1" data-share-dialog>`
      + `<div class="exp-share-by">${avatar(known || '?', 'exp-share-av--lg')}<h2 id="exp-share-join-h" class="exp-share-join-title">${app.esc(known ? t('join.title', [['name', known]]) : t('join.title.someone'))}</h2></div>`
      + body + `</div>`;
  }

  async function signOut() {
    const tell = (r) => {
      if (!r.ok) {
        showToast(failText(r));
        return;
      }
      S.status = { data: { signed_in: false } };
      S.shares.clear();
      redrawPanel();
      app.renderDetail();
    };
    tell(await change('POST', '/signout', {}, {
      subject: 'sign-in',
      kind: 'sign-out',
      from: '/status',
      pick: (read) => (read.signed_in === false ? {} : null),
      late: tell,
    }));
  }

  // ── events ─────────────────────────────────────────────────────────────

  function onClick(e) {
    const target = e.target;
    if (!(target instanceof Element)) return;
    const tab = target.closest('[data-share-tab]');
    if (tab) {
      selectTab(tab.getAttribute('data-share-tab'));
      return;
    }
    if (target.closest('[data-share-toast-done]')) {
      S.toast = null;
      renderToast();
      return;
    }
    if (target.closest('[data-share-open]')) {
      openSheet(null, target.closest('[data-share-open]'));
      return;
    }
    const review = target.closest('[data-share-review]');
    if (review) {
      openSheet(review.getAttribute('data-share-review'), review);
      return;
    }
    const change = target.closest('[data-share-change]');
    if (change) {
      openSheet(change.getAttribute('data-share-change'), change);
      return;
    }
    const unshare = target.closest('[data-share-unshare]');
    if (unshare && app.detail()) {
      const linkId = unshare.getAttribute('data-share-unshare');
      S.confirm = { kind: 'unshare', exp: app.detail(), linkId, name: linkName(linkId), opener: unshare };
      renderOverlay(true);
      return;
    }
    const gotoLink = target.closest('[data-share-goto-link]');
    if (gotoLink) {
      onceItMayGo(flowUnsaved(), () => {
        S.peopleSel = gotoLink.getAttribute('data-share-goto-link');
        S.flow = null;
        selectTab('people', true);
      });
      return;
    }
    if (target.closest('[data-share-goto-signin]')) {
      onceItMayGo(flowUnsaved(), () => {
        S.flow = null;
        selectTab('people');
        panel.querySelector('[data-share-signin-handle]')?.focus();
      });
      return;
    }
    if (target.closest('[data-share-signin-cancel]')) {
      cancelSignin();
      return;
    }
    if (target.closest('[data-share-join-go]')) {
      runJoin();
      return;
    }
    if (target.closest('[data-share-join-open]')) {
      S.join = null;
      rememberJoin(null);
      renderOverlay();
      S.received = null;
      selectTab('received', true);
      return;
    }
    if (target.closest('[data-share-join-close]')) {
      closeJoin();
      return;
    }
    if (target.closest('[data-share-signout]')) {
      signOut();
      return;
    }
    if (target.closest('[data-share-confirm]')) {
      runConfirm();
      return;
    }
    if (target.closest('[data-share-confirm-cancel]')) {
      const opener = S.confirm && S.confirm.opener;
      S.confirm = null;
      renderOverlay();
      if (opener && opener.isConnected) opener.focus();
      return;
    }
    if (target.closest('[data-share-close]') && S.sheet && !S.confirm) {
      // Cancel says it: anything else that closes it asks about choices first.
      const said = target.closest('[data-share-cancel]');
      const edits = target.closest('[data-share-edit]');
      onceItMayGo(said ? null : sheetUnsaved(), () => {
        closeSheet();
        if (edits) app.openEdit();
      });
      return;
    }
    const pane = target.closest('[data-share-pane]');
    if (pane && S.sheet) {
      S.sheet.pane = pane.getAttribute('data-share-pane');
      renderOverlay();
      return;
    }
    const actToggle = target.closest('[data-share-act-toggle]');
    if (actToggle && S.sheet) {
      const key = actToggle.getAttribute('data-share-act-toggle');
      if (S.sheet.actOpen.has(key)) S.sheet.actOpen.delete(key);
      else S.sheet.actOpen.add(key);
      renderOverlay();
      return;
    }
    if (target.closest('[data-share-send]')) {
      sendShare();
      return;
    }
    const flow = target.closest('[data-share-flow]');
    if (flow) {
      const { sheet } = S;
      const returnTo = sheet ? { exp: sheet.exp, title: sheet.exp.title || '' } : S.flow?.returnTo;
      onceItMayGo(sheet ? null : flowUnsaved(), () => {
        if (sheet) {
          if (!sheet.loading) {
            S.carried.set(expKeyOf(sheet.exp), { exp: sheet.exp, tier: sheet.tier, mask: sheet.mask, opened: sheet.opened, changed: Boolean(sheetUnsaved(sheet)) });
          }
          S.sheet = null;
          renderOverlay();
        }
        startFlow(flow.getAttribute('data-share-flow'), returnTo);
      });
      return;
    }
    if (target.closest('[data-share-flow-close]')) {
      const returnTo = S.flow?.returnTo;
      S.flow = null;
      // Adding someone was a step inside sharing, so that is what is left.
      if (returnTo && sameExperience(returnTo.exp)) {
        selectTab('yours');
        openSheet(null, null, true);
      } else {
        renderPanel();
      }
      return;
    }
    if (target.closest('[data-share-return-to-sheet]') && S.flow && S.flow.returnTo) {
      const { done, returnTo } = S.flow;
      S.flow = null;
      selectTab('yours');
      if (sameExperience(returnTo.exp)) openSheet(done, null, true);
      return;
    }
    const linkRow = target.closest('[data-share-link]');
    if (linkRow) {
      onceItMayGo(flowUnsaved(), () => {
        S.peopleSel = linkRow.getAttribute('data-share-link');
        S.inviteOpen = null;
        S.flow = null;
        renderPanel();
      });
      return;
    }
    if (target.closest('[data-share-link-back]')) {
      S.peopleSel = null;
      S.inviteOpen = null;
      renderPanel();
      return;
    }
    const end = target.closest('[data-share-link-end]');
    if (end) {
      endLink(end.getAttribute('data-share-link-end'));
      return;
    }
    const removeMember = target.closest('[data-share-member-remove]');
    if (removeMember) {
      const l = linkById(S.peopleSel);
      if (!l) return;
      S.confirm = {
        kind: 'member',
        linkId: l.id,
        handle: removeMember.getAttribute('data-share-member-remove'),
        name: removeMember.getAttribute('data-share-member-name'),
        group: l.name || '',
        opener: removeMember,
      };
      renderOverlay(true);
      return;
    }
    if (target.closest('[data-share-group-add]') && S.flow) {
      const input = panel.querySelector('#exp-share-gadd');
      const nameInput = panel.querySelector('#exp-share-gname');
      const handle = String(input?.value || '').trim().replace(/^@/, '');
      S.flow.adding = '';
      if (nameInput) S.flow.name = nameInput.value;
      if (handle && !S.flow.handles.includes(handle)) S.flow.handles.push(handle);
      renderPanel();
      panel.querySelector('#exp-share-gadd')?.focus();
      return;
    }
    const drop = target.closest('[data-share-group-drop]');
    if (drop && S.flow) {
      const nameInput = panel.querySelector('#exp-share-gname');
      if (nameInput) S.flow.name = nameInput.value;
      S.flow.handles.splice(Number(drop.getAttribute('data-share-group-drop')), 1);
      renderPanel();
      return;
    }
    const copy = target.closest('[data-share-copy]');
    if (copy) {
      const text = copy.getAttribute('data-share-copy');
      Promise.resolve(navigator.clipboard?.writeText(text)).then(() => showToast(t('receipt.copied')), () => {});
      return;
    }
    const recv = target.closest('[data-share-recv]');
    if (recv) {
      S.recvSel = recv.getAttribute('data-share-recv');
      renderPanel();
      return;
    }
    if (target.closest('[data-share-recv-back]')) {
      S.recvSel = null;
      renderPanel();
      return;
    }
    const recvHide = target.closest('[data-share-recv-hide]');
    if (recvHide) hideReceived(recvHide.getAttribute('data-share-recv-hide'));
  }

  function onChange(e) {
    const target = e.target;
    const sheet = S.sheet;
    if (!sheet || !(target instanceof Element)) return;
    if (target.hasAttribute('data-share-pick')) {
      sheet.record = null; // A collapsed preview may still be waiting on the previous recipient.
      sheet.link = target.value;
      sheet.validation = false;
      sheet.error = null;
      const existing = sharesFor(sheet.exp).find((s) => s.link_id === target.value);
      if (existing?.removing) return stopReview(sheet, t('error.share.changed.review'));
      sheet.editing = Boolean(existing);
      if (existing) {
        applyShare(sheet, existing);
        sheet.opened = chosenIn(sheet);
      } else {
        sheet.pending = null;
        sheet.version = 'new';
        sheet.revision = null;
        keepLeftOut(sheet);
      }
      renderOverlay();
      overlay.querySelector(`[data-share-pick][value="${CSS.escape(target.value)}"]`)?.focus();
      loadPreview(sheet.tier);
      return;
    }
    if (target.hasAttribute('data-share-tier')) {
      sheet.tier = target.value;
      renderOverlay();
      overlay.querySelector(`[data-share-tier][value="${CSS.escape(target.value)}"]`)?.focus();
      loadPreview(sheet.tier);
      return;
    }
    const group = target.getAttribute('data-share-mask');
    if (group && sheet.mask[group]) {
      if (target.checked) sheet.mask[group].delete(target.value);
      else sheet.mask[group].add(target.value);
      renderOverlay();
      overlay.querySelector(`[data-share-mask="${group}"][value="${CSS.escape(target.value)}"]`)?.focus();
    }
  }

  function onSubmit(e) {
    const form = e.target;
    if (!(form instanceof Element)) return;
    if (form.matches('[data-share-form]')) {
      e.preventDefault();
      sendShare();
    } else if (form.matches('[data-share-person-form]')) {
      e.preventDefault();
      submitPerson(form);
    } else if (form.matches('[data-share-group-form]')) {
      e.preventDefault();
      submitGroup(form);
    } else if (form.matches('[data-share-member-form]')) {
      e.preventDefault();
      addMembers(form);
    } else if (form.matches('[data-share-signin-form]')) {
      e.preventDefault();
      startSignin();
    } else if (form.matches('[data-share-signin-paste]')) {
      e.preventDefault();
      submitSigninPaste();
    } else if (form.matches('[data-share-join-form]')) {
      e.preventDefault();
      const invite = parseManualJoin(S.flow && S.flow.ref);
      if (!invite) {
        S.flow.error = t('join.paste.invalid');
        renderPanel();
        panel.querySelector('#exp-share-join-ref')?.focus();
        return;
      }
      S.flow = null;
      renderPanel();
      openJoin(invite);
    }
  }

  function onInput(e) {
    const target = e.target;
    if (!(target instanceof Element)) return;
    if (target.hasAttribute('data-share-signin-handle')) S.signin.handle = target.value;
    else if (target.hasAttribute('data-share-signin-paste-input')) S.signin.paste = target.value;
    else if (target.id === 'exp-share-member-add') S.adding.set(S.peopleSel, target.value);
    else if (!S.flow) return;
    else if (target.hasAttribute('data-share-join-ref')) S.flow.ref = target.value;
    else if (target.id === 'exp-share-handle') S.flow.handle = target.value;
    else if (target.id === 'exp-share-gname') S.flow.name = target.value;
    else if (target.id === 'exp-share-gadd') S.flow.adding = target.value;
    else if (target.getAttribute('name') === 'share_back') S.flow.shareBack = target.checked;
  }

  function onKeydown(e) {
    if (e.key === 'Escape') {
      if (S.confirm) {
        e.preventDefault();
        const opener = S.confirm.opener;
        S.confirm = null;
        renderOverlay();
        if (opener && opener.isConnected) opener.focus();
      } else if (S.join) {
        e.preventDefault();
        closeJoin();
      } else if (S.sheet) {
        e.preventDefault();
        onceItMayGo(sheetUnsaved(), closeSheet);
      }
      return;
    }
    if (e.key === 'Tab' && (S.sheet || S.confirm || S.join)) {
      trapFocus(e);
      return;
    }
    const tab = e.target instanceof Element ? e.target.closest('[data-share-tab]') : null;
    if (tab && (e.key === 'ArrowRight' || e.key === 'ArrowLeft' || e.key === 'Home' || e.key === 'End')) {
      e.preventDefault();
      const ids = ['yours', 'received', 'people'];
      const at = ids.indexOf(S.tab);
      let next = at;
      if (e.key === 'ArrowRight') next = (at + 1) % ids.length;
      else if (e.key === 'ArrowLeft') next = (at + ids.length - 1) % ids.length;
      else if (e.key === 'Home') next = 0;
      else next = ids.length - 1;
      selectTab(ids[next], true);
    }
  }

  // ── mount ──────────────────────────────────────────────────────────────

  // A page load or a route change closes the sheet and any confirm: they
  // only ever open from the owner's click.
  function reset() {
    S.sheet = null;
    S.carried.clear();
    S.confirm = null;
    S.join = null;
    renderOverlay();
    if (root) checkArrival();
  }

  function mount(api) {
    app = api;
    root = api.root;
    root?.querySelectorAll('.exp-share-tabs, .exp-share-panel, .exp-share-overlay, [data-share-toast]').forEach((el) => el.remove());
    Object.assign(S, {
      tab: 'yours', status: null, links: null, shares: new Map(), received: null, recvSel: null,
      peopleSel: null, flow: null, adding: new Map(), carried: new Map(), invites: new Map(), sheet: null, confirm: null, toast: null, join: null,
    });
    if (S.signin.phase !== 'idle') S.signin.controller?.abort();
    S.signin = idleSignin();
    if (!root) return;
    const header = root.querySelector('.exp-header');
    tabBar = document.createElement('div');
    tabBar.className = 'exp-share-tabs';
    tabBar.setAttribute('role', 'tablist');
    tabBar.setAttribute('aria-label', t('heading'));
    header?.appendChild(tabBar);
    const body = root.querySelector('[data-exp-body]');
    if (body && !body.id) body.id = 'exp-share-yours';
    panel = document.createElement('section');
    panel.className = 'exp-share-panel';
    panel.id = 'exp-share-panel';
    panel.setAttribute('role', 'tabpanel');
    panel.hidden = true;
    (body?.parentNode || root).insertBefore(panel, body ? body.nextSibling : null);
    overlay = document.createElement('div');
    overlay.className = 'exp-share-overlay';
    overlay.hidden = true;
    root.appendChild(overlay);
    if (!document.getElementById('exp-share-style')) {
      const style = document.createElement('style');
      style.id = 'exp-share-style';
      style.textContent = STYLE;
      document.head.appendChild(style);
    }
    renderTabs();
    if (new URLSearchParams(window.location.search).get('atmosphere') === 'signin') selectTab('people',true);
    api.ctx.onReturn(readAgain);
    api.ctx.on(root, 'click', onClick);
    api.ctx.on(root, 'change', onChange);
    api.ctx.on(root, 'submit', onSubmit);
    api.ctx.on(document, 'keydown', onKeydown);
    api.ctx.on(root, 'input', onInput);
    api.ctx.on(root, 'toggle', (e) => {
      if (!(e.target instanceof Element)) return;
      if (e.target.matches('[data-share-signin-more]')) S.signin.pasteOpen = e.target.open;
      // Drawing it open says so again, which changes nothing.
      if (e.target.matches('[data-share-record]') && S.sheet && S.sheet.recordOpen !== e.target.open) {
        S.sheet.recordOpen = e.target.open;
        if (S.sheet.record && S.sheet.record.failed) S.sheet.record = null;
        renderOverlay();
      }
    }, true);
    api.ctx.on(window, 'resize', placeOverlay);
    api.ctx.on(window, 'scroll', placeOverlay, { passive: true });
    api.ctx.onDispose?.(() => {
      if (S.signin.phase !== 'idle') cancelSignin();
      S.sheet = null;
      S.confirm = null;
      S.join = null;
      overlay?.remove();
      app = null;
      root = null;
      panel = null;
      overlay = null;
      tabBar = null;
    });
  }

  const STYLE = `
.exp-share-tabs { display: flex; flex-wrap: wrap; gap: 0.25rem; margin-bottom: -0.9rem; }
.exp-share-tab { appearance: none; background: none; border: 0; border-bottom: 2px solid transparent; padding: 0.4rem 0.75rem; min-height: var(--touch-min, 44px); font: inherit; font-size: 0.9rem; font-weight: 500; color: var(--ink-soft); cursor: pointer; }
.exp-share-tab[aria-selected="true"] { color: var(--ink); border-bottom-color: var(--orange); font-weight: 600; }
.exp-share-tab:focus-visible, .exp-share-pane-tab:focus-visible, .exp-share-sheet:focus-visible, .exp-share-dialog:focus-visible { outline: 2px solid var(--focus); outline-offset: 2px; }
.exp-shell--share-tab .exp-body, .exp-shell--share-tab .exp-tip, .exp-shell--share-tab [data-exp-state-area], .exp-shell--share-tab [data-exp-new], .exp-shell--share-tab [data-exp-day-pill], .exp-shell--share-tab .exp-scope-wrap { display: none !important; }
.exp-share-panel { padding: 0; }
.exp-share-pad { margin: 1.25rem 0 0; }
.exp-share-note { margin: 0; padding: 0.65rem 0.85rem; border: 1px solid var(--hairline); border-radius: 8px; background: var(--panel); color: var(--ink); font-size: 0.88rem; line-height: 1.45; }
.exp-share-muted { color: var(--ink-soft); font-size: 0.82rem; line-height: 1.42; margin: 0; }
.exp-share-block { display: block; }
.exp-share-ico { width: 16px; height: 16px; flex: none; }
.exp-share-target { min-height: var(--touch-min, 44px); }
.exp-share-av { width: 32px; height: 32px; flex: none; border-radius: 50%; display: inline-flex; align-items: center; justify-content: center; background: var(--orange-wash); color: var(--orange-text-aa); font-weight: 600; font-size: 0.85rem; }
.exp-share-av--lg { width: 44px; height: 44px; font-size: 1.05rem; }
.exp-share-shared { gap: 0.5rem; }
.exp-share-srows, .exp-share-lrows, .exp-share-mrows { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.5rem; }
.exp-share-srow { display: flex; gap: 0.65rem; align-items: flex-start; padding: 0.6rem 0.75rem; border: 1px solid var(--hairline); border-radius: 8px; background: var(--cream-bright); }
.exp-share-srow-main { flex: 1; min-width: 0; display: flex; flex-direction: column; gap: 0.15rem; }
.exp-share-srow-name { font-weight: 600; font-size: 0.9rem; color: var(--ink); }
.exp-share-srow-state { display: inline-flex; align-items: center; gap: 0.35rem; font-size: 0.82rem; color: var(--ink); }
.exp-share-srow--signin .exp-share-srow-state { color: var(--danger); }
.exp-share-review { padding: 0.65rem 0.75rem; border: 1px solid var(--orange); border-radius: 8px; background: var(--orange-wash); }
.exp-share-review > .exp-share-muted { margin: 0 0 0.25rem; }
.exp-share-srow-body.exp-share-sent, .exp-share-muted.exp-share-sent { color: var(--ink); }
.exp-share-review .exp-share-inc--out { opacity: 1; }
.exp-share-review .exp-share-inc--out .exp-share-inc-main > span:first-child { text-decoration: none; }
.exp-share-review-words { padding: 0.25rem 0; }
.exp-share-review-words p { margin: 0; }
.exp-share-srow-body { margin: 0; font-size: 0.82rem; line-height: 1.42; color: var(--ink-soft); }
.exp-share-srow-actions { display: flex; flex-wrap: wrap; gap: 0.25rem; }
/* Beside what it says, the buttons would leave a phone one word a line. */
.exp-share-srows { container-type: inline-size; }
@container (max-width: 24rem) {
  .exp-share-srow { flex-wrap: wrap; }
  .exp-share-srow-main { flex-basis: calc(100% - 4rem); }
  .exp-share-srow-actions { flex-basis: 100%; justify-content: flex-end; }
}
.exp-share-overlay { position: fixed; inset: 0; z-index: var(--z-active-dialog, 10000); display: flex; align-items: center; justify-content: center; padding: calc(var(--window-top, 0px) + 24px) 24px 24px; box-sizing: border-box; }
.exp-share-overlay[hidden] { display: none; }
.exp-share-scrim { position: fixed; inset: 0; background: color-mix(in srgb, var(--surface-dark) 50%, transparent); }
.exp-share-sheet { position: relative; width: min(1080px, 100%); max-height: calc(100dvh - var(--window-top, 0px) - 48px); z-index: 1; background: var(--paper); color: var(--ink); border-radius: 12px; border: 1px solid var(--hairline); display: flex; flex-direction: column; overflow: auto; box-shadow: 0 18px 48px color-mix(in srgb, var(--surface-dark) 25%, transparent); }
.exp-share-sheet--compact { width: min(560px, 100%); }
.exp-share-sheet-head { flex: 0 0 auto; display: flex; align-items: center; justify-content: space-between; gap: 1rem; padding: 0.75rem 1rem 0.75rem 1.25rem; border-bottom: 1px solid var(--hairline); }
.exp-share-sheet-head h2 { margin: 0; font-size: 1.1rem; min-width: 0; overflow-wrap: anywhere; }
.exp-share-sheet-head .exp-btn { flex: 0 0 auto; }
.exp-share-sheet-body { flex: 1; overflow: auto; padding: 1rem 1.25rem; }
/* With large type on a short screen the head and the foot could leave the choices no
   room. They keep this much, and then the whole sheet scrolls. */
.exp-share-sheet:not(.exp-share-sheet--compact) > .exp-share-sheet-body { min-height: 7rem; }
.exp-share-sheet-body > .exp-share-note { margin: 0 0 1rem; }
.exp-share-sheet-foot { flex: 0 0 auto; border-top: 1px solid var(--hairline); padding: 0.75rem 1.25rem; display: flex; flex-direction: column; gap: 0.5rem; background: var(--paper); }
.exp-share-scope { margin: 0; font-size: 0.86rem; line-height: 1.45; color: var(--ink); }
.exp-share-row-actions { display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center; }
.exp-share-row-actions .exp-btn, .exp-share-act-links .exp-inline-link, .exp-share-invite .exp-btn { min-height: var(--touch-min, 44px); }
.exp-share-cols { display: grid; grid-template-columns: minmax(0, 1.15fr) minmax(0, 1fr); gap: 1.5rem; align-items: start; }
.exp-share-pane-switch { display: none; gap: 0.25rem; margin-bottom: 0.75rem; }
.exp-share-pane-tab { appearance: none; flex: 1; min-height: var(--touch-min, 44px); border: 1px solid var(--hairline-2); background: var(--paper); color: var(--ink); font: inherit; font-size: 0.88rem; border-radius: 8px; cursor: pointer; }
.exp-share-pane-tab[aria-selected="true"] { background: var(--panel); border-color: var(--ink-faint); font-weight: 600; }
.exp-share-controls { display: flex; flex-direction: column; gap: 1rem; }
.exp-share-fs { border: 0; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.5rem; min-width: 0; }
.exp-share-fs legend { font-weight: 600; font-size: 0.95rem; padding: 0; margin-bottom: 0.35rem; }
.exp-share-picks { display: flex; flex-direction: column; gap: 0.35rem; }
.exp-share-pick, .exp-share-tier, .exp-share-inc, .exp-share-act-head { font-size: 0.88rem; line-height: 1.45; display: flex; gap: 0.6rem; align-items: flex-start; padding: 0.5rem 0.65rem; min-height: var(--touch-min, 44px); border: 1px solid var(--hairline); border-radius: 8px; cursor: pointer; background: var(--paper); }
.exp-share-pick input, .exp-share-tier input, .exp-share-inc input, .exp-share-act-head input { margin: 0.13rem 0 0; width: 18px; height: 18px; flex: none; accent-color: var(--orange); }
.exp-share-pick--on, .exp-share-tier--on { border-color: var(--orange); background: var(--orange-wash); }
.exp-share-pick--dis { opacity: 0.6; cursor: default; }
.exp-share-pick-main, .exp-share-inc-main { display: flex; flex-direction: column; gap: 0.1rem; min-width: 0; flex: 1; }
.exp-share-pick-name, .exp-share-tier-name { font-weight: 600; font-size: 0.9rem; }
.exp-share-inc--out { opacity: 0.7; }
.exp-share-inc--out .exp-share-inc-main > span:first-child { text-decoration: line-through; }
.exp-share-inc-note { font-size: 0.8rem; color: var(--ink-soft); }
.exp-share-warn { display: inline-flex; gap: 0.35rem; align-items: flex-start; color: var(--ink); }
.exp-share-group { display: flex; flex-direction: column; gap: 0.35rem; }
.exp-share-inc-h { font-size: 0.78rem; font-weight: 600; color: var(--ink-soft); }
.exp-share-thumb { width: 96px; height: 72px; flex: none; object-fit: cover; border-radius: 6px; border: 1px solid var(--hairline); }
.exp-share-act { display: flex; flex-direction: column; gap: 0.25rem; padding: 0 0.65rem 0.5rem; border: 1px solid var(--hairline); border-radius: 8px; background: var(--paper); }
.exp-share-act-head { padding: 0.5rem 0 0; border: 0; min-height: var(--touch-min, 44px); cursor: pointer; }
.exp-share-act-title { font-weight: 600; overflow-wrap: anywhere; }
.exp-share-act-links, .exp-share-act-split { margin-left: calc(18px + 0.6rem); }
.exp-share-act-links { display: flex; flex-wrap: wrap; align-items: center; gap: 0 1rem; font-size: 0.82rem; }
.exp-share-act-links .exp-inline-link { font-size: inherit; }
.exp-share-act-split { display: grid; grid-template-columns: 1fr 1fr; gap: 0.75rem; padding: 0.6rem 0.75rem; border: 1px solid var(--hairline); border-radius: 8px; background: var(--cream-bright); }
.exp-share-act-split--one { grid-template-columns: 1fr; }
.exp-share-act-goes ul { margin: 0.25rem 0 0; padding-left: 1.1rem; font-size: 0.82rem; line-height: 1.45; }
.exp-share-stays { margin: 0.25rem 0 0; font-size: 0.82rem; line-height: 1.45; color: var(--ink); }
.exp-share-preview { display: flex; flex-direction: column; gap: 0.65rem; position: sticky; top: 0; }
.exp-share-preview-h { margin: 0; font-size: 0.95rem; }
.exp-share-rcard { border: 1px solid var(--hairline); border-radius: 10px; padding: 0.85rem 1rem; background: var(--cream-bright); display: flex; flex-direction: column; gap: 0.45rem; }
.exp-share-rcard-title { margin: 0; font-size: 1rem; }
.exp-share-rcard-sum { margin: 0; font-size: 0.88rem; line-height: 1.5; }
.exp-share-rcard-moments { margin: 0; padding-left: 1.1rem; display: flex; flex-direction: column; gap: 0.4rem; font-size: 0.85rem; }
.exp-share-rcard-moments p { margin: 0; }
.exp-share-rcard-photos { display: flex; flex-direction: column; gap: 0.5rem; margin-top: 0.4rem; }
.exp-share-rcard-photo { margin: 0; display: flex; gap: 0.6rem; align-items: flex-start; }
.exp-share-rcard-photo figcaption { min-width: 0; line-height: 1.45; color: var(--ink-soft); overflow-wrap: anywhere; }
.exp-share-rcard-acts ul, .exp-share-rparts { margin: 0.25rem 0 0; padding-left: 1.1rem; font-size: 0.84rem; }
.exp-share-disclosure > summary { display: block; list-style: none; min-height: var(--touch-min, 44px); padding: 0.6rem 0 0.6rem 1.15rem; position: relative; cursor: pointer; font-size: 0.88rem; font-weight: 600; line-height: 1.45; color: var(--ink); }
.exp-share-disclosure > summary::-webkit-details-marker { display: none; }
.exp-share-disclosure > summary::before { content: ''; position: absolute; left: 0.2rem; top: calc(0.6rem + 0.42em); border-style: solid; border-width: 0.3em 0 0.3em 0.45em; border-color: transparent transparent transparent currentColor; transition: transform 0.15s ease; }
.exp-share-disclosure[open] > summary::before { transform: rotate(90deg); }
.exp-share-rcard-acts .exp-share-disclosure > summary { font-weight: 400; font-size: 0.84rem; padding-top: 0.35rem; padding-bottom: 0.35rem; }
.exp-share-rcard-acts .exp-share-disclosure > summary::before { top: calc(0.35rem + 0.42em); }
.exp-share-rcard-acts ul { list-style: none; padding-left: 0; }
.exp-share-raw pre { margin: 0; padding: 0.6rem; max-height: 280px; overflow: auto; font-size: 0.75rem; background: var(--panel); border-radius: 6px; white-space: pre-wrap; overflow-wrap: anywhere; }
.exp-share-custody { font-size: 0.84rem; line-height: 1.45; display: flex; flex-direction: column; gap: 0.25rem; }
.exp-share-custody p { margin: 0 0 0.35rem; }
.exp-share-signin { display: flex; flex-direction: column; gap: 0.6rem; align-items: flex-start; max-width: 520px; }
.exp-share-signin h3 { margin: 0; }
.exp-share-signin p { margin: 0; line-height: 1.45; }
.exp-share-dialog { position: absolute; z-index: 2; top: 50%; left: 50%; transform: translate(-50%, -50%); width: min(440px, calc(100% - 2rem)); max-height: calc(100% - 2rem); overflow: auto; background: var(--paper); color: var(--ink); border-radius: 12px; border: 1px solid var(--hairline); padding: 1.1rem 1.25rem; display: flex; flex-direction: column; gap: 0.6rem; box-shadow: 0 18px 48px color-mix(in srgb, var(--surface-dark) 25%, transparent); }
.exp-share-dialog h2 { margin: 0; font-size: 1.05rem; }
.exp-share-join { width: min(520px, calc(100% - 2rem)); }
.exp-share-join-title { overflow-wrap: anywhere; }
.exp-share-join-from { overflow-wrap: anywhere; word-break: break-all; }
.exp-share-join-from:lang(ko) { word-break: keep-all; }
.exp-share-signin-wait { display: flex; flex-direction: column; gap: 0.5rem; max-width: 560px; }
.exp-share-signin-wait p { margin: 0; }
.exp-share-signin-wait .exp-inline-link { font-size: 0.88rem; }
.exp-share-signin .exp-share-form, .exp-share-acct .exp-share-form, .exp-share-join .exp-share-form { max-width: 560px; }
.exp-share-dialog p { margin: 0; line-height: 1.45; font-size: 0.9rem; }
.exp-share-danger { color: var(--danger); border-color: color-mix(in srgb, var(--danger) 45%, var(--hairline)); }
.exp-share-toast { position: fixed; z-index: 63; left: 50%; bottom: 1.25rem; transform: translateX(-50%); display: flex; align-items: center; gap: 0.75rem; padding: 0.35rem 0.5rem 0.35rem 1rem; border-radius: 10px; background: var(--ink); color: var(--paper); font-size: 0.88rem; max-width: calc(100vw - 2rem); }
.exp-share-toast[hidden] { display: none; }
.exp-share-toast .exp-btn--quiet { color: var(--paper); }
.exp-share-split { display: grid; grid-template-columns: minmax(280px, 420px) minmax(0, 1fr); align-items: stretch; }
.exp-share-list { padding: 1rem 1.25rem 0 0; display: flex; flex-direction: column; gap: 1rem; border-right: 1px solid var(--hairline); }
.exp-share-detail { padding: 1rem 0 0 1.5rem; display: flex; flex-direction: column; gap: 0.85rem; min-width: 0; }
.exp-share-sec-row { display: flex; align-items: center; justify-content: space-between; gap: 0.75rem; margin-bottom: 0.4rem; }
.exp-share-sec-h { margin: 0; font-size: 0.95rem; font-weight: 600; }
.exp-share-acct { display: flex; flex-direction: column; gap: 0.65rem; padding: 0.85rem 0.95rem; border: 1px solid var(--hairline); border-radius: 8px; background: var(--cream-bright); }
.exp-share-acct p { margin: 0; line-height: 1.45; }
.exp-share-acct .exp-share-form { margin-top: 0.35rem; }
.exp-share-lrow { appearance: none; width: 100%; text-align: left; display: flex; gap: 0.6rem; align-items: center; padding: 0.55rem 0.65rem; min-height: var(--touch-min, 44px); border: 1px solid var(--hairline); border-radius: 8px; background: var(--paper); color: var(--ink); font: inherit; cursor: pointer; }
.exp-share-lrow--on { border-color: var(--orange); background: var(--orange-wash); }
.exp-share-mrow { display: flex; gap: 0.6rem; align-items: center; flex-wrap: wrap; padding: 0.4rem 0; border-bottom: 1px solid var(--hairline); }
.exp-share-by { display: flex; gap: 0.75rem; align-items: center; }
.exp-share-by p, .exp-share-by h2 { margin: 0; }
.exp-share-form { display: flex; flex-direction: column; gap: 0.45rem; max-width: 560px; }
.exp-share-input-row { display: flex; gap: 0.5rem; }
.exp-share-input-row .exp-input { flex: 1; min-height: var(--touch-min, 44px); }
.exp-share-invite { display: flex; flex-direction: column; gap: 0.45rem; padding: 0.85rem 1rem; border: 1px solid var(--hairline); border-radius: 10px; background: var(--cream-bright); }
.exp-share-invite p { margin: 0; line-height: 1.45; font-size: 0.86rem; }
.exp-share-invite-link { display: flex; gap: 0.5rem; align-items: center; flex-wrap: wrap; }
.exp-share-invite-link code, .exp-share-raw-ref { font-size: 0.78rem; overflow-wrap: anywhere; background: var(--panel); padding: 0.3rem 0.45rem; border-radius: 6px; }
.exp-share-danger-zone p { margin: 0.25rem 0 0.5rem; font-size: 0.86rem; line-height: 1.45; }
.exp-share-recv, .exp-share-link { display: flex; flex-direction: column; gap: 0.75rem; }
.exp-share-recv-foot { display: flex; flex-direction: column; gap: 0.35rem; border-top: 1px solid var(--hairline); padding-top: 0.75rem; }
.exp-share-recv-foot p { margin: 0; font-size: 0.86rem; line-height: 1.45; }
.exp-share-link .exp-back-btn, .exp-share-recv .exp-back-btn { display: none; align-self: flex-start; }
@media (max-width: 560px) {
  .exp-share-act-split { grid-template-columns: 1fr; }
}
@media (max-width: 960px) {
  .exp-share-pane-switch { display: flex; }
  .exp-share-cols { grid-template-columns: 1fr; }
  .exp-share-cols--choose .exp-share-preview, .exp-share-cols--preview .exp-share-controls { display: none; }
  .exp-share-preview { position: static; }
  .exp-share-overlay { padding: calc(var(--window-top, 0px) + 12px) 12px 12px; }
  .exp-share-sheet { width: 100%; max-height: calc(100dvh - var(--window-top, 0px) - 24px); border-radius: 12px; }
  .exp-share-split { grid-template-columns: 1fr; }
  .exp-share-list { padding-right: 0; border-right: 0; }
  .exp-share-detail { padding-left: 0; }
  .exp-share-split--open .exp-share-list { display: none; }
  .exp-share-split:not(.exp-share-split--open) .exp-share-detail { display: none; }
  .exp-share-link .exp-back-btn, .exp-share-recv .exp-back-btn { display: inline-flex; }
}
`;

  // The experience has changed, so what is known of who has it can be from before. The
  // rows stay until it has been read again.
  function changed(exp) {
    answers += 1;
    if (!S.shares.get(expKeyOf(exp))?.data) return;
    loadShares(exp, true).then(() => {
      if (app && sameExperience(exp)) app.renderDetail();
    });
  }

  // Where the owner is in sharing, for the way back. Never what they chose in a
  // share: that is asked about, and isn't kept.
  const place = () => (S.tab === 'yours' ? null : { tab: S.tab, person: S.peopleSel, received: S.recvSel });

  function comeBack(kept) {
    if (!kept || !panel) return;
    S.peopleSel = kept.person;
    S.recvSel = kept.received;
    selectTab(kept.tab);
  }

  window.ExperiencesSharing = Object.freeze({ mount, reset, detailActionsHtml, detailSharedHtml, changed, unsaved, place, comeBack });
})();
