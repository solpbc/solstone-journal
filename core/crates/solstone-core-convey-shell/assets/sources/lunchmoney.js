// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';
  const endpoint = '/app/settings/api/lunchmoney';
  const developersUrl = 'https://my.lunchmoney.app/developers';
  const ESTIMATE_POLL_MS = 400;
  const SYNC_POLL_MS = 1500;
  // A new token is tried with Lunch Money before the journal answers.
  const SLOW_MS = 180000;
  // How long the look right before a change may hold it up.
  const BEFORE_BOUNDS = { firstByteMs: 10000, stallMs: 10000 };
  // The reply of a change that wasn't sent after all.
  const UNSENT = {};
  const KNOWN_ERRORS = ['token', 'selection', 'changed', 'limited', 'timeout', 'expired'];
  // Message names are written whole: the build reads them to know what this
  // view needs.
  const render = (id, args = []) => global.JournalI18n.render(id, args);
  const t = (key, args) => render('journal.window.sources.lunchmoney.' + key, args);
  const action = key => render('journal.window.sources.selective.action.' + key);
  const state = key => render('journal.window.sources.catalog.sync.status.' + key);
  const post = (command, params) => ({
    method: 'POST', headers: { 'Content-Type': 'application/json' }, noAuthRedirect: true,
    body: JSON.stringify({ action: command, ...params }),
  });
  const words = code => t('error.' + (KNOWN_ERRORS.includes(code) ? code : 'failed'));
  const find = (status, id) => (status?.budgets || []).find(b => b.id === id);
  const same = (keys, others) => keys.length === others.length && keys.every(key => others.includes(key));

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
    let reported = '';
    let busySeq = 0;
    let view = 'list'; // 'list' | 'setup' | 'choose' | 'estimating' | 'review' | 'disconnect'
    let navSeq = 0;
    let session = null; // { attempt, id, name, accountItems, selected: Set<string>, expectedBudget, job }
    let status = null; // the last one that was read
    let statusReads = 0;
    let looking = null; // the last look-up of a token, for the owner to cancel
    let stopPoll = null;
    let lastBadgeSig = null;
    let lastListKey = '';
    let listWords = '', listOf = null; // what is said above the list, and of which budget
    let home = false; // the list, or the form there is while it is empty
    // Changes nothing has confirmed yet, by subject, with the view that told
    // so. A later status can.
    const unconfirmed = new Map();
    let doubted = null; // the last of them the owner was told about
    // Changes on their way, and whether a return came meanwhile. It is read for
    // when they have ended, unless the page has read again by itself since.
    let changing = 0, owed = false;

    const ended = () => disposed || ctx.disposed;

    function go(next) {
      view = next;
      home = next === 'list';
      navSeq += 1;
      stopPoll?.();
      stopPoll = null;
    }

    function poll(fn, ms) {
      let out = false;
      stopPoll = ctx.visibleInterval(async () => {
        if (out) return;
        out = true;
        try { await fn(); } finally { out = false; }
      }, ms);
    }

    function take(read) {
      statusReads += 1;
      status = read;
      unconfirmed.forEach(({ shown }, subject) => {
        if (shown(read)) forget(subject);
      });
    }
    function forget(subject) {
      unconfirmed.delete(subject);
      global.SolWrites.settled(ctx, subject);
    }
    async function readStatus(fresh = true, from = ctx, options = {}) {
      owed = false;
      statusReads += 1;
      const asked = statusReads;
      const read = await from.read(endpoint, { fresh, ...options });
      if (asked === statusReads && !ended()) take(read);
      return read;
    }
    // What is so right before a change goes, which can be newer than what is
    // drawn. It answers also when the page has gone, so the change can end.
    const readBefore = () => readStatus(true, global.SolWrites.page(),
      { scope: 'shell', bounds: BEFORE_BOUNDS, retry: false }).catch(() => null);

    // Sends one change and answers with its reply, if it came. Throws what to
    // tell the owner when nothing shows that it was made. `already` lists the
    // refusals that can also mean it was made before, and `at` is the view
    // that will tell a doubt. `shown` gets what was so before the change if it
    // is `compared` with that, or null when no read said so, and `made` takes
    // over what a reply without the budgets says. With `anew` each press is a
    // change of its own, unless it answers that the one before still runs. `of`
    // names the budget and `done` says that it was made, both for an owner who
    // has gone on to another screen. `arrived` gets the reply, also of one that
    // nobody waits for any more.
    async function change(command, params, {
      subject, kind, repeatable, limitMs, shown, compared = false, anew = null, refused = [], already = [], made = () => {}, arrived = () => {}, at = view, of, done,
    }) {
      const where = global.location.pathname;
      const keep = reply => {
        unconfirmed.delete(subject);
        if (reply.budgets) take(reply);
        else made(reply);
      };
      let proves = null;
      const settle = () => {
        let before = null;
        proves = read => shown(read, before);
        return global.SolWrites.settle(ctx, {
          subject, kind, repeatable, limitMs, shown: proves,
          intent: JSON.stringify([command, params]),
          refused: [...refused, ...already],
          send: async () => {
            // A doubt about an earlier one must not settle this one.
            unconfirmed.delete(subject);
            if (compared) before = await readBefore();
            if (compared && ended()) {
              notify(global.SolWrites.unsettledText('not_sent'), of, where);
              return UNSENT;
            }
            const reply = await ctx.read(endpoint, post(command, params));
            if (!reply?.budgets && !reply?.attempt && !reply?.state) throw new Error('unreadable reply');
            arrived(reply);
            return reply;
          },
          check: () => readStatus(),
          late: result => takeLate(subject, at, result, { keep, of, done }),
        });
      };
      let result = await settle();
      // The one before was made after all, and this press asks for one of its own.
      if (anew && result.earlier && !ended() && !anew()) result = await settle();
      if (result.value === UNSENT) result = { state: 'not_sent' };
      const code = result.error?.reasonCode;
      let saved = result.state === 'saved';
      if (result.state === 'refused' && already.includes(code)) saved = await readStatus().then(proves, () => false);
      if (saved) {
        keep(result.value || {});
        return result.value || {};
      }
      if (result.state === 'unconfirmed') {
        unconfirmed.set(subject, { shown: proves, at });
        doubted = subject;
      }
      const error = new Error(result.state);
      error.code = code;
      error.words = result.state === 'dropped' ? '' : global.SolWrites.unsettledText(result.state) || reason(result);
      throw error;
    }
    const reason = result => (result.state === 'denied' && result.error?.payload?.error) || words(result.error?.reasonCode);

    // The answer to a change the owner was told couldn't be confirmed.
    async function takeLate(subject, at, result, { keep, of, done }) {
      // A view has one place for it, which another message can have taken.
      const doubt = () => (doubted === subject && at === view
        ? Array.from(root.querySelectorAll('[data-lm-error]')).find(el => el.textContent === global.SolWrites.unsettledText('unconfirmed')) : null);
      unconfirmed.delete(subject);
      if (result.state === 'saved') {
        const value = result.value || {};
        // The budgets of so late a reply can be older than what was read since.
        if (!value.budgets) keep(value);
        const read = await readStatus().then(() => true, () => false);
        if (ended()) return;
        if (value.budgets && !read) keep(value);
        if (doubt()) draw();
        else if (home) drawChangedList();
        else tell(done, of);
        return;
      }
      const text = reason(result);
      const notice = doubt();
      if (!notice) {
        tell(text, of);
        return;
      }
      if (at === 'list') listWords = text;
      notice.replaceChildren(make('span', null, text));
    }

    function notify(title, of, action = global.location.pathname) {
      global.AppServices?.notifications?.show({ icon: 'triangle-alert', title, message: of, action });
    }
    // For a change that ended after the owner went to another screen.
    function tell(text, of) {
      if (text && !ended()) notify(text, of);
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

    function fail(parent, text) {
      clearErrors(parent);
      if (!text) return;
      const notice = frame.renderNotice(doc, { text, tone: 'err' });
      notice.setAttribute('data-lm-error', 'true');
      parent.appendChild(notice);
    }

    // Keeps a return's read until what a press began has ended.
    async function during(work) {
      changing += 1;
      try { await work(); } finally {
        changing -= 1;
        if (owed) refresh();
      }
    }

    function runWithBusy(errorParent, btn, run) {
      return async () => {
        if (busySeq === navSeq || ended()) return;
        const mySeq = navSeq;
        clearErrors(errorParent);
        listWords = '';
        busySeq = mySeq;
        btn.disabled = true;
        const working = errorParent.appendChild(make('span', 'ss-helper-note', render('journal.window.health.status.working'), { role: 'status' }));
        await during(async () => {
          try { await run(); }
          catch (error) { if (!ended() && mySeq === navSeq) fail(errorParent, error.words ?? words()); }
          finally {
            if (busySeq === mySeq) busySeq = 0;
            btn.disabled = false;
            working.remove();
          }
        });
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
    // What a cancel is known to have made, in case the next read gets no answer.
    function setupOver(attempt) {
      if (status.pending_setup?.attempt === attempt) take({ ...status, pending_setup: null });
    }
    const cancelSetup = attempt => change('setup_cancel', { attempt }, {
      subject: 'lunchmoney setup ' + attempt,
      repeatable: true,
      refused: ['expired', 'storage'],
      shown: read => read.pending_setup?.attempt !== attempt,
      made: () => setupOver(attempt),
    });
    const cancelToList = (row, errorHost) => {
      const host = errorHost || row.parentNode || row;
      const btn = plainButton(row, action('cancel'), () => during(async () => {
        if (btn.disabled || ended()) return;
        btn.disabled = true;
        if (!session) {
          if (looking) looking.cancelled = true;
          await load();
          return;
        }
        const { attempt } = session;
        const seq = navSeq;
        clearErrors(host);
        try {
          await cancelSetup(attempt);
        } catch (error) {
          btn.disabled = false;
          if (error.code !== 'expired') {
            if (!ended() && seq === navSeq) fail(host, error.words);
            return;
          }
          setupOver(attempt);
        }
        await readStatus().catch(() => {});
        if (!ended() && (seq === navSeq || session?.attempt === attempt)) draw();
      }));
      return btn;
    };

    function setup(body, back, expectedBudget, initialWords) {
      session = null;
      go('setup');
      const seq = navSeq;
      if (initialWords) fail(body, initialWords);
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
      const pwToggle = pwWrap.appendChild(make('button', 'ss-pw-toggle', render('journal.window.sources.selective.action.show'), {
        type: 'button', 'aria-pressed': 'false', 'data-pw-toggle': 'lunchmoney-token',
      }));
      pwToggle.addEventListener('click', () => {
        showToken = !showToken;
        input.setAttribute('type', showToken ? 'text' : 'password');
        input.type = showToken ? 'text' : 'password';
        pwToggle.setAttribute('aria-pressed', showToken ? 'true' : 'false');
        pwToggle.textContent = render(showToken ? 'journal.window.sources.selective.action.hide' : 'journal.window.sources.selective.action.show');
      });

      const row = actions(form);
      const { invoke } = button(row, t('choose'), async () => {
        const token = input.value.trim();
        const params = expectedBudget ? { token, expected_id: expectedBudget } : { token };
        const mine = looking = { cancelled: false, asks: JSON.stringify(params) };
        try {
          await change('preview', params, {
            subject: 'lunchmoney setup',
            kind: 'lunchmoney-setup',
            limitMs: SLOW_MS,
            // Each comes before the setup there was is replaced.
            refused: ['token', 'changed', 'busy', 'limited', 'timeout', 'unavailable', 'response', 'storage'],
            compared: true,
            shown: (read, before) => Boolean(before && read.pending_setup)
              && read.pending_setup.attempt !== before.pending_setup?.attempt
              && (read.pending_setup.expected_id || null) === (expectedBudget || null),
            made: preview => {
              if (preview.attempt) take({ ...status, pending_setup: { ...preview, expected_id: expectedBudget } });
            },
            // Another token pressed since may be refused, and leave this one there.
            arrived: preview => {
              if (mine.cancelled && !ended() && (looking?.asks !== mine.asks || looking.cancelled)) cancelSetup(preview.attempt).catch(() => {});
            },
          });
          // The same token pressed again is the same look-up.
          if (mine.cancelled && looking?.cancelled && !ended()) await cancelSetup(status.pending_setup?.attempt).catch(() => {});
        } finally { if (looking === mine) looking = null; }
        input.value = '';
        if (ended() || seq !== navSeq) return;
        openSession(status.pending_setup);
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
      setup(body, true, expectedBudget, words('expired'));
    }

    function openSession(pending) {
      session = {
        attempt: pending.attempt,
        id: pending.id,
        name: pending.name || '',
        accountItems: normalizeAccountItems(pending),
        selected: new Set(Array.isArray(pending.selected) ? pending.selected : []),
        expectedBudget: pending.expected_id || null,
        // The last estimate that was started. Cancelling one takes a number too.
        job: (pending.job_id || 0) - (pending.state === 'cancelled' ? 1 : 0),
      };
    }

    function accountLabel(key) {
      if (key === 'cash') return t('cash');
      const found = session && session.accountItems.find(item => item.key === key);
      return found ? found.name : key;
    }

    function choose(initialWords) {
      if (!session) { load(); return; }
      go('choose');
      const body = panel('setting_up');
      body.appendChild(make('h2', null, session.name));
      note(body, t('history'));
      if (initialWords) fail(body, initialWords);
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
          fail(body, words('selection'));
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

    // Nobody waits for this: another estimate, or the end of the setup, stops
    // it too.
    function stopEstimate(attempt, job) {
      const subject = 'lunchmoney estimate ' + attempt + ' ' + job;
      change('estimate_cancel', { attempt, job_id: job }, {
        subject,
        repeatable: true,
        refused: ['expired', 'storage'],
        shown: read => read.pending_setup?.attempt !== attempt || read.pending_setup.job_id !== job,
      }).catch(() => forget(subject));
    }

    function mountEstimatingView(initialProgress, resumedJobId) {
      if (!session) { load(); return; }
      go('estimating');
      const seq = navSeq;
      let job = resumedJobId;
      const { attempt, expectedBudget, job: before } = session;
      const selected = Array.from(session.selected);
      const live = () => !ended() && seq === navSeq;

      const body = panel('setting_up');
      body.appendChild(make('h2', null, session.name));
      for (const key of selected) note(body, accountLabel(key));
      const statusEl = body.appendChild(make('p', 'ss-helper-note', formatEstimateProgress(initialProgress), {
        role: 'status',
        'data-lm-progress': 'true',
      }));
      const row = actions(body);
      plainButton(row, action('cancel'), () => {
        if (!live()) return;
        choose();
        if (job != null) stopEstimate(attempt, job);
      }, false, { 'data-lm-cancel-estimate': 'true' });

      const leave = (code, text) => {
        if (code === 'expired') openExpiredSetup(expectedBudget);
        else choose(text);
      };
      const ask = async () => {
        let st;
        try {
          // It reads, so one that hangs is a miss like any other.
          st = await ctx.read(endpoint, { ...post('estimate_status', { attempt }), bounds: global.READ_BOUNDS.read });
        } catch (error) {
          // Without a reason of the setup's own this read only missed: the
          // estimate goes on.
          if (live() && ['expired', 'storage'].includes(error.reasonCode)) leave(error.reasonCode, error.payload?.error || words(error.reasonCode));
          return;
        }
        if (!live()) return;
        if (st.state === 'running' || st.state === 'idle') statusEl.textContent = formatEstimateProgress(st.progress);
        else if (st.state === 'ready') showReview(st.estimate);
        else if (st.state === 'failed') choose(words(st.reason_code));
        else if (st.state === 'expired') leave('expired');
        else if (st.state === 'cancelled') choose();
      };
      if (job != null) {
        poll(ask, ESTIMATE_POLL_MS);
        return;
      }

      const subject = 'lunchmoney estimate ' + attempt;
      // The same estimate asked for again before this one was answered.
      const joined = () => view === 'estimating' && session?.attempt === attempt;
      during(() => change('estimate_start', { attempt, selected }, {
        subject,
        kind: 'lunchmoney-estimate',
        at: 'choose',
        refused: ['selection', 'expired', 'storage'],
        shown: read => {
          const pending = read.pending_setup;
          return pending?.attempt === attempt && pending.job_id > before
            && ['running', 'ready', 'failed'].includes(pending.state) && same(pending.selected || [], selected);
        },
        made: started => {
          if (status.pending_setup?.attempt !== attempt || started.job_id == null) return;
          take({ ...status, pending_setup: { ...status.pending_setup, state: 'running', job_id: started.job_id, selected } });
        },
      }).then(started => {
        const startedJob = started.job_id ?? status.pending_setup?.job_id;
        if (session?.attempt === attempt) session.job = startedJob;
        if (live()) {
          job = startedJob;
          poll(ask, ESTIMATE_POLL_MS);
        } else if (!ended() && !joined()) stopEstimate(attempt, startedJob);
      }, error => {
        if (live()) leave(error.code, error.words);
        else if (!ended() && !joined()) forget(subject);
      }));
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
      go('review');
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

      const estimateUnit = key => render('journal.window.sources.selective.estimate.' + key, [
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
      if (summary.paused) note(review, render('journal.window.import.bulk.paused'));
      note(review, t('trust'));

      const controls = actions(review);
      button(controls, t('start'), async () => {
        const { attempt, id, name, expectedBudget } = session;
        try {
          await change('connect', { attempt, selected }, {
            subject: 'lunchmoney budget ' + id,
            kind: 'lunchmoney-connect',
            limitMs: SLOW_MS,
            of: name,
            // All but the last come from trying the token, which is before
            // anything is saved.
            refused: ['token', 'changed', 'limited', 'timeout', 'unavailable', 'response', 'selection'],
            // The setup is over once it has connected.
            already: ['expired'],
            // Connected before with the same accounts, only the first check
            // and the fault a new token takes away can tell.
            compared: true,
            shown: (read, was) => {
              const now = find(read, id);
              const before = find(was, id);
              return Boolean(was && now?.connected) && same(Object.keys(now.accounts), selected)
                && (!before?.connected || !same(Object.keys(before.accounts), selected)
                  || Boolean(before.checked && !now.checked) || (before.error === 'token' && !now.error));
            },
          });
        } catch (error) {
          if (seq !== navSeq) tell(error.words, name);
          else if (error.code === 'expired') openExpiredSetup(expectedBudget);
          else throw error;
          return;
        }
        if (!ended() && (seq === navSeq || view === 'list' || session?.attempt === attempt)) renderList(status);
      }, true, 'button', null, review);
      plainButton(controls, t('back'), () => choose(), false, { 'data-lm-back': 'true' });
      cancelToList(controls, review);
    }

    const MANAGE = {
      sync: ({ id }) => ({
        subject: 'lunchmoney check ' + id,
        kind: 'lunchmoney-check',
        already: ['selection', 'busy'],
        compared: true,
        // Unless the one before is still running.
        anew: () => Boolean(find(status, id)?.syncing),
        shown: (now, before) => Boolean(now?.connected)
          && (now.syncing || Boolean(before && (now.checked !== before.checked || now.error !== before.error))),
      }),
      pause: before => ({
        subject: 'lunchmoney pause ' + before.id, repeatable: true, already: ['selection'],
        shown: now => Boolean(now?.connected) && now.paused,
        done: state('paused'),
      }),
      resume: before => ({
        subject: 'lunchmoney pause ' + before.id, repeatable: true, already: ['selection'],
        shown: now => Boolean(now?.connected) && !now.paused,
      }),
      disconnect: before => ({
        subject: 'lunchmoney budget ' + before.id,
        kind: 'lunchmoney-disconnect',
        already: ['selection'],
        shown: now => !now?.connected,
        done: state('disconnected'),
      }),
    };

    async function manage(command, before) {
      stopPoll?.();
      stopPoll = null;
      const seq = navSeq;
      const { shown, ...rules } = MANAGE[command](before);
      let problem = '';
      try {
        await change(command, { id: before.id }, { ...rules, of: before.name, at: 'list', shown: (read, was) => shown(find(read, before.id), find(was, before.id)) });
      } catch (error) {
        problem = error.words;
      }
      if (ended()) return;
      if (seq === navSeq) {
        renderList(status, problem, before.id);
        return;
      }
      // The owner has gone on since: only the list shows what was made.
      if (view === 'list') renderList(status, listWords, listOf);
      tell(problem || (view !== 'list' && rules.done), before.name);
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
        label: render('journal.window.sources.email.steady.fact.last.checked'),
        value: frame.formatDateTime(b.checked * 1000, ctx.timeZone),
      }]));
      if (b.paused) {
        note(body, state('paused'));
      } else if (b.syncing) {
        body.appendChild(make('p', 'ss-helper-note', formatSyncStatus(b), {
          role: 'status',
          'data-lm-syncing': 'true',
        }));
      } else if (b.error) {
        fail(body, words(b.error));
      } else if (b.backfill_incomplete) {
        const notice = frame.renderNotice(doc, { text: t('backfill.incomplete') });
        notice.setAttribute('data-lm-incomplete', 'true');
        body.appendChild(notice);
      }

      const row = actions(body);
      if (!b.paused) {
        const { btn } = button(row, render('journal.window.sources.email.steady.action.check'), () => manage('sync', b), true, 'button', { 'data-lm-check': String(b.id) }, body);
        if (b.syncing) {
          btn.disabled = true;
          btn.setAttribute('disabled', 'disabled');
        }
      }
      const toggle = b.paused ? 'resume' : 'pause';
      button(row, render('journal.window.sources.photos.action.' + toggle), () => manage(toggle, b), false, 'button', null, body);
      plainButton(row, render('journal.window.sources.syncs.action.reconnect'), () => {
        setup(panel('ready_to_set_up'), true, b.id);
      }, false, { 'data-lm-reconnect': String(b.id) });
      plainButton(row, action('disconnect'), () => {
        go('disconnect');
        const confirmation = panel('on');
        confirmation.appendChild(make('h2', null, b.name));
        note(confirmation, t('remove'));
        const controls = actions(confirmation);
        button(controls, action('disconnect'), () => manage('disconnect', b), true, 'button', null, confirmation);
        cancelToList(controls, confirmation);
      }, false, { 'data-lm-disconnect': String(b.id) });
    }

    function renderList(data, problem = '', of = null) {
      go('list');
      session = null;
      lastListKey = JSON.stringify(data);
      listWords = problem;
      listOf = of;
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
      if (!active.some(b => b.id === of && b.error && words(b.error) === problem)) fail(body, problem);
      budgets.forEach(b => budget(body, b));
      if (!active.length) {
        setup(body, false);
        home = true;
      } else {
        plainButton(body, t('add'), () => setup(panel('ready_to_set_up'), true), false, { 'data-lm-add': 'true' });
      }
      const badgeSig = pageState + ':' + active.length + ':' + active.filter(b => b.error && !b.paused).length;
      if (badgeSig !== lastBadgeSig) {
        lastBadgeSig = badgeSig;
        frame.notifyBadgesRefresh?.();
      }
      if (anySyncing) poll(refresh, SYNC_POLL_MS);
    }

    // Where the last status says this source is.
    function draw(problem) {
      const pending = status.pending_setup;
      // One the owner cancelled before it was there is freed when it is.
      if (!pending?.attempt || looking?.cancelled) {
        renderList(status, problem);
        return;
      }
      openSession(pending);
      if (pending.state === 'ready' && pending.estimate) {
        showReview(pending.estimate);
      } else if (pending.state === 'running') {
        mountEstimatingView(pending.progress || null, pending.job_id != null ? pending.job_id : 0);
      } else {
        choose(pending.state === 'failed' ? words(pending.reason_code) : problem);
      }
      frame.notifyBadgesRefresh?.();
    }

    function drawChangedList() {
      if (!home || busySeq === navSeq || root.querySelector('#lunchmoney-token')?.value) return;
      if (JSON.stringify(status) !== lastListKey) renderList(status, listWords, listOf);
    }
    // Reads again what is on screen. A list is drawn again when it changed, and
    // any screen when a doubt it told is gone.
    async function refresh() {
      if (ended()) return;
      if (!status) {
        await load(true);
        return;
      }
      if (changing) {
        owed = true;
        return;
      }
      const seq = navSeq;
      const doubts = Array.from(unconfirmed).filter(([, doubt]) => doubt.at === view).map(([subject]) => subject);
      try { await readStatus(); } catch (_) { return; }
      if (ended() || seq !== navSeq || busySeq === navSeq) return;
      if (doubts.some(subject => !unconfirmed.has(subject))) draw();
      else drawChangedList();
    }

    async function load(fresh = Boolean(status)) {
      go(view);
      const seq = navSeq;
      let problem = '';
      try {
        await readStatus(fresh);
      } catch (error) {
        if (ended() || seq !== navSeq) return;
        problem = error.payload?.error || words(error.reasonCode);
        if (!status) {
          view = 'list';
          const body = panel('unavailable');
          fail(body, problem);
          plainButton(body, action('try.again'), () => load());
        } else if (global.readOutcome(error) === 'transient') problem = '';
      }
      if (ended() || seq !== navSeq) return;
      const now = status ? 'content' : 'error';
      if (reported !== now && reported !== 'content') {
        reported = now;
        ctx.ready?.(now);
      }
      if (status) draw(problem);
    }

    // A list that is syncing, and an estimate, ask by themselves.
    ctx.onReturn(() => (stopPoll ? undefined : refresh()));

    load();
    return {
      dispose() {
        disposed = true;
      },
    };
  }
  global.SolSelectiveSync.registerDetail('lunchmoney', { mount });
})(typeof window !== 'undefined' ? window : globalThis);
