// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';
  const endpoint = '/app/settings/api/lunchmoney';
  const developersUrl = 'https://my.lunchmoney.app/developers';
  const HEALTH_HREF = '/app/health/';
  const ESTIMATE_POLL_MS = 400;
  const SYNC_POLL_MS = 1500;
  const KNOWN_ERRORS = ['token', 'selection', 'changed', 'limited', 'timeout', 'expired'];
  const msg = (key, args = []) => global.JournalI18n.render('journal.window.' + key, args);
  const t = (key, args = []) => msg('sources.lunchmoney.' + key, args);
  const action = key => msg('sources.selective.action.' + key);
  const state = key => msg('sources.catalog.sync.status.' + key);

  function normalizeAccountItems(preview) {
    if (Array.isArray(preview.account_items)) return preview.account_items;
    return Object.entries(preview.accounts || {}).map(([key, name]) => ({
      key,
      name,
      kind: key === 'cash' ? 'cash' : key.split('.')[0],
      active: true,
    }));
  }

  function mount(ctx, root, frame) {
    const doc = global.document;
    const make = (tag, cls, content, attrs) => frame.text(doc, tag, cls, content, attrs);
    let disposed = false;
    let ready = false;
    let busySeq = 0;
    let view = 'list'; // 'list' | 'setup' | 'choose' | 'estimating' | 'review' | 'disconnect'
    let navSeq = 0;
    let pollSeq = 0;
    let session = null; // { attempt, id, name, accountItems, selected: Set<string>, expectedBudget }
    let estimatingActive = false;
    let activeEstimateJobId = null;
    let estimatePollTimer = 0;
    let syncPollTimer = 0;
    let lastBadgeSig = null;
    let lastListKey = '';

    const ended = () => disposed || ctx.disposed;
    const schedule = (fn, ms) => (typeof ctx.setTimeout === 'function' ? ctx.setTimeout(fn, ms) : global.setTimeout(fn, ms));
    const unschedule = id => {
      if (!id) return;
      if (typeof ctx.clearTimeout === 'function') ctx.clearTimeout(id);
      else global.clearTimeout(id);
    };

    function clearEstimateTimer() {
      unschedule(estimatePollTimer);
      estimatePollTimer = 0;
    }

    function clearSyncTimer() {
      unschedule(syncPollTimer);
      syncPollTimer = 0;
      pollSeq += 1;
    }

    function cancelSetupSession() {
      clearEstimateTimer();
      estimatingActive = false;
      activeEstimateJobId = null;
      if (session && session.attempt) {
        const attempt = session.attempt;
        session = null;
        ctx.fetch(endpoint, {
          method: 'POST',
          credentials: 'same-origin',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ action: 'setup_cancel', attempt }),
        }).catch(() => {});
      } else {
        session = null;
      }
    }

    function cancelInflightEstimate() {
      clearEstimateTimer();
      if (estimatingActive && session && session.attempt) {
        const attempt = session.attempt;
        const jobId = activeEstimateJobId;
        estimatingActive = false;
        activeEstimateJobId = null;
        if (jobId != null) {
          ctx.fetch(endpoint, {
            method: 'POST',
            credentials: 'same-origin',
            headers: { 'Content-Type': 'application/json' },
            body: JSON.stringify({ action: 'estimate_cancel', attempt, job_id: jobId }),
          }).catch(() => {});
        }
      }
    }

    async function request(command, params = {}) {
      const response = await ctx.fetch(endpoint, command ? {
        method: 'POST', credentials: 'same-origin', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ action: command, ...params }),
      } : { credentials: 'same-origin', cache: 'no-store' });
      let data = {};
      try { data = await response.json(); } catch (_) {}
      if (!response.ok) throw new Error((data && data.reason_code) || 'failed');
      return data;
    }

    function panel(status) {
      const shell = frame.renderDetailShell(doc, { title: t('name'), lede: t('description'), state: status });
      root.replaceChildren(shell.card);
      return shell.body;
    }

    function note(parent, value) {
      parent.appendChild(make('p', 'ss-helper-note', value));
    }

    function clearErrors(parent) {
      if (!parent || typeof parent.querySelectorAll !== 'function') return;
      parent.querySelectorAll('[data-lm-error]').forEach(el => el.remove());
    }

    function fail(parent, code) {
      clearErrors(parent);
      const key = KNOWN_ERRORS.includes(code) ? code : 'failed';
      const notice = frame.renderNotice(doc, { text: t('error.' + key), tone: 'err' });
      notice.setAttribute('data-lm-error', 'true');
      parent.appendChild(notice);
    }

    function runWithBusy(errorParent, btn, run) {
      return async () => {
        if (busySeq === navSeq || ended()) return;
        const mySeq = navSeq;
        clearErrors(errorParent);
        busySeq = mySeq;
        btn.disabled = true;
        const working = errorParent.appendChild(make('span', 'ss-helper-note', msg('health.status.working'), { role: 'status' }));
        try { await run(); }
        catch (error) { if (!ended() && mySeq === navSeq) fail(errorParent, error.message); }
        finally {
          if (busySeq === mySeq) busySeq = 0;
          btn.disabled = false;
          working.remove();
        }
      };
    }

    function button(parent, title, run, primary = false, type = 'button', attrs, errorParent = parent) {
      const btn = parent.appendChild(make('button', primary ? 'ss-btn pri' : 'ss-btn', title, { type, ...(attrs || {}) }));
      const invoke = runWithBusy(errorParent, btn, run);
      btn.addEventListener('click', (e) => {
        if (type === 'submit' && e && typeof e.preventDefault === 'function') e.preventDefault();
        invoke();
      });
      return { btn, invoke };
    }

    function plainButton(parent, title, onClick, primary = false, attrs) {
      const btn = parent.appendChild(make('button', primary ? 'ss-btn pri' : 'ss-btn', title, { type: 'button', ...(attrs || {}) }));
      btn.addEventListener('click', onClick);
      return btn;
    }

    const actions = parent => parent.appendChild(make('div', 'ss-act-row'));
    const cancelToList = (row, errorHost) => {
      const host = errorHost || row.parentNode || row;
      let cancelling = false;
      const btn = plainButton(row, action('cancel'), async () => {
        if (cancelling || ended()) return;
        cancelling = true;
        btn.disabled = true;
        clearEstimateTimer();
        estimatingActive = false;
        activeEstimateJobId = null;
        if (session && session.attempt) {
          const attempt = session.attempt;
          const mySeq = navSeq;
          clearErrors(host);
          try {
            await request('setup_cancel', { attempt });
          } catch (err) {
            cancelling = false;
            btn.disabled = false;
            if (err && err.message !== 'expired') {
              if (!ended() && mySeq === navSeq) fail(host, err.message);
              return;
            }
          }
        }
        session = null;
        cancelling = false;
        btn.disabled = false;
        if (!ended()) await load();
      });
      return btn;
    };

    function setup(body, back, expectedBudget, initialError) {
      clearSyncTimer();
      cancelInflightEstimate();
      session = null;
      view = 'setup';
      navSeq += 1;
      const seq = navSeq;
      if (initialError) fail(body, initialError);
      note(body, t('trust'));
      const devNote = body.appendChild(make('p', 'ss-helper-note', null));
      const devLink = frame.link(doc, 'ss-inline-link', t('developers.link'), developersUrl);
      devLink.setAttribute('target', '_blank');
      devLink.setAttribute('rel', 'noopener noreferrer');
      devNote.appendChild(devLink);

      const form = body.appendChild(make('form', 'ss-field-grp', null));
      const field = form.appendChild(make('div', 'ss-field', null));
      field.appendChild(make('label', 'ss-field-lbl', t('token'), { for: 'lunchmoney-token' }));
      const pwWrap = field.appendChild(make('div', 'ss-pw-wrap', null));
      const input = pwWrap.appendChild(make('input', 'ss-input', null, {
        id: 'lunchmoney-token', type: 'password', autocomplete: 'off', spellcheck: 'false', autocapitalize: 'none',
      }));
      let showToken = false;
      const pwToggle = pwWrap.appendChild(make('button', 'ss-pw-toggle', msg('sources.selective.action.show'), {
        type: 'button', 'aria-pressed': 'false', 'data-pw-toggle': 'lunchmoney-token',
      }));
      pwToggle.addEventListener('click', () => {
        showToken = !showToken;
        input.setAttribute('type', showToken ? 'text' : 'password');
        input.type = showToken ? 'text' : 'password';
        pwToggle.setAttribute('aria-pressed', showToken ? 'true' : 'false');
        pwToggle.textContent = msg(showToken ? 'sources.selective.action.hide' : 'sources.selective.action.show');
      });

      const row = actions(form);
      const { invoke } = button(row, t('choose'), async () => {
        const token = input.value.trim();
        const params = expectedBudget ? { token, expected_id: expectedBudget } : { token };
        const preview = await request('preview', params);
        input.value = '';
        if (ended() || seq !== navSeq || view !== 'setup') return;
        session = {
          attempt: preview.attempt,
          id: preview.id,
          name: preview.name,
          accountItems: normalizeAccountItems(preview),
          selected: new Set(),
          expectedBudget: expectedBudget || null,
        };
        choose();
      }, true, 'submit', null, body);
      form.addEventListener('submit', (e) => {
        if (e && typeof e.preventDefault === 'function') e.preventDefault();
        invoke();
      });
      if (back) cancelToList(row, body);
    }

    function openExpiredSetup(expectedBudget) {
      session = null;
      const body = panel('ready_to_set_up');
      setup(body, true, expectedBudget, 'expired');
    }

    function accountLabel(key) {
      if (key === 'cash') return t('cash');
      const found = session && session.accountItems.find(item => item.key === key);
      return found ? found.name : key;
    }

    function choose(initialError) {
      if (!session) { load(); return; }
      clearSyncTimer();
      clearEstimateTimer();
      estimatingActive = false;
      view = 'choose';
      navSeq += 1;
      const body = panel('setting_up');
      body.appendChild(make('h2', null, session.name));
      note(body, t('history'));
      if (initialError) fail(body, initialError);
      const list = body.appendChild(make('div', 'ss-choice-list'));
      const checks = session.accountItems.map(item => {
        const label = list.appendChild(make('label', 'ss-choice-row'));
        const left = label.appendChild(make('span', 'ss-choice-row-l'));
        const input = left.appendChild(make('input', null, null, { type: 'checkbox', value: item.key }));
        input.checked = session.selected.has(item.key);
        left.appendChild(make('span', 'ss-choice-row-t', item.key === 'cash' ? t('cash') : item.name));
        const right = label.appendChild(make('span', 'ss-choice-row-r'));
        if (item.key !== 'cash') {
          right.appendChild(make('span', 'ss-choice-sub-tag', t(item.kind)));
        }
        if (item.active === false) {
          right.appendChild(make('span', 'ss-pill st-off', t('inactive'), { 'data-account-inactive': 'true' }));
        }
        input.addEventListener('change', () => {
          if (input.checked) session.selected.add(item.key);
          else session.selected.delete(item.key);
        });
        return { key: item.key, input };
      });
      const row = actions(body);
      plainButton(row, t('estimate'), () => {
        clearErrors(body);
        const chosen = checks.filter(c => c.input.checked).map(c => c.key);
        session.selected = new Set(chosen);
        if (!chosen.length) {
          fail(body, 'selection');
          return;
        }
        startEstimate();
      }, true);
      cancelToList(row, body);
    }

    function formatEstimateProgress(progress) {
      if (progress && progress.current_year) {
        const qty = Number(progress.transactions || 0);
        return t('estimating.progress', [
          ['quantity', qty],
          ['year', String(progress.current_year)],
          ['count', frame.formatCount(qty)],
        ]);
      }
      return t('estimating');
    }

    function mountEstimatingView(initialProgress, resumedJobId) {
      if (!session) { load(); return; }
      clearSyncTimer();
      clearEstimateTimer();
      view = 'estimating';
      navSeq += 1;
      const seq = navSeq;
      estimatingActive = true;
      activeEstimateJobId = resumedJobId != null ? resumedJobId : null;
      const attempt = session.attempt;
      const expectedBudget = session.expectedBudget;
      const selected = Array.from(session.selected);

      const body = panel('setting_up');
      body.appendChild(make('h2', null, session.name));
      for (const key of selected) note(body, accountLabel(key));
      const statusEl = body.appendChild(make('p', 'ss-helper-note', formatEstimateProgress(initialProgress), {
        role: 'status',
        'data-lm-progress': 'true',
      }));
      const row = actions(body);
      plainButton(row, action('cancel'), () => {
        if (!estimatingActive) return;
        cancelInflightEstimate();
        if (!ended() && session) choose();
      }, false, { 'data-lm-cancel-estimate': 'true' });

      const poll = async () => {
        if (ended() || seq !== navSeq || view !== 'estimating' || !estimatingActive || !session || session.attempt !== attempt) return;
        try {
          const st = await request('estimate_status', { attempt });
          if (ended() || seq !== navSeq || view !== 'estimating' || !estimatingActive || !session || session.attempt !== attempt) return;
          if (st.state === 'running' || st.state === 'idle') {
            statusEl.textContent = formatEstimateProgress(st.progress);
            estimatePollTimer = schedule(poll, ESTIMATE_POLL_MS);
          } else if (st.state === 'ready') {
            clearEstimateTimer();
            estimatingActive = false;
            activeEstimateJobId = null;
            showReview(st.estimate);
          } else if (st.state === 'failed') {
            clearEstimateTimer();
            estimatingActive = false;
            activeEstimateJobId = null;
            choose(st.reason_code || 'failed');
          } else if (st.state === 'expired') {
            clearEstimateTimer();
            estimatingActive = false;
            activeEstimateJobId = null;
            openExpiredSetup(expectedBudget);
          } else if (st.state === 'cancelled') {
            clearEstimateTimer();
            estimatingActive = false;
            activeEstimateJobId = null;
            choose();
          }
        } catch (err) {
          if (ended() || seq !== navSeq || view !== 'estimating' || !estimatingActive) return;
          clearEstimateTimer();
          estimatingActive = false;
          activeEstimateJobId = null;
          if (err.message === 'expired') openExpiredSetup(expectedBudget);
          else choose(err.message);
        }
      };

      if (resumedJobId != null) {
        estimatePollTimer = schedule(poll, ESTIMATE_POLL_MS);
        return;
      }

      request('estimate_start', { attempt, selected }).then(started => {
        const startedJobId = started && started.job_id != null ? started.job_id : null;
        if (ended() || seq !== navSeq || view !== 'estimating' || !estimatingActive || !session || session.attempt !== attempt) {
          if (startedJobId != null) {
            ctx.fetch(endpoint, {
              method: 'POST',
              credentials: 'same-origin',
              headers: { 'Content-Type': 'application/json' },
              body: JSON.stringify({ action: 'estimate_cancel', attempt, job_id: startedJobId }),
            }).catch(() => {});
          }
          return;
        }
        activeEstimateJobId = startedJobId;
        estimatePollTimer = schedule(poll, ESTIMATE_POLL_MS);
      }).catch(err => {
        if (ended() || seq !== navSeq || view !== 'estimating' || !estimatingActive) return;
        clearEstimateTimer();
        estimatingActive = false;
        activeEstimateJobId = null;
        if (err.message === 'expired') openExpiredSetup(expectedBudget);
        else choose(err.message);
      });
    }

    function startEstimate() {
      mountEstimatingView(null, null);
    }

    function renderEstimateGloss(summary) {
      const nodes = [];
      if (summary.approximate && !summary.unknown) {
        nodes.push(make('span', null, t('estimate.approx'), { 'data-lm-approx': 'true' }));
      }
      if (summary.unknown || summary.segments > 0) {
        nodes.push(make('p', 'ss-helper-note', t('estimate.gloss.plain')));
      }
      return nodes;
    }

    function showReview(summary) {
      if (!session) { load(); return; }
      clearEstimateTimer();
      estimatingActive = false;
      view = 'review';
      navSeq += 1;
      const seq = navSeq;
      const selected = Array.from(session.selected);
      const review = panel('setting_up');
      review.appendChild(make('h2', null, session.name));
      for (const key of selected) note(review, accountLabel(key));

      if (!summary.unknown && typeof summary.transactions === 'number' && summary.transactions > 0) {
        const oldest = frame.formatMonthYear(summary.oldest_date, ctx.timeZone);
        const newest = frame.formatMonthYear(summary.newest_date, ctx.timeZone);
        const spanText = oldest && newest && oldest !== newest
          ? t('estimate.span', [
            ['quantity', summary.transactions],
            ['count', frame.formatCount(summary.transactions)],
            ['oldest', oldest],
            ['newest', newest],
          ])
          : t('estimate.count', [
            ['quantity', summary.transactions],
            ['count', frame.formatCount(summary.transactions)],
          ]);
        review.appendChild(make('p', 'ss-helper-note', spanText, { 'data-lm-span': 'true' }));
      }

      const estimateUnit = key => msg('sources.selective.estimate.' + key, [
        ['quantity', summary[key]], ['count', frame.formatCount(summary[key])],
      ]);
      const glossNodes = renderEstimateGloss(summary);
      if (summary.unknown) {
        review.appendChild(frame.renderEstimateBand(doc, {
          isZero: true,
          zeroLine: t('estimate.unknown'),
          glossNodes,
        }));
      } else if (summary.segments === 0) {
        review.appendChild(frame.renderEstimateBand(doc, {
          isZero: true,
          zeroLine: t('estimate.zero'),
          glossNodes,
        }));
      } else {
        review.appendChild(frame.renderEstimateBand(doc, {
          isZero: false,
          units: [estimateUnit('segments'), estimateUnit('days'), estimateUnit('thoughts')],
          glossNodes,
        }));
      }
      if (summary.paused) note(review, msg('import.bulk.paused'));
      note(review, t('trust'));

      const controls = actions(review);
      button(controls, t('start'), async () => {
        if (!session) return;
        const attempt = session.attempt;
        const expectedBudget = session.expectedBudget;
        try {
          const statusData = await request('connect', { attempt, selected });
          if (ended() || seq !== navSeq || view !== 'review') return;
          session = null;
          renderList(statusData);
        } catch (err) {
          if (ended() || seq !== navSeq || view !== 'review') return;
          if (err.message === 'expired') {
            openExpiredSetup(expectedBudget);
            return;
          }
          throw err;
        }
      }, true, 'button', null, review);
      plainButton(controls, t('back'), () => choose(), false, { 'data-lm-back': 'true' });
      cancelToList(controls, review);
    }

    async function manage(command, params) {
      clearSyncTimer();
      const seq = navSeq;
      try {
        const data = await request(command, params);
        if (!ended() && seq === navSeq) renderList(data);
      } catch (error) {
        if (!ended() && seq === navSeq) await load(error.message);
      }
    }

    function formatSyncStatus(b) {
      const p = b.progress;
      if (p && p.phase === 'checking') return t('syncing.checking');
      if (p && p.current_year) {
        const qty = Number(p.transactions || 0);
        return t('syncing.year', [
          ['quantity', qty],
          ['year', String(p.current_year)],
          ['count', frame.formatCount(qty)],
        ]);
      }
      return t('syncing');
    }

    function budget(parent, b) {
      const body = parent.appendChild(make('section', 'ha-panel'));
      body.appendChild(make('h2', null, b.name));
      if (!b.connected) { note(body, state('disconnected')); return; }
      for (const [key, name] of Object.entries(b.accounts)) note(body, key === 'cash' ? t('cash') : name);
      if (b.checked) body.appendChild(frame.renderFactsList(doc, [{
        label: msg('sources.email.steady.fact.last.checked'),
        value: new Date(b.checked * 1000).toLocaleString(undefined, { timeZone: ctx.timeZone }),
      }]));
      if (b.paused) {
        note(body, state('paused'));
      } else if (b.syncing) {
        body.appendChild(make('p', 'ss-helper-note', formatSyncStatus(b), {
          role: 'status',
          'data-lm-syncing': 'true',
        }));
      } else if (b.error) {
        fail(body, b.error);
      } else if (b.backfill_incomplete) {
        const notice = frame.renderNotice(doc, { text: t('backfill.incomplete') });
        notice.setAttribute('data-lm-incomplete', 'true');
        body.appendChild(notice);
      }

      const row = actions(body);
      const params = { id: b.id };
      if (!b.paused) {
        const { btn } = button(row, msg('sources.email.steady.action.check'), () => manage('sync', params), true, 'button', { 'data-lm-check': String(b.id) }, body);
        if (b.syncing) {
          btn.disabled = true;
          btn.setAttribute('disabled', 'disabled');
        }
      }
      const toggle = b.paused ? 'resume' : 'pause';
      button(row, msg('sources.photos.action.' + toggle), () => manage(toggle, params), false, 'button', null, body);
      plainButton(row, msg('sources.syncs.action.reconnect'), () => {
        clearSyncTimer();
        setup(panel('ready_to_set_up'), true, b.id);
      }, false, { 'data-lm-reconnect': String(b.id) });
      plainButton(row, action('disconnect'), () => {
        clearSyncTimer();
        view = 'disconnect';
        navSeq += 1;
        const confirmation = panel('on');
        confirmation.appendChild(make('h2', null, b.name));
        note(confirmation, t('remove'));
        const controls = actions(confirmation);
        button(controls, action('disconnect'), () => manage('disconnect', params), true, 'button', null, confirmation);
        cancelToList(controls, confirmation);
      }, false, { 'data-lm-disconnect': String(b.id) });
    }

    function scheduleSyncPoll() {
      clearSyncTimer();
      if (ended() || view !== 'list' || doc.visibilityState === 'hidden') return;
      const seq = navSeq;
      const pSeq = pollSeq;
      syncPollTimer = schedule(async () => {
        syncPollTimer = 0;
        if (ended() || view !== 'list' || seq !== navSeq || pSeq !== pollSeq || doc.visibilityState === 'hidden') return;
        try {
          const data = await request();
          if (ended() || view !== 'list' || seq !== navSeq || pSeq !== pollSeq) return;
          const nextKey = JSON.stringify(data);
          if (nextKey !== lastListKey) {
            renderList(data);
          } else {
            scheduleSyncPoll();
          }
        } catch (_) {
          if (!ended() && view === 'list' && seq === navSeq && pSeq === pollSeq) scheduleSyncPoll();
        }
      }, SYNC_POLL_MS);
    }

    function renderList(data, error) {
      clearSyncTimer();
      view = 'list';
      navSeq += 1;
      lastListKey = error ? '' : JSON.stringify(data);
      const budgets = Array.isArray(data && data.budgets) ? data.budgets : [];
      const active = budgets.filter(b => b.connected);
      const anySyncing = active.some(b => !b.paused && b.syncing);
      const anyIncomplete = active.some(b => !b.paused && !b.error && b.backfill_incomplete);
      const pageState = !active.length ? 'ready_to_set_up'
        : active.every(b => b.paused) ? 'paused'
        : active.some(b => b.error && !b.paused && !b.syncing) ? 'needs_attention'
        : (anySyncing || anyIncomplete) ? 'setting_up'
        : 'on';
      const body = panel(pageState);
      if (error && !active.some(b => b.error === error)) fail(body, error);
      budgets.forEach(b => budget(body, b));
      if (!active.length) {
        setup(body, false);
      } else {
        plainButton(body, t('add'), () => {
          clearSyncTimer();
          setup(panel('ready_to_set_up'), true);
        }, false, { 'data-lm-add': 'true' });
      }
      const badgeSig = pageState + ':' + active.length + ':' + active.filter(b => b.error && !b.paused).length;
      if (badgeSig !== lastBadgeSig) {
        lastBadgeSig = badgeSig;
        frame.notifyBadgesRefresh?.();
      }
      if (anySyncing && view === 'list') {
        scheduleSyncPoll();
      }
    }

    async function load(error) {
      clearSyncTimer();
      clearEstimateTimer();
      estimatingActive = false;
      activeEstimateJobId = null;
      session = null;
      navSeq += 1;
      const seq = navSeq;
      let data;
      try { data = await request(); }
      catch (problem) {
        if (ended() || seq !== navSeq) return;
        view = 'list';
        const body = panel('unavailable');
        fail(body, problem.message);
        plainButton(body, action('try.again'), () => load());
      }
      if (ended() || seq !== navSeq) return;
      if (!ready && ctx.ready) { ctx.ready(data ? 'content' : 'error'); ready = true; }
      if (!data) return;
      if (data.pending_setup && typeof data.pending_setup === 'object' && data.pending_setup.attempt) {
        const ps = data.pending_setup;
        session = {
          attempt: ps.attempt,
          id: ps.id,
          name: ps.name || '',
          accountItems: normalizeAccountItems(ps),
          selected: new Set(Array.isArray(ps.selected) ? ps.selected : []),
          expectedBudget: ps.expected_id || null,
        };
        if (ps.state === 'ready' && ps.estimate) {
          showReview(ps.estimate);
        } else if (ps.state === 'running') {
          mountEstimatingView(ps.progress || null, ps.job_id != null ? ps.job_id : 0);
        } else {
          choose(ps.state === 'failed' ? (ps.reason_code || 'failed') : (error || null));
        }
        frame.notifyBadgesRefresh?.();
        return;
      }
      renderList(data, error);
    }

    if (ctx && typeof ctx.on === 'function') {
      ctx.on(doc, 'visibilitychange', () => {
        if (ended()) return;
        if (doc.visibilityState === 'hidden') {
          clearSyncTimer();
        } else if (view === 'list') {
          scheduleSyncPoll();
        }
      });
    }

    load();
    return {
      dispose() {
        disposed = true;
        clearSyncTimer();
        clearEstimateTimer();
        estimatingActive = false;
      },
    };
  }
  global.SolSelectiveSync.registerDetail('lunchmoney', { mount });
})(typeof window !== 'undefined' ? window : globalThis);
