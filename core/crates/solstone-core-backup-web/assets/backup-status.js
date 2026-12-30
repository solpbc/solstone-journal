// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Read-only presentation shared by Backup and Health. Recorded results are
// history, not a coverage, freshness or destination-integrity assessment.
(function () {
  const BACKUP_ERROR_REASONS = {
    "linked_chronicle": window.JournalI18n.render('journal.window.backup.linked.chronicle'),
    "incomplete": window.JournalI18n.render('journal.window.backup.status.window.explanation.some.of.your.journal.couldn.t'),
    "repo_missing": window.JournalI18n.render('journal.window.backup.status.window.explanation.your.backup.destination.couldn.t.be'),
    "locked": window.JournalI18n.render('journal.window.backup.status.window.explanation.the.backup.lock.was.already.held'),
    "auth_failed": window.JournalI18n.render('journal.window.backup.status.window.explanation.the.backup.key.couldn.t.open'),
    "timeout": window.JournalI18n.render('journal.window.backup.status.window.explanation.it.ran.out.of.time'),
    "_missing": window.JournalI18n.render('journal.window.backup.status.window.explanation.the.reason.wasn.t.recorded'),
    "restic_unavailable": window.JournalI18n.render('journal.window.backup.status.window.explanation.encrypted.backup.can.t.run.on'),
    "rclone_unavailable": window.JournalI18n.render('journal.window.backup.status.window.explanation.encrypted.backup.can.t.reach.storage'),
    "backup_unavailable": window.JournalI18n.render('journal.window.backup.status.window.explanation.this.computer.can.t.set.up'),
    "failed": window.JournalI18n.render('journal.window.backup.status.window.explanation.the.backup.tool.stopped.with.an'),
    "unknown": window.JournalI18n.render('journal.window.backup.status.window.explanation.the.backup.tool.stopped.for.a'),
    "broker_unreachable": window.JournalI18n.render('journal.window.backup.status.window.explanation.encrypted.backup.couldn.t.be.reached'),
    "broker_error": window.JournalI18n.render('journal.window.backup.status.window.explanation.encrypted.backup.didn.t.return.usable'),
    "hosted_entitlement_inactive": window.JournalI18n.render('journal.window.backup.status.window.explanation.encrypted.backup.isn.t.turned.on'),
    "binding_invalid": window.JournalI18n.render('journal.window.backup.status.window.explanation.this.computer.s.link.to.encrypted'),
    "binding_superseded": window.JournalI18n.render('journal.window.backup.status.window.explanation.another.copy.of.your.journal.took'),
    "repository_unsupported": window.JournalI18n.render('journal.window.backup.status.window.explanation.the.repository.in.your.backup.settings')
};
  const unavailable = window.JournalI18n.render('journal.window.backup.status.window.explanation.backup.status.is.unavailable.right.now');
  const incomplete = BACKUP_ERROR_REASONS.incomplete;
  const qualification = window.JournalI18n.render('journal.window.backup.status.window.explanation.these.are.recorded.results.they.don');
  const operationKinds = {
    enable: 'setup', enable_hosted: 'setup', rotate: 'rotate', teardown: 'stop',
    restore: 'restore', restore_hosted: 'restore', restore_recovery: 'restore',
    offload: 'prepare', offload_restore: 'restore', offload_approve: 'approve',
  };
  const operationPhases = {
    setting_up: 'active', restoring: 'active', rotating: 'active', tearing_down: 'active',
    cancelling: 'cancelling', cleanup_pending: 'cleanup', done: 'completed', error: 'failed',
    degraded: 'degraded', refused: 'refused', needs_subscription: 'subscription',
  };

  // The journal decides both of these. 'standing' is what the operation means to
  // the owner, 'answer' what is recorded; here they only pick words.
  const standings = ['running', 'stuck', 'trouble', 'subscription', 'question', 'cancelled', 'done'];
  const answers = {
    taken_over: ['journal.window.backup.status.backup.off.superseded', 'attention'],
    off: ['journal.window.backup.status.backup.off', 'neutral'],
    check_failed: ['journal.window.backup.status.window.explanation.the.last.recorded.backup.spot.check', 'attention'],
    partly_copied: ['journal.window.backup.status.window.explanation.the.latest.recorded.backup.copy.is', 'attention'],
    earlier_setup: ['journal.window.backup.status.attempt.earlier.setup', 'neutral'],
    never_ran: ['journal.window.backup.status.window.explanation.backup.is.on.the.latest.attempt', 'unavailable'],
    paused: null,
    working: null,
  };
  answers.check_overdue = answers.check_failed;
  answers.cannot_tell = answers.never_ran;
  for (const failed of ['needs_owner', 'failing_for_a_while', 'try_failed', 'try_failed_somewhere']) {
    answers[failed] = ['journal.window.backup.status.window.explanation.the.latest.recorded.backup.attempt.failed', 'attention'];
  }

  // Turning on or off that stopped to ask the owner something. The Backup page
  // asks it; nothing went wrong.
  function operationAsks(operation) {
    return operation?.standing === 'question';
  }

  function operationText(operation, form) {
    const phase = operation.standing === 'cancelled' ? 'cancelled' : operationPhases[operation.phase];
    return window.JournalI18n.render(`journal.window.backup.status.activity.${phase}.${form}`, [
      ['operation_kind', operationKinds[operation.kind]],
    ]);
  }

  const record = value => value !== null && typeof value === 'object' && !Array.isArray(value);
  const optionalRecord = value => value === null || value === undefined || record(value);
  const moment = (time, form) => typeof time === 'number' && Number.isFinite(time) && time > 0
    && Number.isFinite(new Date(time * 1000).getTime())
    ? (window.JournalFormat?.[form]
        ? window.JournalFormat[form](time * 1000)
        : new Date(time * 1000).toLocaleString(window.JournalI18n.formatLocale))
    : null;
  const date = time => moment(time, 'relativeTimestamp');

  // 'checked_subset' is restic's --read-data-subset selector, shaped 'n/m':
  // the run read one of m equal parts of the pack data, and n only says which
  // part this week's turn landed on. It is never a count of snapshots or of
  // parts checked, so the sentence reports one part out of m and nothing else.
  function verificationSubsetLine(value) {
    if (typeof value !== 'string' || !/^\d+\/\d+$/.test(value)) return '';
    const [selected, total] = value.split('/').map(Number);
    if (!Number.isSafeInteger(selected) || !Number.isSafeInteger(total)
        || selected <= 0 || total <= 0 || selected > total) return '';
    if (total === 1) return window.JournalI18n.render('journal.window.backup.verification.parts.checked.all');
    return window.JournalI18n.render('journal.window.backup.verification.parts.checked', [
      ['parts_quantity', window.JournalI18n.cardinalQuantity(total)], ['parts', String(total)],
    ]);
  }

  const attemptOutcomes = { ok: 'completed', error: 'failed', never: 'never-recorded', cleared_superseded: 'could-not-run' };
  const checkOutcomes = { ok: 'completed', error: 'failed', skipped: 'could-not-run' };

  function resultText(result, verification = false, extraDetail = '') {
    const outcomes = verification ? checkOutcomes : attemptOutcomes;
    if (!record(result) || !Object.hasOwn(outcomes, result.status)) {
      return window.JournalI18n.render('journal.window.backup.status.outcome.unknown');
    }
    let detail = '';
    if (!verification && result.status === 'error') {
      detail = Object.hasOwn(BACKUP_ERROR_REASONS, result.error_reason)
        ? BACKUP_ERROR_REASONS[result.error_reason] : BACKUP_ERROR_REASONS._missing;
    }
    if (!verification && result.status === 'ok' && result.error_reason === 'incomplete') {
      detail = incomplete;
    }
    if (verification && result.status === 'ok') {
      detail = verificationSubsetLine(result.checked_subset);
    }
    const combinedDetail = [detail, extraDetail].filter(Boolean).join(' ');
    const at = date(result.time);
    if (result.finished === false) {
      return window.JournalI18n.render(`journal.window.backup.status.check.unfinished.date.${at ? 'known' : 'unknown'}`,
        at ? [['recorded_at', at]] : undefined);
    }
    const args = [['outcome', outcomes[result.status]]];
    if (at) args.push(['recorded_at', at]);
    const message = window.JournalI18n.render(
      `journal.window.backup.status.check.result.date.${at ? 'known' : 'unknown'}.${combinedDetail ? 'sentence' : 'label'}`,
      args,
    );
    return combinedDetail ? `${message} ${combinedDetail}` : message;
  }

  function lastSuccessfulCopy(attempt) {
    const saved = record(attempt) && Object.hasOwn(attempt, 'last_success')
      ? attempt.last_success : attempt;
    return saved?.status === 'ok' && date(saved.time) ? saved : null;
  }

  // A copy that used today's destination and credentials is the ordinary case,
  // so only the other two are worth a sentence.
  function copySetupNote(matches) {
    if (matches === true) return '';
    const state = matches === false ? 'earlier' : 'unknown';
    return window.JournalI18n.render('journal.window.backup.status.copy.setup', [['state', state]]);
  }

  // Whether a scheduled or asked-for backup is running now. A run is recorded
  // only when it ends, so this is from the live status the page already hears.
  function running() {
    const tasks = window.appEvents?.latestStatus?.('supervisor')?.tasks;
    return Array.isArray(tasks) && tasks.some(task => task?.name === 'maintenance:backup:run');
  }

  // When the next backup is due, or was due if none has finished since. Null when
  // the schedule gives no time, when its time is one the recorded attempt already
  // met, and while other backup work is running.
  function nextBackup(snapshot) {
    const schedule = snapshot.schedule;
    const due = schedule?.enabled === true ? schedule.next_due : null;
    if (!date(due) || due <= snapshot.last_backup?.time || operationActive(snapshot.operation)) return null;
    return [['due_at', date(due)], ['state', due * 1000 > Date.now() ? 'ahead' : 'passed']];
  }

  // The summary says when the next backup is due beside a finished one. Every
  // other state keeps its own line here.
  function scheduleNote(snapshot) {
    if (!snapshot.enabled || Number.isInteger(snapshot.paused_at)) return '';
    if (select(snapshot).saysNext) return '';
    if (running()) return window.JournalI18n.render('journal.window.backup.status.schedule.running');
    const next = nextBackup(snapshot);
    if (next) return window.JournalI18n.render('journal.window.backup.status.schedule.next.due', next);
    const enabled = snapshot.schedule?.enabled;
    const state = enabled === true ? 'scheduled' : enabled === false ? 'off' : 'unknown';
    return window.JournalI18n.render('journal.window.backup.status.schedule.configuration', [['state', state]]);
  }

  function select(snapshot) {
    if (!record(snapshot) || typeof snapshot.enabled !== 'boolean' || !Object.hasOwn(answers, snapshot.answer)
        || !['last_backup', 'last_verification', 'operation'].every(key => Object.hasOwn(snapshot, key))
        || !optionalRecord(snapshot.last_backup) || !optionalRecord(snapshot.last_verification)
        || !optionalRecord(snapshot.operation)) {
      return { text: unavailable, tone: 'unavailable', snapshot: null };
    }
    const operation = snapshot.operation;
    if (operation && (!Object.hasOwn(operationKinds, operation.kind)
        || !Object.hasOwn(operationPhases, operation.phase) || !standings.includes(operation.standing))) {
      return { text: unavailable, tone: 'unavailable', snapshot: null };
    }
    const attempt = snapshot.last_backup;
    let [message, tone] = answers[snapshot.answer] ?? [];
    let args, saysFinished = false, saysNext = false;
    if (snapshot.answer === 'paused') {
      // A pause is the owner's choice: neutral, and never read as failing or stale.
      const paused = moment(snapshot.paused_at, 'datedTimestamp');
      tone = 'neutral';
      message = paused ? 'journal.window.backup.status.paused.on.date'
        : 'journal.window.backup.status.window.explanation.you.paused.backup.the.date.isn';
      args = paused ? [['paused_at', paused]] : undefined;
    } else if (snapshot.answer === 'working' && date(attempt?.time)) {
      const runs = running();
      const next = runs ? null : nextBackup(snapshot);
      tone = 'neutral';
      message = `journal.window.backup.status.last.attempt.completed.${runs ? 'running' : next ? 'next.due' : 'date'}`;
      args = [['completed_at', date(attempt.time)], ...(next ?? [])];
      saysFinished = true;
      saysNext = runs || Boolean(next);
    } else if (!message) {
      [message, tone] = answers.never_ran;
    }
    let text = window.JournalI18n.render(message, args);
    // An operation is activity, never proof that the next copy succeeded. A
    // prior failed/incomplete result stays visible even while work is active.
    if (operation && !['done', 'question'].includes(operation.standing)) {
      text = `${operationText(operation, 'sentence')} ${text}`;
      if (['stuck', 'trouble'].includes(operation.standing)) tone = 'attention';
    }
    return { text, tone, snapshot, saysFinished, saysNext };
  }

  // 'status' is what the read came back with when it gave no backup status: an
  // HTTP status, or 0 when nothing answered.
  function renderSummary(element, snapshot, status = 200) {
    const view = select(snapshot);
    if (element) {
      element.textContent = view.text;
      element.dataset.tone = view.tone;
      renderWayOut(element, view, status);
    }
    return view;
  }

  const SUPPORT_URL = 'https://support.solstone.app/';
  const FAILING_BACKUP_ARTICLE_URL = 'https://support.solstone.app/kb/when-encrypted-backup-keeps-failing';
  const failingBackupAnswers = new Set([
    'needs_owner', 'failing_for_a_while', 'try_failed', 'try_failed_somewhere',
    'partly_copied', 'taken_over',
  ]);
  // Our words are the whole cause of these, so no message is missing.
  const explained = ['hosted_entitlement_inactive', 'binding_superseded', 'repository_unsupported',
    'backup_only_held', 'backup_only_unplaced', 'backup_running', 'backup_busy'];

  const stepText = step => window.JournalI18n.render(`journal.window.backup.status.step.${step.replaceAll('_', '.')}`);

  function failedOperation(snapshot) {
    return ['stuck', 'trouble'].includes(snapshot?.operation?.standing) ? snapshot.operation : null;
  }

  // Every result the two pages show that failed or stored only a part, with what
  // was saved about it. The latest attempt and the last check are the ones a
  // summary can be about.
  function troubles(snapshot) {
    const attempt = snapshot.last_backup;
    const success = lastSuccessfulCopy(attempt);
    const check = snapshot.last_verification;
    const operation = failedOperation(snapshot);
    const partial = result => result?.status === 'ok' && result.error_reason === 'incomplete';
    const found = [];
    const add = (fact, result, code) => found.push({
      fact, code, detail: result.detail, message: result.error_text,
      label: window.JournalI18n.render(`journal.window.backup.status.fact.${fact}`),
    });
    if (partial(attempt) || ['error', 'cleared_superseded'].includes(attempt?.status)) {
      add('latest.attempt', attempt, attempt.error_reason);
    }
    // A partial copy that is also the latest attempt is said once.
    if (partial(success) && !partial(attempt)) add('last.success', success, success.error_reason);
    // An older version saved any failed check as damage, so its code says too much.
    if (check?.status === 'error') add('last.check', check, check.proven === false ? null : check.reason);
    if (operation) add('operation', operation, operation.reason_code);
    return found;
  }

  function wayOut(view, status) {
    if (!view.snapshot) {
      // Never what came back: a page about unreadable settings can quote them.
      const answer = !status ? 'no answer' : `HTTP ${status}${status < 400 ? ', not a backup status' : ''}`;
      const message = `/app/backup/status: ${answer}`;
      return { says: stepText('reload'), help: { message }, article: null, results: [{ message }] };
    }
    const { next, answer } = view.snapshot;
    const results = troubles(view.snapshot);
    const about = !next ? 'operation' : ['check_failed', 'check_overdue'].includes(answer) ? 'last.check' : 'latest.attempt';
    const result = results.find(({ fact }) => fact === about);
    const reason = next?.reason && (Object.hasOwn(BACKUP_ERROR_REASONS, next.reason)
      ? BACKUP_ERROR_REASONS[next.reason] : BACKUP_ERROR_REASONS._missing);
    return {
      says: [reason, next?.guidance, next?.step && stepText(next.step)].filter(Boolean).join(' '),
      help: next || failedOperation(view.snapshot)
        ? { code: result?.code, message: result?.message || view.text } : null,
      article: next && failingBackupAnswers.has(answer) ? FAILING_BACKUP_ARTICLE_URL : null,
      results,
    };
  }

  function articleAction(url) {
    const action = document.createElement('a');
    action.className = 'backup-way-out-article';
    action.href = url;
    action.target = '_blank';
    action.rel = 'noopener noreferrer';
    action.setAttribute('data-solstone-outside', '');
    action.textContent = window.JournalI18n.render('journal.window.backup.status.link.failing.guide');
    return action;
  }

  function helpAction(help, heading) {
    const reports = window.CONVEY_SETTINGS?.reportingEnabled !== false && window.convey?.reportError;
    const action = document.createElement(reports ? 'button' : 'a');
    action.className = 'backup-way-out-help';
    action.textContent = window.JournalI18n.render('journal.window.health.link.label.get.help');
    if (reports) {
      action.type = 'button';
      action.addEventListener('click', () => window.convey.reportError({
        app: help.app || 'backup', heading, apiError: { reasonCode: help.code, message: help.message },
      }));
    } else {
      action.href = SUPPORT_URL;
      action.target = '_blank';
      action.rel = 'noopener noreferrer';
      action.setAttribute('data-solstone-outside', '');
    }
    return action;
  }

  function errorDetails(results) {
    const details = document.createElement('details');
    const summary = document.createElement('summary');
    summary.textContent = window.JournalI18n.render('journal.window.backup.status.visible.text.technical.details');
    details.appendChild(summary);
    const line = (tag, text) => {
      const element = document.createElement(tag);
      element.textContent = text;
      details.appendChild(element);
      return element;
    };
    for (const { label, code, detail, message } of results) {
      const codes = [code, detail].filter(value => typeof value === 'string' && value).join(', ');
      if (label) line('p', codes ? `${label}: ${codes}` : label);
      if (message) {
        const said = line('pre', message);
        said.setAttribute('dir', 'ltr');
        said.setAttribute('lang', 'en');
      } else if (!explained.includes(code)) {
        line('p', window.JournalI18n.render('journal.window.backup.status.no.message')).className = 'backup-way-out-none';
      }
    }
    return details;
  }

  const drawn = new WeakMap();

  // The reason and the step, a way to get help, and the error itself. The page
  // reads its status every few seconds, so this is drawn again only when what it
  // says has changed: a new drawing drops the focus and any selected text.
  function renderWayOut(summary, view, status) {
    const section = summary.closest('section');
    const block = section?.querySelector('[data-backup-way-out]');
    if (!block) return;
    const { says, help, article, results } = wayOut(view, status);
    const content = JSON.stringify([says, help, article, results, view.text]);
    if (drawn.get(block) === content) return;
    drawn.set(block, content);

    const manage = section.querySelector('[data-backup-manage]');
    const focused = document.activeElement;
    const fold = block.querySelector('details');
    const wasOpen = Boolean(fold?.open);
    const wasIn = !focused ? '' : focused === manage ? 'manage'
      : focused === fold?.querySelector('summary') ? 'summary'
      : focused === block.querySelector('.backup-way-out-article') ? '.backup-way-out-article'
      : focused === block.querySelector('.backup-way-out-help') ? '.backup-way-out-help' : '';

    // Health's own link stands beside the way out, and last on its card without one.
    if (manage && !help) section.appendChild(manage);
    block.replaceChildren();
    if (says) {
      const paragraph = document.createElement('p');
      paragraph.textContent = says;
      block.appendChild(paragraph);
    }
    if (help) {
      const actions = document.createElement('div');
      actions.className = 'backup-way-out-actions';
      if (manage) actions.appendChild(manage);
      if (article) actions.appendChild(articleAction(article));
      actions.appendChild(helpAction(help, view.text));
      block.appendChild(actions);
    }
    if (results.length) {
      const details = errorDetails(results);
      details.open = wasOpen;
      block.appendChild(details);
    }
    block.hidden = !block.children.length;

    if (!wasIn) return;
    const target = wasIn === 'manage' ? manage : block.querySelector(wasIn);
    if (!target) summary.setAttribute('tabindex', '-1');
    (target || summary).focus();
  }

  // One check that couldn't finish is made up for by the next, while there is one.
  function checkText(snapshot) {
    const check = snapshot.last_verification;
    if (check?.status == null) return window.JournalI18n.render('journal.window.backup.copy.management.status.labels.not.yet');
    if (check.status !== 'error' || check.finished !== false || !snapshot.enabled
        || Number.isInteger(snapshot.paused_at) || snapshot.checks_scheduled !== true) return resultText(check, true);
    const at = date(check.time);
    return window.JournalI18n.render(`journal.window.backup.status.check.unfinished.weekly.date.${at ? 'known' : 'unknown'}`,
      at ? [['recorded_at', at]] : undefined);
  }

  function renderFacts(element, snapshot) {
    if (!element) return;
    element.replaceChildren();
    if (!select(snapshot).snapshot) return;
    const attempt = snapshot.last_backup;
    const success = lastSuccessfulCopy(attempt);
    const operation = operationAsks(snapshot.operation) ? null : snapshot.operation;
    const facts = [
      [window.JournalI18n.render('journal.window.backup.status.fact.name'), !snapshot.enabled ? window.JournalI18n.render('journal.window.backup.status.fact.off') : Number.isInteger(snapshot.paused_at)
        ? (date(snapshot.paused_at) ? window.JournalI18n.render('journal.window.backup.status.paused.label.date', [['paused_at', date(snapshot.paused_at)]]) : window.JournalI18n.render('journal.window.backup.status.window.explanation.paused.by.you.date.isn.t'))
        : window.JournalI18n.render('journal.window.backup.status.fact.on')],
      ...(operation
        ? [[window.JournalI18n.render('journal.window.backup.status.fact.operation'), operationText(operation, 'label')]] : []),
      [window.JournalI18n.render('journal.window.backup.status.fact.latest.attempt'), resultText(attempt)],
      [window.JournalI18n.render('journal.window.backup.status.fact.last.success'), success
        ? resultText(success, false, copySetupNote(snapshot.last_success_current_setup))
        : window.JournalI18n.render('journal.window.backup.status.outcome.unknown')],
      [window.JournalI18n.render('journal.window.backup.status.fact.last.check'), checkText(snapshot)],
    ];
    const list = document.createElement('dl');
    for (const [label, value] of facts) {
      const row = document.createElement('div');
      const term = document.createElement('dt');
      term.textContent = label;
      const description = document.createElement('dd');
      description.textContent = value;
      row.append(term, description);
      list.appendChild(row);
    }
    element.appendChild(list);
    const schedule = scheduleNote(snapshot);
    if (schedule) {
      const note = document.createElement('p');
      note.textContent = schedule;
      element.appendChild(note);
    }
    const note = document.createElement('p');
    note.className = 'backup-history-note';
    note.textContent = qualification;
    element.appendChild(note);
  }

  const terminalPhases = new Set(['done', 'error', 'needs_subscription', 'degraded', 'refused']);

  function operationActive(operation) {
    return Boolean(operation) && !terminalPhases.has(operation.phase);
  }

  function cleanupRequired(state) {
    return state?.operation?.phase === 'cleanup_pending'
      || state?.cleanup_admission === 'pending'
      || state?.cleanup_admission === 'contended';
  }

  function managedMode(state) {
    return Boolean(state?.enabled) || state?.mode === 'operated';
  }

  function initialPanel(state) {
    // Match turnOn while setup is running, before the journal reports enabled.
    if (state?.operation?.kind === 'enable' && state.operation.phase === 'setting_up' && !cleanupRequired(state)) {
      return 'management';
    }
    if (operationActive(state?.operation) || cleanupRequired(state)) {
      return managedMode(state) ? 'management' : 'destination';
    }
    if (managedMode(state)) return 'management';
    if (state?.recovery_key_confirmed === true) return 'destination';
    return 'intro';
  }

  window.BackupStatus = {
    select,
    renderSummary,
    renderFacts,
    lastSuccessfulCopy,
    copySetupNote,
    scheduleNote,
    running,
    resultText,
    verificationSubsetLine,
    errorReasons: BACKUP_ERROR_REASONS,
    operationActive,
    operationAsks,
    failedOperation,
    helpAction,
    errorDetails,
    cleanupRequired,
    managedMode,
    initialPanel,
  };
})();
