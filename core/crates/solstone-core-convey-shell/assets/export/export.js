// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

(function (global) {
  'use strict';

  const API_ESTIMATE = '/app/export/api/estimate';
  const API_ESTIMATE_REFRESH = '/app/export/api/estimate/refresh';
  const API_STATE = '/app/export/api/state';
  const API_JOBS = '/app/export/api/jobs';

  const POLL_FAST_MS = 1000;
  const DOWNLOAD_ANSWER_MS = 8000;
  const POLL_READY_MS = 15000;

  function t(id, args) {
    if (!global.JournalI18n || typeof global.JournalI18n.render !== 'function') {
      return id;
    }
    return global.JournalI18n.render(id, args || []);
  }

  function formatBytes(bytes) {
    const n = Number(bytes);
    if (!Number.isFinite(n) || n <= 0) return '0 B';
    const units = ['B', 'KB', 'MB', 'GB', 'TB'];
    let value = n;
    let idx = 0;
    while (value >= 1000 && idx < units.length - 1) {
      value /= 1000;
      idx += 1;
    }
    if (idx === 0) return `${Math.round(value)} B`;
    return `${value >= 100 ? value.toFixed(0) : global.JournalI18n.decimal(value, 1)} ${units[idx]}`;
  }

  function formatRate(bytesPerSec) {
    const n = Number(bytesPerSec);
    if (!Number.isFinite(n) || n <= 0) return '';
    return `${formatBytes(n)}/s`;
  }

  function formatCount(count) {
    const n = Math.max(0, Number(count) || 0);
    try {
      return new Intl.NumberFormat(global.JournalI18n?.formatLocale || undefined).format(n);
    } catch (_) {
      return String(n);
    }
  }

  function formatDays(count) {
    const n = Math.max(0, Number(count) || 0);
    return t('journal.window.export.days.formatted', [
      ['quantity', global.JournalI18n.cardinalQuantity(n)],
      ['count', formatCount(n)],
    ]);
  }

  function formatFiles(count) {
    const n = Math.max(0, Number(count) || 0);
    return t('journal.window.export.files.formatted', [
      ['quantity', global.JournalI18n.cardinalQuantity(n)],
      ['count', formatCount(n)],
    ]);
  }

  function formatPreparedTime(isoString) {
    if (!isoString) return '';
    const date = new Date(isoString);
    if (Number.isNaN(date.getTime())) return isoString;
    try {
      const options = { hour: 'numeric', minute: '2-digit' };
      if (global.JournalClock) return global.JournalClock.formatInstant(date, options);
      const loc = (global.JournalI18n && global.JournalI18n.formatLocale) || undefined;
      return date.toLocaleTimeString(loc, options);
    } catch (_err) {
      return isoString;
    }
  }

  // A copy prepared today says its time. One from an earlier day says which
  // day too, on the journal's own calendar.
  function preparedArgs(isoString) {
    const time = formatPreparedTime(isoString);
    const date = new Date(isoString);
    const clock = global.JournalClock;
    if (!isoString || Number.isNaN(date.getTime()) || !clock) return { dated: false, args: [['when', time]] };
    const key = clock.dayKey(date);
    return key === clock.today()
      ? { dated: false, args: [['when', time]] }
      : { dated: true, args: [['day', global.JournalI18n.dateInSentence(global.JournalFormat.dayFull(key))], ['time', time]] };
  }

  // A finished size with the day and time it was counted, so a page left open
  // never calls an old one new. While a new count runs it is the last one, and
  // says so.
  function sizedText(estimate) {
    const date = new Date(estimate.measured_at);
    return t(estimate.status === 'measuring' ? 'journal.window.export.sized.counting.again' : 'journal.window.export.sized.on.date', [
      ['measured_at', global.JournalFormat ? global.JournalFormat.timestamp(date) : date.toLocaleString(global.JournalI18n?.formatLocale)],
      ['days', formatDays(estimate.days_counted || 0)],
      ['files', formatFiles(estimate.breakdown.full_files || 0)],
    ]);
  }

  // After a restart the journal sends the last size it saved beside the new
  // count. It stands in, with its own date, until that count finishes.
  function withSavedSize(estimate) {
    return estimate.breakdown || !estimate.saved_size ? estimate : Object.assign({}, estimate, estimate.saved_size);
  }

  function getExportContract() {
    const contract = global.solstoneExportContract;
    if (!contract || typeof contract !== 'object') return null;
    if (contract.version !== 2) return null;
    if (
      typeof contract.capability !== 'string' ||
      typeof contract.start !== 'string' ||
      typeof contract.status !== 'string' ||
      typeof contract.event !== 'string'
    ) {
      return null;
    }
    return contract;
  }

  function getNativeExportHost() {
    if (global.top && global.top !== global) return null;
    const contract = getExportContract();
    if (!contract) return null;
    const host = global[contract.capability];
    if (!host || typeof host !== 'object') return null;
    if (host.version !== contract.version) return null;
    if (typeof host.send !== 'function' || !Array.isArray(host.types)) return null;
    if (!host.types.includes(contract.start) || !host.types.includes(contract.status)) {
      return null;
    }
    return { host, contract };
  }

  function isOlderPairedHost() {
    if (getNativeExportHost() !== null) return false;
    const contract = getExportContract();
    if (contract && typeof global[contract.capability] !== 'undefined') return true;
    const webHost = global.solstoneJournalWebHost;
    if (webHost && typeof webHost.javascriptCapability === 'string' && global[webHost.javascriptCapability]) {
      return true;
    }
    return false;
  }

  function el(doc, tag, className, text) {
    const node = doc.createElement(tag);
    if (className) node.className = className;
    if (text != null) node.textContent = text;
    return node;
  }

  function createButton(doc, opts) {
    const btn = el(doc, 'button', ['export-btn', opts.variant || ''].filter(Boolean).join(' '), opts.label);
    btn.setAttribute('type', 'button');
    if (opts.id) btn.setAttribute('id', opts.id);
    if (opts.focusKey) btn.setAttribute('data-export-focus', opts.focusKey);
    if (opts.disabled) btn.setAttribute('disabled', '');
    if (opts.onClick) btn.addEventListener('click', opts.onClick);
    return btn;
  }

  function createDetails(doc, foldKey, summaryText, openDefault, openMap, buildBody) {
    const details = el(doc, 'details', 'export-fold');
    details.setAttribute('data-export-fold', foldKey);
    const shouldOpen = Object.prototype.hasOwnProperty.call(openMap, foldKey)
      ? Boolean(openMap[foldKey])
      : Boolean(openDefault);
    if (shouldOpen) details.setAttribute('open', '');
    details.addEventListener('toggle', () => {
      openMap[foldKey] = details.hasAttribute('open');
    });
    const summary = el(doc, 'summary', null, summaryText);
    summary.setAttribute('data-export-focus', `fold:${foldKey}`);
    details.appendChild(summary);
    const body = el(doc, 'div', 'export-fold-body');
    buildBody(body);
    details.appendChild(body);
    return details;
  }

  const SUPPORT_URL = 'https://support.solstone.app/';

  // As on the backup view: the report box with the error in it, or the support site.
  function createHelp(doc, heading, code, message) {
    const label = t('journal.window.health.link.label.get.help');
    if (global.CONVEY_SETTINGS?.reportingEnabled !== false && global.convey?.reportError) {
      return createButton(doc, {
        focusKey: 'get-help',
        variant: 'is-small',
        label,
        onClick: () => global.convey.reportError({
          app: 'export', heading, apiError: { reasonCode: code, message: message || heading },
        }),
      });
    }
    const link = el(doc, 'a', 'export-inline-link', label);
    link.setAttribute('href', SUPPORT_URL);
    link.setAttribute('target', '_blank');
    link.setAttribute('rel', 'noopener noreferrer');
    link.setAttribute('data-solstone-outside', '');
    return link;
  }

  // The code and the error itself, as the journal said it.
  function createErrorFold(doc, code, detail, openMap) {
    return createDetails(doc, `error:${code}`, t('journal.window.backup.status.visible.text.technical.details'), false, openMap, (body) => {
      body.appendChild(el(doc, 'p', null, code));
      if (!detail) {
        body.appendChild(el(doc, 'p', null, t('journal.window.backup.status.no.message')));
        return;
      }
      const said = el(doc, 'pre', 'export-error-said', detail);
      said.setAttribute('dir', 'ltr');
      said.setAttribute('lang', 'en');
      body.appendChild(said);
    });
  }

  function createMoveGuide(doc, openMap) {
    return createDetails(
      doc,
      'move-guide',
      t('journal.window.export.move.summary'),
      false,
      openMap,
      (body) => {
        const list = el(doc, 'ol', 'export-steps');
        list.appendChild(el(doc, 'li', null, t('journal.window.export.move.step1')));
        list.appendChild(el(doc, 'li', null, t('journal.window.export.move.step2')));
        list.appendChild(el(doc, 'li', null, t('journal.window.export.move.step3')));
        list.appendChild(el(doc, 'li', null, t('journal.window.export.move.step4')));
        body.appendChild(list);
      }
    );
  }

  function createCodeLine(doc, text, extraButton) {
    const wrap = el(doc, 'div', 'export-code');
    wrap.appendChild(el(doc, 'code', null, text));
    if (extraButton) wrap.appendChild(extraButton);
    return wrap;
  }

  function isMobilePlatform(platform) {
    return platform === 'ios' || platform === 'ipados' || platform === 'android' ||
      platform === 'ios_host' || platform === 'android_host';
  }

  function stagingDriveName(estimate) {
    return estimate && estimate.staging_volume_same_as_journal === false
      ? t('journal.window.export.drive.temp')
      : t('journal.window.export.drive.journal');
  }

  function stagingDriveLabel(estimate) {
    return estimate && estimate.staging_volume_same_as_journal === false
      ? t('journal.window.export.drive.label.temp')
      : t('journal.window.export.drive.label.journal');
  }

  // The words for the backup that holds the offloaded days. A state this page
  // doesn't know gets none, rather than words that call the backup fine.
  function offloadForm(backupState) {
    const form = { healthy: 'healthy', not_configured: 'unconfirmed', paused: 'paused',
      unreachable: 'unreachable', unconfirmed: 'unconfirmed' }[backupState];
    if (!form) return null;
    const calm = form === 'healthy';
    return {
      tone: calm ? 'is-calm' : 'is-warn',
      titleId: `journal.window.export.offload.${form}.title`,
      bodyId: `journal.window.export.offload.${form}.body`,
      linkId: calm ? 'journal.window.export.offload.healthy.link' : 'journal.window.export.open.backup',
      noticeName: `offload-${form}`,
    };
  }

  function storageNotice(doc, parent, backup) {
    for (const location of ['elsewhere', 'unknown']) {
      const rawDays = backup && backup[location];
      if (!Array.isArray(rawDays) || !rawDays.length) continue;
      const days = [...new Set(rawDays.filter(Boolean))];
      if (!days.length) continue;
      const text = days.length > 3
        ? t(`journal.window.backup.offload.storage.${location}.days`, [
          ['days_quantity', global.JournalI18n.cardinalQuantity(days.length)],
          ['days', formatCount(days.length)],
        ])
        : t(`journal.window.backup.offload.storage.${location}`, [
          ['dates', days.map(day => day.replace(/^(\d{4})(\d\d)(\d\d)$/, '$1-$2-$3')).join(', ')],
        ]);
      parent.appendChild(el(doc, 'p', null, text));
    }
  }

  function renderOffloadNotice(doc, estimate) {
    const breakdown = estimate && estimate.breakdown;
    if (!breakdown || !breakdown.already_offloaded) return null;
    const off = breakdown.already_offloaded;
    if (off.degraded) {
      const band = el(doc, 'div', 'export-band is-warn');
      band.setAttribute('data-export-notice', 'offload-degraded');
      band.appendChild(el(doc, 'span', 'export-band-title', t('journal.window.export.offload.degraded.title')));
      band.appendChild(el(doc, 'p', null, t('journal.window.export.offload.degraded.body')));
      storageNotice(doc, band, estimate.backup);
      const actions = el(doc, 'div', 'export-band-actions');
      actions.appendChild(createHelp(doc, t('journal.window.export.offload.degraded.title'), 'offload_record_unavailable'));
      band.appendChild(actions);
      return band;
    }

    if (!off.days || off.days <= 0) return null;

    const daysLabel = formatDays(off.days);
    const sizeLabel = formatBytes(off.bytes);
    const form = offloadForm(estimate.backup && estimate.backup.state);
    if (!form) return null;

    const band = el(doc, 'div', `export-band ${form.tone}`);
    band.setAttribute('data-export-notice', form.noticeName);
    band.appendChild(el(doc, 'span', 'export-band-title', t(form.titleId, [['days', daysLabel]])));
    band.appendChild(el(doc, 'p', null, t(form.bodyId, [['size', sizeLabel]])));
    const actions = el(doc, 'div', 'export-band-actions');
    storageNotice(doc, band, estimate.backup);
    const link = el(doc, 'a', 'export-inline-link', t(form.linkId));
    link.setAttribute('href', '/app/backup/');
    actions.appendChild(link);
    band.appendChild(actions);
    return band;
  }

  function renderBreakdown(doc, estimate, selectedMode, openMap) {
    const breakdown = estimate && estimate.breakdown;
    const off = breakdown && breakdown.already_offloaded;
    const hasOffloaded = Boolean(off && off.days > 0);
    const isDegraded = Boolean(off && off.degraded);
    const defaultOpen = selectedMode === 'without_processed_media' || hasOffloaded || isDegraded;

    return createDetails(
      doc,
      'breakdown',
      t('journal.window.export.breakdown.summary'),
      defaultOpen,
      openMap,
      (body) => {
        body.appendChild(el(doc, 'p', null, t('journal.window.export.breakdown.intro')));
        const table = el(doc, 'table', 'export-table');
        const thead = el(doc, 'thead');
        const headRow = el(doc, 'tr');
        headRow.appendChild(el(doc, 'th', null, t('journal.window.export.breakdown.col.category')));
        headRow.appendChild(el(doc, 'th', null, t('journal.window.export.breakdown.col.size')));
        headRow.appendChild(el(doc, 'th', null, t('journal.window.export.breakdown.col.status')));
        thead.appendChild(headRow);
        table.appendChild(thead);

        const tbody = el(doc, 'tbody');
        const counting = t('journal.window.export.breakdown.counting');

        function addRow(title, note, sizeText, statusClass, statusText) {
          const tr = el(doc, 'tr');
          const c1 = el(doc, 'td');
          c1.appendChild(el(doc, 'div', null, title));
          if (note) c1.appendChild(el(doc, 'div', 'export-faint', note));
          tr.appendChild(c1);
          tr.appendChild(el(doc, 'td', 'export-num', sizeText));
          const c3 = el(doc, 'td');
          c3.appendChild(el(doc, 'span', `export-pop ${statusClass}`, statusText));
          tr.appendChild(c3);
          tbody.appendChild(tr);
        }

        const proc = breakdown && breakdown.processed_media_omitted;
        const unproc = breakdown && breakdown.unprocessed_or_failed_media;
        const rest = breakdown && breakdown.kept_non_media;

        addRow(
          t('journal.window.export.breakdown.processed.title'),
          proc ? t('journal.window.export.breakdown.processed.note', [['files', formatFiles(proc.files)]]) : '',
          !proc ? counting : formatBytes(proc.bytes),
          selectedMode === 'without_processed_media' ? 'is-omit' : 'is-keep',
          selectedMode === 'without_processed_media'
            ? t('journal.window.export.breakdown.status.omitted')
            : t('journal.window.export.breakdown.status.included')
        );

        const backupAmount = !off
          ? counting
          : off.degraded
            ? t('journal.window.export.breakdown.unknown')
            : off.days > 0
              ? t('journal.window.export.breakdown.offloaded.amount', [
                  ['size', formatBytes(off.bytes)],
                  ['days', formatDays(off.days)],
                ])
              : formatFiles(0);
        const backupClass = off && (off.degraded || off.days > 0) ? 'is-backup' : 'is-keep';
        const backupLabel = off && off.degraded
          ? t('journal.window.export.breakdown.status.unreadable')
          : off && off.days > 0
            ? t('journal.window.export.breakdown.status.backup')
            : t('journal.window.export.breakdown.status.none');
        addRow(
          t('journal.window.export.breakdown.offloaded.title'),
          t('journal.window.export.breakdown.offloaded.note'),
          backupAmount,
          backupClass,
          backupLabel
        );

        addRow(
          t('journal.window.export.breakdown.unprocessed.title'),
          unproc ? t('journal.window.export.breakdown.unprocessed.note', [['files', formatFiles(unproc.files)]]) : '',
          !unproc ? counting : formatBytes(unproc.bytes),
          'is-keep',
          t('journal.window.export.breakdown.status.included')
        );

        addRow(
          t('journal.window.export.breakdown.rest.title'),
          rest ? t('journal.window.export.breakdown.rest.note', [['files', formatFiles(rest.files)]]) : '',
          !rest ? counting : formatBytes(rest.bytes),
          'is-keep',
          t('journal.window.export.breakdown.status.included')
        );

        table.appendChild(tbody);
        body.appendChild(table);
        body.appendChild(
          el(
            doc,
            'p',
            'export-faint',
            `${t('journal.window.export.breakdown.always.excluded')} ${t('journal.window.export.breakdown.external.note')}`
          )
        );
      }
    );
  }

  function renderSpacePreflight(doc, estimate, selectedMode, openMap, actions) {
    if (!estimate || estimate.status !== 'ready' || !estimate.breakdown) return null;
    const freeBytes = estimate.journal_disk_free_bytes;
    if (typeof freeBytes !== 'number') return null;

    const fullReq = estimate.full_required_bytes;
    const lightReq = estimate.light_required_bytes;
    const fullFits = estimate.full_fits !== false;
    const lightFits = estimate.light_fits !== false;
    const isMac = estimate.journal_host_os === 'macos';
    const cliFull = estimate.cli_command_full || 'solstone journal archive export --out /path/to/drive/journal.zip';

    const driveName = stagingDriveName(estimate);
    const driveLabel = stagingDriveLabel(estimate);

    if (!lightFits) {
      const band = el(doc, 'div', 'export-band is-err');
      band.setAttribute('data-export-space', 'both-tight');
      band.appendChild(el(doc, 'span', 'export-band-title', t('journal.window.export.space.both.title', [['drive', driveName]])));
      band.appendChild(
        el(
          doc,
          'p',
          null,
          t(isMac ? 'journal.window.export.space.both.macos' : 'journal.window.export.space.both.other', [
            ['drive', driveName],
            ['free', formatBytes(freeBytes)],
            ['light', formatBytes(lightReq || estimate.breakdown.light_bytes)],
          ])
        )
      );
      band.appendChild(createCodeLine(doc, cliFull));
      return band;
    }

    if (selectedMode === 'full' && !fullFits) {
      const band = el(doc, 'div', 'export-band is-warn');
      band.setAttribute('data-export-space', 'full-tight');
      band.appendChild(el(doc, 'span', 'export-band-title', t('journal.window.export.space.tight.title', [['drive', driveName]])));
      band.appendChild(
        el(
          doc,
          'p',
          null,
          t(isMac ? 'journal.window.export.space.tight.macos' : 'journal.window.export.space.tight.other', [
            ['drive', driveName],
            ['needed', formatBytes(fullReq || estimate.breakdown.full_bytes)],
            ['free', formatBytes(freeBytes)],
            ['light', formatBytes(estimate.breakdown.light_bytes)],
          ])
        )
      );
      const actRow = el(doc, 'div', 'export-band-actions');
      actRow.appendChild(
        createButton(doc, {
          id: 'exportSwitchLightBtn',
          focusKey: 'switch-light',
          variant: 'is-small',
          label: t('journal.window.export.space.switch.light'),
          onClick: () => actions.selectMode('without_processed_media'),
        })
      );
      band.appendChild(actRow);
      band.appendChild(
        createDetails(
          doc,
          'external-drive-cli',
          t('journal.window.export.space.cli.summary'),
          false,
          openMap,
          (body) => {
            body.appendChild(
              el(
                doc,
                'p',
                null,
                t(isMac ? 'journal.window.export.space.cli.macos' : 'journal.window.export.space.cli.other')
              )
            );
            body.appendChild(createCodeLine(doc, cliFull));
          }
        )
      );
      return band;
    }

    const neededBytes = selectedMode === 'full'
      ? (fullReq || estimate.breakdown.full_bytes)
      : (lightReq || estimate.breakdown.light_bytes);
    const row = el(doc, 'div', 'export-space-row');
    row.setAttribute('data-export-space', 'ok');
    row.appendChild(
      el(
        doc,
        'span',
        null,
        t('journal.window.export.space.ok', [
          ['drive', driveLabel],
          ['free', formatBytes(freeBytes)],
          ['needed', formatBytes(neededBytes)],
        ])
      )
    );
    return row;
  }

  // A download the journal can't serve. A browser shows it as a failed file.
  const DOWNLOAD_FAILED = ['export_missing', 'export_read_failed', 'export_not_found'];

  function renderErrorCard(doc, errInfo, estimate, openMap, actions) {
    const isMac = estimate && estimate.journal_host_os === 'macos';
    const code = errInfo.code || 'prepare_failed';
    let tone = 'is-err';
    let title = t('journal.window.export.err.generic.title');
    let body = t('journal.window.export.err.generic.body');
    let primaryBtn = null;
    let extraCli = null;
    // Where our words don't name the cause: help, and the error itself.
    let help = false;
    let fold = false;

    if (code === 'export_busy' || code === 'active_download_in_progress') {
      tone = 'is-calm';
      title = t('journal.window.export.err.busy.title');
      body = t('journal.window.export.err.busy.body');
      primaryBtn = createButton(doc, {
        focusKey: 'err-retry',
        variant: 'is-primary',
        label: t('journal.window.export.err.source.changed.action'),
        onClick: () => actions.clearError(),
      });
    } else if (DOWNLOAD_FAILED.includes(code)) {
      help = true;
      fold = true;
      title = t('journal.window.export.err.download.title');
      body = t('journal.window.export.err.download.body');
      primaryBtn = createButton(doc, {
        focusKey: 'err-new',
        variant: 'is-primary',
        label: t('journal.window.export.err.expired.action'),
        onClick: () => actions.dropFailedCopy(),
      });
    } else if (code === 'source_changed') {
      fold = Boolean(errInfo.detail);
      tone = 'is-warn';
      title = t('journal.window.export.err.source.changed.title');
      body = t('journal.window.export.err.source.changed.body');
      primaryBtn = createButton(doc, {
        focusKey: 'err-retry',
        variant: 'is-primary',
        label: t('journal.window.export.err.source.changed.action'),
        onClick: () => actions.clearErrorAndPrepare(),
      });
    } else if (code === 'insufficient_journal_space') {
      const isLight = errInfo.mode === 'without_processed_media';
      const driveName = stagingDriveName(estimate);
      tone = 'is-err';
      title = t('journal.window.export.err.no.space.title', [['drive', driveName]]);
      if (isLight) {
        body = t(
          isMac ? 'journal.window.export.err.no.space.macos.light' : 'journal.window.export.err.no.space.other.light',
          [['drive', driveName]]
        );
      } else {
        body = t(isMac ? 'journal.window.export.err.no.space.macos' : 'journal.window.export.err.no.space.other');
        primaryBtn = createButton(doc, {
          focusKey: 'err-switch-light',
          variant: 'is-small',
          label: t('journal.window.export.err.no.space.action'),
          onClick: () => actions.clearErrorAndSelectLight(),
        });
      }
      extraCli = isLight
        ? ((estimate && estimate.cli_command_light) || 'solstone journal archive export --without-processed-media --out /path/to/drive/journal.zip')
        : ((estimate && estimate.cli_command_full) || 'solstone journal archive export --out /path/to/drive/journal.zip');
    } else if (code === 'export_expired') {
      tone = 'is-warn';
      title = t('journal.window.export.err.expired.title');
      body = t('journal.window.export.err.expired.body');
      primaryBtn = createButton(doc, {
        focusKey: 'err-new',
        variant: 'is-primary',
        label: t('journal.window.export.err.expired.action'),
        onClick: () => actions.clearError(),
      });
    } else if (code === 'export_invalidated_by_erasure') {
      tone = 'is-warn';
      title = t('journal.window.export.err.erased.title');
      body = t('journal.window.export.err.erased.body');
      primaryBtn = createButton(doc, {
        focusKey: 'err-new',
        variant: 'is-primary',
        label: t('journal.window.export.err.expired.action'),
        onClick: () => actions.clearError(),
      });
    } else if (code === 'export_copy_unconfirmed') {
      tone = 'is-warn';
      title = t('journal.window.export.err.copy.unconfirmed.title');
      body = t('journal.window.export.err.copy.unconfirmed.body');
      primaryBtn = createButton(doc, {
        id: 'exportRefreshCopyBtn',
        focusKey: 'err-refresh-copy',
        variant: 'is-primary',
        disabled: Boolean(actions.isRefreshingCopy && actions.isRefreshingCopy()),
        label: t('journal.window.export.err.copy.unconfirmed.action'),
        onClick: () => actions.refreshCurrentCopy(),
      });
    } else if (code === 'checksum_mismatch' || code === 'export_verification_failed') {
      tone = 'is-err';
      title = t('journal.window.export.err.checksum.title');
      body = t('journal.window.export.err.checksum.body');
      primaryBtn = createButton(doc, {
        focusKey: 'err-save-again',
        variant: 'is-primary',
        label: t('journal.window.export.err.checksum.action'),
        onClick: () => actions.retryNativeSave(),
      });
    } else if (code === 'revoked' || code === 'export_requester_revoked') {
      tone = 'is-err';
      title = t('journal.window.export.err.revoked.title');
      body = t('journal.window.export.err.revoked.body');
    } else if (code === 'dest_write_failed' || code === 'write_failed' || code === 'destination_write_failed') {
      tone = 'is-err';
      title = t('journal.window.export.err.dest.write.title');
      body = t('journal.window.export.err.dest.write.body');
      primaryBtn = createButton(doc, {
        focusKey: 'err-choose-another',
        variant: 'is-primary',
        label: t('journal.window.export.space.choose.another'),
        onClick: () => actions.retryNativeSave(),
      });
    } else if (code === 'insufficient_device_space' || code === 'insufficient_space') {
      const mobile = isMobilePlatform(errInfo.platform);
      const lightBytes = estimate && estimate.breakdown && estimate.breakdown.light_bytes;
      const isLight = errInfo.mode === 'without_processed_media' || typeof lightBytes !== 'number' || lightBytes <= 0;
      tone = 'is-warn';
      title = t(mobile ? 'journal.window.export.space.device.mobile.title' : 'journal.window.export.space.device.desktop.title');
      if (isLight) {
        body = t(
          mobile ? 'journal.window.export.space.device.mobile.body.light' : 'journal.window.export.space.device.desktop.body.light',
          [
            ['needed', formatBytes(errInfo.required_bytes || 0)],
            ['free', formatBytes(errInfo.available_bytes || 0)],
          ]
        );
      } else {
        body = t(
          mobile ? 'journal.window.export.space.device.mobile.body' : 'journal.window.export.space.device.desktop.body',
          [
            ['needed', formatBytes(errInfo.required_bytes || 0)],
            ['free', formatBytes(errInfo.available_bytes || 0)],
            ['light', formatBytes(lightBytes)],
          ]
        );
      }
      primaryBtn = createButton(doc, {
        focusKey: 'err-choose-another',
        variant: 'is-small',
        label: t('journal.window.export.space.choose.another'),
        onClick: () => actions.retryNativeSave(),
      });
    } else {
      help = true;
      fold = true;
      primaryBtn = createButton(doc, {
        focusKey: 'err-retry',
        variant: 'is-primary',
        label: t('journal.window.export.err.source.changed.action'),
        onClick: () => actions.clearError(),
      });
    }

    const band = el(doc, 'div', `export-band ${tone}`);
    band.setAttribute('role', 'alert');
    band.setAttribute('data-export-error', code);
    band.appendChild(el(doc, 'span', 'export-band-title', title));
    band.appendChild(el(doc, 'p', null, body));
    if (extraCli) band.appendChild(createCodeLine(doc, extraCli));
    if (primaryBtn) {
      const row = el(doc, 'div', 'export-band-actions');
      row.appendChild(primaryBtn);
      if (help) row.appendChild(createHelp(doc, title, code, errInfo.detail));
      band.appendChild(row);
    }
    if (fold) band.appendChild(createErrorFold(doc, code, errInfo.detail, openMap));
    return band;
  }

  function renderNativeTransfer(doc, nativeState, ready, estimate, openMap, actions) {
    const phase = nativeState.phase;
    const platform = nativeState.platform || '';
    const mobile = isMobilePlatform(platform);
    const totalBytes = Number(nativeState.total_bytes || (ready && ready.size_bytes) || 0);
    const doneBytes = Number(nativeState.bytes_written || 0);
    const pct = totalBytes > 0 ? Math.min(100, Math.round((doneBytes / totalBytes) * 100)) : 0;

    if (phase === 'verifying') {
      const head = el(doc, 'header', 'export-head');
      head.appendChild(el(doc, 'h1', 'page-title', t('journal.window.export.transfer.verifying')));
      const track = el(doc, 'div', 'export-prog-track is-ok');
      const fill = el(doc, 'div', 'export-prog-fill');
      fill.style.width = '100%';
      track.appendChild(fill);
      return [head, track];
    }

    if (phase === 'handed_off') {
      const nodes = [];
      const isAppleFiles = platform === 'ios' || platform === 'ipados' || platform === 'ios_host';
      const matchingReady =
        ready && nativeState.export_id && ready.export_id === nativeState.export_id ? ready : null;
      const head = el(doc, 'header', 'export-head');
      head.appendChild(
        el(
          doc,
          'h1',
          'page-title',
          t(
            isAppleFiles
              ? 'journal.window.export.transfer.handed.title'
              : 'journal.window.export.transfer.handed.provider.title'
          )
        )
      );
      nodes.push(head);
      const band = el(doc, 'div', 'export-band is-calm');
      band.setAttribute('role', 'status');
      band.setAttribute('data-export-native-state', 'handed_off');
      band.appendChild(
        el(
          doc,
          'p',
          null,
          t(
            isAppleFiles
              ? 'journal.window.export.transfer.handed.body'
              : 'journal.window.export.transfer.handed.provider.body'
          )
        )
      );
      if (nativeState.destination_display) {
        band.appendChild(el(doc, 'p', null, nativeState.destination_display));
      }
      if (matchingReady) {
        const targetId = matchingReady.export_id;
        const targetSize = matchingReady.size_bytes;
        const act = el(doc, 'div', 'export-band-actions');
        act.appendChild(
          createButton(doc, {
            focusKey: 'handed-discard',
            variant: 'is-danger-outline is-small',
            label: t('journal.window.export.ready.discard'),
            onClick: () => actions.confirmDiscardNow(targetId, targetSize),
          })
        );
        band.appendChild(act);
      }
      nodes.push(band);
      nodes.push(createMoveGuide(doc, openMap));
      return nodes;
    }

    if (phase === 'saved') {
      const nodes = [];
      const matchingReady =
        ready && nativeState.export_id && ready.export_id === nativeState.export_id ? ready : null;
      const head = el(doc, 'header', 'export-head');
      head.appendChild(el(doc, 'h1', 'page-title', t('journal.window.export.transfer.saved.title')));
      nodes.push(head);
      const ok = el(doc, 'div', 'export-band is-ok');
      ok.setAttribute('role', 'status');
      ok.setAttribute('data-export-native-state', 'saved');
      ok.appendChild(
        el(
          doc,
          'span',
          'export-band-title',
          t('journal.window.export.transfer.saved.body', [['size', formatBytes(totalBytes)]])
        )
      );
      if (nativeState.destination_display) {
        ok.appendChild(el(doc, 'p', null, nativeState.destination_display));
      }
      nodes.push(ok);

      if (nativeState.can_reveal) {
        const revealLabel = platform === 'macos'
          ? t('journal.window.export.transfer.reveal.finder')
          : platform === 'windows'
            ? t('journal.window.export.transfer.reveal.explorer')
            : t('journal.window.export.transfer.reveal.files');
        const row = el(doc, 'div', 'export-actions');
        row.appendChild(
          createButton(doc, {
            focusKey: 'native-reveal',
            variant: 'is-primary',
            label: revealLabel,
            onClick: () => actions.revealNative(),
          })
        );
        nodes.push(row);
      }

      if (matchingReady && !actions.isSavedCleanupDismissed()) {
        const targetId = matchingReady.export_id;
        const targetSize = matchingReady.size_bytes;
        const cleanup = el(doc, 'div', 'export-band is-calm');
        cleanup.setAttribute('data-export-cleanup-prompt', '1');
        cleanup.appendChild(
          el(
            doc,
            'span',
            'export-band-title',
            t('journal.window.export.transfer.cleanup.title', [
              ['size', formatBytes(targetSize)],
              ['drive', stagingDriveName(estimate)],
            ])
          )
        );
        cleanup.appendChild(el(doc, 'p', null, t('journal.window.export.transfer.cleanup.body')));
        const act = el(doc, 'div', 'export-band-actions');
        act.appendChild(
          createButton(doc, {
            focusKey: 'cleanup-discard',
            variant: 'is-small',
            label: t('journal.window.export.transfer.cleanup.discard'),
            onClick: () => actions.confirmDiscardNow(targetId, targetSize),
          })
        );
        act.appendChild(
          createButton(doc, {
            focusKey: 'cleanup-keep',
            variant: 'is-quiet is-small',
            label: t('journal.window.export.transfer.cleanup.keep'),
            onClick: () => actions.dismissSavedCleanup(),
          })
        );
        cleanup.appendChild(act);
        nodes.push(cleanup);
      }

      nodes.push(createMoveGuide(doc, openMap));
      return nodes;
    }

    if (phase === 'paused') {
      const nodes = [];
      const head = el(doc, 'header', 'export-head');
      head.appendChild(el(doc, 'h1', 'page-title', t('journal.window.export.transfer.paused.title')));
      nodes.push(head);
      nodes.push(
        el(
          doc,
          'p',
          'export-lede',
          t('journal.window.export.transfer.paused.body', [
            ['done', formatBytes(doneBytes)],
            ['total', formatBytes(totalBytes)],
          ])
        )
      );
      const track = el(doc, 'div', 'export-prog-track is-paused');
      const fill = el(doc, 'div', 'export-prog-fill');
      fill.style.width = `${pct}%`;
      track.appendChild(fill);
      nodes.push(track);

      if (nativeState.pause_reason === 'disconnected') {
        const warn = el(doc, 'div', 'export-band is-warn');
        warn.appendChild(el(doc, 'p', null, t('journal.window.export.transfer.paused.disconnected')));
        nodes.push(warn);
      } else if (nativeState.pause_reason === 'relay_switched') {
        const warn = el(doc, 'div', 'export-band is-warn');
        warn.appendChild(el(doc, 'p', null, t('journal.window.export.transfer.paused.relay')));
        nodes.push(warn);
      }

      if (mobile) {
        nodes.push(el(doc, 'p', 'export-hint', t('journal.window.export.transfer.mobile.keep.open')));
      }

      const row = el(doc, 'div', 'export-actions');
      row.appendChild(
        createButton(doc, {
          focusKey: 'native-resume',
          variant: 'is-primary',
          label: t('journal.window.export.transfer.resume'),
          onClick: () => actions.resumeNative(),
        })
      );
      row.appendChild(
        createButton(doc, {
          focusKey: 'native-cancel',
          variant: 'is-quiet',
          label: t('journal.window.export.transfer.cancel'),
          onClick: () => actions.cancelNative(),
        })
      );
      nodes.push(row);
      return nodes;
    }

    // transferring (or picking)
    const nodes = [];
    const headingId = platform === 'macos'
      ? 'journal.window.export.transfer.saving.mac'
      : mobile
        ? 'journal.window.export.transfer.saving.device'
        : 'journal.window.export.transfer.saving.computer';
    const head = el(doc, 'header', 'export-head');
    head.appendChild(el(doc, 'h1', 'page-title', t(headingId)));
    nodes.push(head);

    const rateText = formatRate(nativeState.rate_bytes_per_sec);
    let progressText;
    if (rateText && nativeState.transport === 'local') {
      progressText = t('journal.window.export.transfer.progress.lan', [
        ['done', formatBytes(doneBytes)],
        ['total', formatBytes(totalBytes)],
        ['rate', rateText],
      ]);
    } else if (rateText && nativeState.transport === 'relay') {
      progressText = t('journal.window.export.transfer.progress.relay', [
        ['done', formatBytes(doneBytes)],
        ['total', formatBytes(totalBytes)],
        ['rate', rateText],
      ]);
    } else {
      progressText = t('journal.window.export.transfer.progress.plain', [
        ['done', formatBytes(doneBytes)],
        ['total', formatBytes(totalBytes)],
      ]);
    }
    const lede = el(doc, 'p', 'export-lede', progressText);
    lede.setAttribute('role', 'status');
    lede.setAttribute('aria-live', 'polite');
    nodes.push(lede);

    const track = el(doc, 'div', 'export-prog-track');
    const fill = el(doc, 'div', 'export-prog-fill');
    fill.style.width = `${pct}%`;
    track.appendChild(fill);
    nodes.push(track);

    if (nativeState.destination_display) {
      const destRow = el(doc, 'div', 'export-space-row');
      destRow.appendChild(
        el(
          doc,
          'span',
          null,
          t('journal.window.export.transfer.destination', [['dest', nativeState.destination_display]])
        )
      );
      nodes.push(destRow);
    }

    const hintParts = [t('journal.window.export.transfer.rolling')];
    if (mobile) {
      hintParts.push(t('journal.window.export.transfer.mobile.keep.open'));
    } else {
      hintParts.push(t('journal.window.export.transfer.awake'));
    }
    nodes.push(el(doc, 'p', 'export-hint', hintParts.join(' ')));

    const row = el(doc, 'div', 'export-actions');
    row.appendChild(
      createButton(doc, {
        focusKey: 'native-pause',
        label: t('journal.window.export.transfer.pause'),
        onClick: () => actions.pauseNative(),
      })
    );
    row.appendChild(
      createButton(doc, {
        focusKey: 'native-cancel',
        variant: 'is-quiet',
        label: t('journal.window.export.transfer.cancel'),
        onClick: () => actions.cancelNative(),
      })
    );
    nodes.push(row);
    return nodes;
  }

  // What became of a change that isn't known to be made.
  function appendNotice(doc, root, ui) {
    if (ui.discardConflict) {
      const conflict = el(doc, 'div', 'export-band is-warn');
      conflict.setAttribute('role', 'alert');
      conflict.appendChild(el(doc, 'p', null, t('journal.window.export.ready.discard.active')));
      root.appendChild(conflict);
    }
    if (!ui.notice) return;
    const band = el(doc, 'div', 'export-band is-warn');
    band.setAttribute('role', 'alert');
    band.setAttribute('data-export-unsettled', '1');
    band.appendChild(el(doc, 'p', null, ui.notice));
    root.appendChild(band);
  }

  function render(doc, root, ui, actions) {
    root.textContent = '';

    const estimate = ui.estimate;
    const state = ui.state;
    const nativeState = ui.nativeState;
    const ready = state && state.ready;

    // 1. Active or terminal native transfer takes precedence only when no newer ready copy exists.
    const nativeMatchesReady =
      !ready ||
      (nativeState && nativeState.export_id
        ? nativeState.export_id === ready.export_id
        : !['saved', 'handed_off'].includes(nativeState && nativeState.phase));
    if (
      nativeState &&
      ['transferring', 'paused', 'verifying', 'saved', 'handed_off'].includes(nativeState.phase) &&
      nativeMatchesReady
    ) {
      for (const node of renderNativeTransfer(doc, nativeState, ready, estimate, ui.openFolds, actions)) {
        root.appendChild(node);
      }
      appendNotice(doc, root, ui);
      return 'content';
    }

    // 2. Active preparation on the journal.
    if (state && state.status === 'preparing' && state.active_job) {
      const job = state.active_job;
      const isLight = job.mode === 'without_processed_media';
      const head = el(doc, 'header', 'export-head');
      head.appendChild(
        el(
          doc,
          'h1',
          'page-title',
          t(isLight ? 'journal.window.export.preparing.light' : 'journal.window.export.preparing.full')
        )
      );
      root.appendChild(head);

      let progressLine;
      let pct = 8;
      if (job.phase === 'scanning') {
        progressLine = t('journal.window.export.preparing.scanning');
      } else if (job.phase === 'verifying') {
        progressLine = t('journal.window.export.preparing.verifying');
        pct = 96;
      } else {
        const bytesTotal = Number(job.bytes_total || 0);
        const bytesRead = Number(job.bytes_read || 0);
        pct = bytesTotal > 0 ? Math.max(4, Math.min(95, Math.round((bytesRead / bytesTotal) * 100))) : 15;
        progressLine = t('journal.window.export.preparing.progress', [
          ['done', formatBytes(bytesRead)],
          ['total', formatBytes(bytesTotal)],
          ['files_done', String(job.files_done || 0)],
          ['files_total', formatFiles(job.files_total || 0)],
        ]);
      }

      const lede = el(doc, 'p', 'export-lede', progressLine);
      lede.setAttribute('role', 'status');
      lede.setAttribute('aria-live', 'polite');
      root.appendChild(lede);

      const track = el(doc, 'div', 'export-prog-track');
      const fill = el(doc, 'div', 'export-prog-fill');
      fill.style.width = `${pct}%`;
      track.appendChild(fill);
      root.appendChild(track);

      root.appendChild(el(doc, 'p', 'export-hint', t('journal.window.export.preparing.background')));
      appendNotice(doc, root, ui);

      const row = el(doc, 'div', 'export-actions');
      row.appendChild(
        createButton(doc, {
          id: 'exportCancelPrepBtn',
          focusKey: 'cancel-prep',
          variant: 'is-quiet',
          disabled: ui.cancellingPrep,
          label: t(ui.cancellingPrep ? 'journal.window.export.preparing.cancelling' : 'journal.window.export.preparing.cancel'),
          onClick: () => actions.cancelPrepare(job.job_id),
        })
      );
      root.appendChild(row);
      return 'content';
    }

    // 3. Ready copy on the journal.
    if (state && state.status === 'ready' && ready) {
      const isLight = ready.mode === 'without_processed_media';
      const head = el(doc, 'header', 'export-head');
      head.appendChild(el(doc, 'h1', 'page-title', t('journal.window.export.ready.title')));
      root.appendChild(head);

      const prepared = preparedArgs(ready.created_at);
      root.appendChild(
        el(
          doc,
          'p',
          'export-lede',
          t(prepared.dated ? 'journal.window.export.ready.meta.dated' : 'journal.window.export.ready.meta', [
            ['mode', t(isLight ? 'journal.window.export.mode.light.label' : 'journal.window.export.mode.full.label')],
            ['size', formatBytes(ready.size_bytes)],
            ...prepared.args,
          ])
        )
      );

      // Native error (e.g. unconfirmed prepared copy, checksum mismatch, dest write failed, insufficient device space).
      const nativeErrorMatchesReady = Boolean(
        nativeState &&
          (nativeState.phase === 'error' || nativeState.phase === 'failed') &&
          (!nativeState.export_id || nativeState.export_id === ready.export_id)
      );
      const isUnconfirmedCopyError = Boolean(
        nativeErrorMatchesReady && nativeState.error_code === 'export_copy_unconfirmed'
      );
      if (nativeErrorMatchesReady) {
        root.appendChild(
          renderErrorCard(
            doc,
            {
              code: nativeState.error_code || 'dest_write_failed',
              mode: ready.mode,
              platform: nativeState.platform,
              required_bytes: nativeState.required_bytes || ready.size_bytes,
              available_bytes: nativeState.available_bytes,
            },
            estimate,
            ui.openFolds,
            actions
          )
        );
      }
      if (ui.startError) {
        root.appendChild(renderErrorCard(doc, Object.assign({ mode: ready.mode }, ui.startError), estimate, ui.openFolds, actions));
      }

      // Credentials & 24h rolling retention surface + check what's in this copy.
      const trust = el(doc, 'div', 'export-trust');
      trust.appendChild(el(doc, 'p', 'export-trust-body', t('journal.window.export.ready.credentials')));
      trust.appendChild(
        createDetails(
          doc,
          'ready-contents',
          t('journal.window.export.ready.contents.summary'),
          false,
          ui.openFolds,
          (body) => {
            if (isLight) {
              body.appendChild(
                el(
                  doc,
                  'p',
                  null,
                  t('journal.window.export.ready.contents.light', [
                    ['days', formatDays(ready.days_count || 0)],
                    ['files', formatFiles(ready.files_count || 0)],
                    ['omitted_size', formatBytes(ready.omitted_media_bytes || 0)],
                    ['omitted_files', formatFiles(ready.omitted_media_files || 0)],
                  ])
                )
              );
            } else {
              body.appendChild(
                el(
                  doc,
                  'p',
                  null,
                  t('journal.window.export.ready.contents.full', [
                    ['days', formatDays(ready.days_count || 0)],
                    ['files', formatFiles(ready.files_count || 0)],
                  ])
                )
              );
            }
            if (ready.offload_degraded) {
              body.appendChild(el(doc, 'p', null, t('journal.window.export.offload.degraded.body')));
            } else if (ready.offloaded_days > 0) {
              const form = offloadForm(ready.backup_state);
              if (form) {
                body.appendChild(el(doc, 'p', null, t(form.bodyId, [['size', formatBytes(ready.offloaded_bytes || 0)]])));
              }
            }
            storageNotice(doc, body, ready.backup);
            body.appendChild(el(doc, 'p', null, t('journal.window.export.breakdown.always.excluded')));
            const copyBtn = createButton(doc, {
              id: 'exportCopyShaBtn',
              focusKey: 'copy-sha',
              variant: 'is-small',
              label: t(ui.checksumCopy?.copied ? 'journal.window.export.ready.checksum.copied' : 'journal.window.export.ready.checksum.copy'),
              onClick: () => actions.copyChecksum(ready, copyBtn),
            });
            body.appendChild(createCodeLine(doc, `SHA-256: ${ready.sha256}`, copyBtn));
          }
        )
      );
      root.appendChild(trust);

      if (ready.contents_changed_since) {
        const changed = el(doc, 'div', 'export-band is-calm');
        changed.setAttribute('data-export-changed', '1');
        changed.appendChild(el(doc, 'span', 'export-band-title', t('journal.window.export.ready.changed.title')));
        changed.appendChild(el(doc, 'p', null, t('journal.window.export.ready.changed.body')));
        root.appendChild(changed);
      }

      if (ui.browserStarted) {
        const started = el(doc, 'div', 'export-band is-ok');
        started.setAttribute('role', 'status');
        started.setAttribute('data-export-browser-started', '1');
        started.appendChild(el(doc, 'span', 'export-band-title', t('journal.window.export.browser.started.title')));
        started.appendChild(el(doc, 'p', null, t('journal.window.export.browser.started.body')));
        root.appendChild(started);
      }

      appendNotice(doc, root, ui);

      const hasNative = actions.hasNativeExportHost();
      const row = el(doc, 'div', 'export-actions');
      if (hasNative) {
        row.appendChild(
          createButton(doc, {
            id: 'exportPrimarySaveBtn',
            focusKey: 'save-copy',
            variant: 'is-primary',
            disabled: isUnconfirmedCopyError || ui.savingNative,
            label: t('journal.window.export.ready.save'),
            onClick: () => {
              if (!isUnconfirmedCopyError) actions.startNativeSave(ready);
            },
          })
        );
      } else {
        const downloadHref = actions.isOlderPairedHost()
          ? (ready.legacy_download_path || `/app/import/api/journal-archive/export?id=${encodeURIComponent(ready.export_id)}`)
          : (ready.download_path || `/app/export/api/ready/${encodeURIComponent(ready.export_id)}/download`);
        const dl = el(doc, 'a', 'export-btn is-primary', t('journal.window.export.ready.download'));
        dl.setAttribute('id', 'exportPrimaryDownloadLink');
        dl.setAttribute('data-export-focus', 'download-copy');
        dl.setAttribute('href', downloadHref);
        dl.setAttribute('download', ready.filename || 'solstone-journal.zip');
        dl.addEventListener('click', (event) => actions.startBrowserDownload(dl, event));
        row.appendChild(dl);
      }
      row.appendChild(
        createButton(doc, {
          id: 'exportDiscardOpenBtn',
          focusKey: 'discard-open',
          variant: 'is-danger-outline',
          label: t('journal.window.export.ready.discard'),
          onClick: () => actions.openDiscardConfirm(),
        })
      );
      root.appendChild(row);

      if (ui.confirmDiscard) {
        const box = el(doc, 'div', 'export-discard-confirm');
        box.setAttribute('id', 'exportDiscardConfirm');
        box.appendChild(
          el(
            doc,
            'p',
            null,
            t('journal.window.export.ready.discard.prompt', [
              ['size', formatBytes(ready.size_bytes)],
              ['drive', stagingDriveName(estimate)],
            ])
          )
        );
        const cRow = el(doc, 'div', 'export-actions');
        cRow.style.marginTop = '8px';
        const targetId = ready.export_id;
        const targetSize = ready.size_bytes;
        cRow.appendChild(
          createButton(doc, {
            id: 'exportDiscardConfirmBtn',
            focusKey: 'discard-confirm',
            variant: 'is-danger is-small',
            label: t('journal.window.export.ready.discard'),
            onClick: () => actions.confirmDiscardNow(targetId, targetSize),
          })
        );
        cRow.appendChild(
          createButton(doc, {
            id: 'exportDiscardKeepBtn',
            focusKey: 'discard-keep',
            variant: 'is-small',
            label: t('journal.window.export.ready.discard.keep'),
            onClick: () => actions.closeDiscardConfirm(),
          })
        );
        box.appendChild(cRow);
        root.appendChild(box);
      }

      root.appendChild(createMoveGuide(doc, ui.openFolds));
      return 'content';
    }

    // 4. Choose & size view (idle / cancelled / failed / discarded).
    const head = el(doc, 'header', 'export-head');
    head.appendChild(el(doc, 'h1', 'page-title', t('journal.window.export.title')));
    root.appendChild(head);
    root.appendChild(el(doc, 'p', 'export-lede', t('journal.window.export.subtitle')));

    root.appendChild(
      createDetails(
        doc,
        'disambig',
        t('journal.window.export.disambig.summary'),
        false,
        ui.openFolds,
        (body) => {
          body.appendChild(el(doc, 'p', null, t('journal.window.export.disambig.export')));
          body.appendChild(el(doc, 'p', null, t('journal.window.export.disambig.backup')));
          body.appendChild(el(doc, 'p', null, t('journal.window.export.disambig.merge')));
        }
      )
    );

    if (ui.discardedBytes != null) {
      const ok = el(doc, 'div', 'export-band is-ok');
      ok.setAttribute('role', 'status');
      ok.setAttribute('data-export-discarded', '1');
      ok.appendChild(el(doc, 'span', 'export-band-title', t('journal.window.export.ready.discarded.title')));
      ok.appendChild(
        el(
          doc,
          'p',
          null,
          t('journal.window.export.ready.discarded.body', [
            ['size', formatBytes(ui.discardedBytes)],
            ['drive', stagingDriveName(estimate)],
          ])
        )
      );
      root.appendChild(ok);
    }

    if (state && state.status === 'cancelled' && !ui.dismissedTerminal) {
      const cancelled = el(doc, 'div', 'export-band is-calm');
      cancelled.setAttribute('role', 'status');
      cancelled.appendChild(el(doc, 'span', 'export-band-title', t('journal.window.export.cancelled.title')));
      cancelled.appendChild(
        el(doc, 'p', null, t('journal.window.export.cancelled.body', [['drive', stagingDriveName(estimate)]]))
      );
      root.appendChild(cancelled);
    } else if (
      state &&
      (state.status === 'failed' ||
        state.status === 'expired' ||
        state.status === 'erased_invalidated' ||
        state.status === 'unavailable') &&
      !ui.dismissedTerminal
    ) {
      const code = (state.active_job && state.active_job.error_code) ||
        state.error_code ||
        (state.status === 'expired'
          ? 'export_expired'
          : state.status === 'erased_invalidated'
            ? 'export_invalidated_by_erasure'
            : state.status === 'unavailable'
              ? 'export_staging_unavailable'
              : 'prepare_failed');
      const errMode = (state.active_job && state.active_job.mode) || ui.mode;
      const detail = (state.active_job && state.active_job.error_detail) || state.error_detail;
      root.appendChild(renderErrorCard(doc, { code, detail, mode: errMode }, estimate, ui.openFolds, actions));
    } else if (ui.startError) {
      root.appendChild(renderErrorCard(doc, Object.assign({ mode: ui.mode }, ui.startError), estimate, ui.openFolds, actions));
    }
    appendNotice(doc, root, ui);

    if (state && state.other_requester_busy) {
      const busy = el(doc, 'div', 'export-band is-calm');
      busy.setAttribute('role', 'status');
      busy.appendChild(el(doc, 'p', null, t('journal.window.export.busy.other')));
      root.appendChild(busy);
    }

    // Measuring / freshness bar.
    // No answer about the size isn't a measure still under way.
    const isUnread = !estimate && ui.estimateUnread;
    const isMeasuring = !isUnread && (!estimate || estimate.status === 'measuring');
    const breakdown = estimate && estimate.breakdown;
    if (isUnread) {
      const unread = el(doc, 'div', 'export-fresh-row');
      unread.setAttribute('role', 'status');
      unread.appendChild(el(doc, 'span', null, t('journal.window.shared.app.window.explanation.couldn.t.load.this.section')));
      unread.appendChild(
        createButton(doc, {
          focusKey: 'measure-retry',
          variant: 'is-small',
          label: t('journal.window.export.check.again'),
          onClick: () => actions.refreshEstimate(),
        })
      );
      root.appendChild(unread);
    } else if (isMeasuring) {
      const progress = estimate && estimate.progress;
      const fresh = el(doc, 'div', 'export-fresh-row');
      fresh.setAttribute('role', 'status');
      fresh.setAttribute('aria-live', 'polite');
      fresh.appendChild(el(doc, 'span', null, breakdown
        ? sizedText(estimate)
        : t('journal.window.export.measuring.initial')));
      root.appendChild(fresh);

      let pct = 12;
      if (progress) {
        if (progress.days_total > 0) {
          pct = Math.max(8, Math.min(95, Math.round((progress.days_scanned / progress.days_total) * 100)));
        } else if (progress.segments_total > 0) {
          pct = Math.max(8, Math.min(95, Math.round((progress.segments_scanned / progress.segments_total) * 100)));
        } else if (progress.files_measured > 0) {
          pct = 20;
        }
      }
      const track = el(doc, 'div', 'export-prog-track');
      const fill = el(doc, 'div', 'export-prog-fill');
      fill.style.width = `${pct}%`;
      track.appendChild(fill);
      root.appendChild(track);
    } else if (breakdown) {
      const fresh = el(doc, 'div', 'export-fresh-row');
      fresh.appendChild(el(doc, 'span', null, sizedText(estimate)));
      const recheck = el(doc, 'button', 'export-link-btn', t('journal.window.export.check.again'));
      recheck.setAttribute('type', 'button');
      recheck.setAttribute('id', 'exportRecheckBtn');
      recheck.setAttribute('data-export-focus', 'recheck');
      recheck.addEventListener('click', () => actions.refreshEstimate());
      fresh.appendChild(recheck);
      root.appendChild(fresh);
    }

    // Two explicit copy modes (full copy selected by default).
    const fullFits = !estimate || estimate.full_fits !== false;
    const lightFits = !estimate || estimate.light_fits !== false;
    const radioList = el(doc, 'div', 'export-radio-list');
    radioList.setAttribute('role', 'radiogroup');
    radioList.setAttribute('aria-label', t('journal.window.export.mode.group.label'));

    function addModeOption(value, titleId, summaryId, restoreId, sizeText, subTag, fits) {
      const selected = ui.mode === value;
      const classes = ['export-choice', selected ? 'is-selected' : '', !isMeasuring && !fits ? 'is-tight' : '']
        .filter(Boolean)
        .join(' ');
      const label = el(doc, 'label', classes);
      label.setAttribute('data-export-mode', value);
      const left = el(doc, 'span', 'export-choice-left');
      const input = doc.createElement('input');
      input.setAttribute('type', 'radio');
      input.setAttribute('name', 'export-mode');
      input.setAttribute('value', value);
      input.setAttribute('data-export-focus', `mode:${value}`);
      if (selected) input.setAttribute('checked', '');
      input.checked = selected;
      input.addEventListener('change', () => actions.selectMode(value));
      left.appendChild(input);

      const copyWrap = el(doc, 'span');
      copyWrap.appendChild(el(doc, 'span', 'export-choice-title', t(titleId)));
      copyWrap.appendChild(el(doc, 'span', 'export-choice-desc', t(summaryId)));
      copyWrap.appendChild(el(doc, 'span', 'export-choice-sub', t(restoreId)));
      left.appendChild(copyWrap);
      label.appendChild(left);

      const right = el(doc, 'span', 'export-choice-right');
      right.appendChild(el(doc, 'span', null, sizeText));
      if (subTag) right.appendChild(el(doc, 'span', 'export-choice-tag', subTag));
      label.appendChild(right);
      radioList.appendChild(label);
    }

    const noSizeText = isMeasuring ? t('journal.window.export.breakdown.counting') : '—';
    const fullSizeText = breakdown ? formatBytes(breakdown.full_bytes) : noSizeText;
    const lightSizeText = breakdown ? formatBytes(breakdown.light_bytes) : noSizeText;

    const fullTag = !isMeasuring && !fullFits ? t('journal.window.export.mode.needs.space') : '';
    const lightTag = !isMeasuring && !lightFits
      ? t('journal.window.export.mode.needs.space')
      : (breakdown && breakdown.processed_media_omitted && breakdown.processed_media_omitted.bytes > 0
          ? t('journal.window.export.mode.savings', [['size', formatBytes(breakdown.processed_media_omitted.bytes)]])
          : '');

    addModeOption(
      'full',
      'journal.window.export.mode.full.label',
      'journal.window.export.mode.full.summary',
      'journal.window.export.mode.full.restore',
      fullSizeText,
      fullTag,
      fullFits
    );
    addModeOption(
      'without_processed_media',
      'journal.window.export.mode.light.label',
      'journal.window.export.mode.light.summary',
      'journal.window.export.mode.light.restore',
      lightSizeText,
      lightTag,
      lightFits
    );
    root.appendChild(radioList);

    const offloadNotice = renderOffloadNotice(doc, estimate);
    if (offloadNotice) root.appendChild(offloadNotice);

    root.appendChild(renderBreakdown(doc, estimate, ui.mode, ui.openFolds));

    const spaceNotice = renderSpacePreflight(doc, estimate, ui.mode, ui.openFolds, actions);
    if (spaceNotice) root.appendChild(spaceNotice);

    // Paired mobile device space preflight (when device_space reported tight free space).
    if (
      ui.deviceSpace &&
      typeof ui.deviceSpace.free_bytes === 'number' &&
      breakdown &&
      isMobilePlatform(ui.deviceSpace.platform)
    ) {
      const selectedBytes = ui.mode === 'full' ? breakdown.full_bytes : breakdown.light_bytes;
      if (selectedBytes > 0 && ui.deviceSpace.free_bytes < selectedBytes) {
        const mobWarn = el(doc, 'div', 'export-band is-warn');
        mobWarn.setAttribute('data-export-device-space', 'tight');
        mobWarn.appendChild(el(doc, 'span', 'export-band-title', t('journal.window.export.space.device.mobile.title')));
        const mobIsLight = ui.mode === 'without_processed_media';
        mobWarn.appendChild(
          el(
            doc,
            'p',
            null,
            mobIsLight
              ? t('journal.window.export.space.device.mobile.body.light', [
                  ['needed', formatBytes(selectedBytes)],
                  ['free', formatBytes(ui.deviceSpace.free_bytes)],
                ])
              : t('journal.window.export.space.device.mobile.body', [
                  ['needed', formatBytes(selectedBytes)],
                  ['free', formatBytes(ui.deviceSpace.free_bytes)],
                  ['light', formatBytes(breakdown.light_bytes)],
                ])
          )
        );
        if (ui.mode === 'full' && breakdown.light_bytes < selectedBytes) {
          const mobAct = el(doc, 'div', 'export-band-actions');
          mobAct.appendChild(
            createButton(doc, {
              focusKey: 'mob-switch-light',
              variant: 'is-small',
              label: t('journal.window.export.err.no.space.action'),
              onClick: () => actions.selectMode('without_processed_media'),
            })
          );
          mobWarn.appendChild(mobAct);
        }
        root.appendChild(mobWarn);
      }
    }

    const chosenFits = ui.mode === 'full' ? fullFits : lightFits;
    const stagingUnavailable = (state && state.status === 'unavailable') || (estimate && estimate.staging_available === false);
    const canPrepare = !stagingUnavailable && (isMeasuring || chosenFits) && !(state && state.other_requester_busy) && !ui.startingJob;
    const actRow = el(doc, 'div', 'export-actions');
    actRow.appendChild(
      createButton(doc, {
        id: 'exportPrepareBtn',
        focusKey: 'prepare',
        variant: 'is-primary',
        disabled: !canPrepare,
        label: t(
          ui.mode === 'full'
            ? 'journal.window.export.action.prepare.full'
            : 'journal.window.export.action.prepare.light'
        ),
        onClick: () => actions.startPrepare(),
      })
    );
    root.appendChild(actRow);

    if (!actions.hasNativeExportHost() && breakdown) {
      const selectedBytes = ui.mode === 'full' ? breakdown.full_bytes : breakdown.light_bytes;
      root.appendChild(
        el(doc, 'p', 'export-hint', t('journal.window.export.browser.hint', [['size', formatBytes(selectedBytes)]]))
      );
    }

    return 'content';
  }

  function mount(ctx) {
    const doc = global.document;
    const root = doc.getElementById('export-root');
    if (!root) throw new Error('export has no root');

    const ui = {
      mode: ctx.place?.mode === 'without_processed_media' ? 'without_processed_media' : 'full',
      estimate: null,
      state: null,
      nativeState: null,
      deviceSpace: null,
      openFolds: { ...ctx.place?.folds },
      startingJob: false,
      cancellingPrep: false,
      refreshingCopy: false,
      browserStarted: false,
      confirmDiscard: false,
      discardConflict: false,
      discardedBytes: null,
      checksumCopy: null,
      dismissedTerminal: false,
      dismissedSavedCleanup: false,
      startError: null,
      notice: '',
      savingNative: false,
      estimateUnread: false,
      stateUnread: false,
    };

    // The copy that was chosen and what was open. How far a copy is comes from the
    // journal each time, and a question about discarding one ends with the page.
    ctx.keep({ save: () => ({ state: { mode: ui.mode, folds: ui.openFolds } }) });

    let reported = false;
    let loaded = false;
    let stopPoll = null;
    let pollEvery = 0;
    let reqCounter = 0;
    // A refresh can clear the displayed error before the discard is confirmed.
    let unfinishedNativeId = null;
    let stateReqSeq = 0;
    let latestAppliedStateSeq = 0;
    let minAcceptedStateSeq = 0;
    let estimateReqSeq = 0;
    let latestAppliedEstimateSeq = 0;
    let minAcceptedEstimateSeq = 0;
    const nowFn = ctx.now || (() => Date.now());

    function makeRequestId() {
      if (global.crypto && typeof global.crypto.randomUUID === 'function') {
        return global.crypto.randomUUID();
      }
      reqCounter += 1;
      return `exp-${nowFn()}-${reqCounter}`;
    }

    function sendNative(type, payload) {
      const pair = getNativeExportHost();
      if (!pair) return null;
      const msg = Object.assign({ type, id: makeRequestId() }, payload || {});
      try {
        const res = pair.host.send(msg);
        if (res && typeof res.then === 'function') {
          res.then((reply) => handleNativeReply(type, reply)).catch(() => nativeAnswered());
        } else if (replyIsObject(res)) {
          handleNativeReply(type, res);
        }
        return res;
      } catch (_err) {
        nativeAnswered();
        return null;
      }
    }

    function nativeAnswered() {
      if (!ui.savingNative) return;
      ui.savingNative = false;
      draw();
    }

    function replyIsObject(val) {
      return Boolean(val && typeof val === 'object');
    }

    function handleNativeReply(type, reply) {
      if (ctx.disposed || !replyIsObject(reply)) return;
      const contract = getExportContract();
      if (contract && reply.type === contract.unsupported) return;
      if (
        contract &&
        type === contract.deviceSpace &&
        (typeof reply.free_bytes === 'number' || typeof reply.available_bytes === 'number')
      ) {
        const freeBytes = typeof reply.free_bytes === 'number' ? reply.free_bytes : reply.available_bytes;
        ui.deviceSpace = Object.assign({}, reply, { free_bytes: freeBytes });
        draw();
        return;
      }
      if (reply.phase) {
        applyNativeStatus(reply);
      }
    }

    function applyNativeStatus(detail) {
      if (ctx.disposed || !detail || typeof detail !== 'object') return;
      ui.savingNative = false;
      unfinishedNativeId = ['error', 'failed', 'paused'].includes(detail.phase) ? detail.export_id : null;
      if (detail.phase === 'idle' || detail.phase === 'cancelled') {
        ui.nativeState = null;
      } else {
        ui.nativeState = Object.assign({}, detail);
      }
      draw();
    }

    function endPoll() {
      stopPoll?.();
      stopPoll = null;
      pollEvery = 0;
    }

    // Reads again while something is under way, and what couldn't be read.
    function schedulePoll() {
      if (ctx.disposed) return;
      const fast = ui.estimate?.status === 'measuring' || ui.state?.status === 'preparing';
      const slow = !ui.estimate || needsState();
      const every = ui.refreshingCopy ? 0 : fast ? POLL_FAST_MS : slow ? POLL_READY_MS : 0;
      if (every === pollEvery) return;
      endPoll();
      if (!every) return;
      pollEvery = every;
      stopPoll = ctx.visibleInterval(() => reread(!ui.estimate || ui.estimate.status === 'measuring', needsState()), every);
    }

    function needsState() {
      return !ui.state || ui.stateUnread || inDoubt.has('prepared-copy') || ui.state.other_requester_busy
        || ['preparing', 'ready'].includes(ui.state.status);
    }

    // What the page shows is read once each time it is back in use, and not
    // while a change is out. Until then that read is owed, unless the change
    // makes it itself.
    let changesOut = 0;
    const owed = { estimate: false, state: false };
    function readReturned() {
      if (changesOut) {
        owed.estimate = true;
        owed.state = true;
        return undefined;
      }
      return reread(true, true);
    }
    function readOwed() {
      return changesOut || !(owed.estimate || owed.state) ? undefined : reread(owed.estimate, owed.state);
    }

    // The changes nobody could confirm, and how a read shows each.
    const inDoubt = new Map();
    function lookFor(of, read) {
      inDoubt.forEach((doubt, subject) => {
        if (doubt.of !== of || !doubt.shown(read)) return;
        inDoubt.delete(subject);
        global.SolWrites.settled(ctx, subject);
        ui.notice = '';
        doubt.landed?.(read);
      });
    }

    function reread(estimate, state) {
      if (ctx.disposed || (changesOut && (ui.refreshingCopy || owed.state))) return undefined;
      return Promise.all([estimate && loadEstimate(), state && loadState()]).then((applied) => {
        if (ctx.disposed) return;
        if (applied.some(Boolean)) draw();
        schedulePoll();
      });
    }

    // The saved state, and what is drawn from it.
    async function reload(...reads) {
      await Promise.all(reads);
      if (ctx.disposed) return;
      draw();
      schedulePoll();
    }

    function loadEstimate(opts) {
      const seq = ++estimateReqSeq;
      if (!changesOut) owed.estimate = false;
      if (opts && opts.authoritative) {
        minAcceptedEstimateSeq = seq;
      }
      return ctx.read(API_ESTIMATE, { fresh: Boolean(opts && opts.authoritative) })
        .then((data) => {
          if (!data || ctx.disposed) return false;
          if (seq < latestAppliedEstimateSeq || seq < minAcceptedEstimateSeq) return false;
          latestAppliedEstimateSeq = seq;
          ui.estimate = withSavedSize(data);
          ui.estimateUnread = false;
          lookFor('estimate', data);
          return true;
        })
        .catch(() => {
          ui.estimateUnread = true;
          return false;
        });
    }

    // Answered also when the view is gone, so what waits for it can end.
    function readNow(url) {
      return global.SolWrites.page().read(url, { fresh: true, scope: 'shell' });
    }

    function readState() {
      return readNow(API_STATE);
    }

    function currentChecksum({ export_id, sha256 }) {
      return ui.state?.status === 'ready' && ui.state.ready?.export_id === export_id
        && ui.state.ready.sha256 === sha256;
    }

    function setState(state) {
      ui.state = state;
      if (ui.checksumCopy && !currentChecksum(ui.checksumCopy)) ui.checksumCopy = null;
    }

    function loadState(opts) {
      const seq = ++stateReqSeq;
      if (!changesOut) owed.state = false;
      if (opts && opts.authoritative) {
        minAcceptedStateSeq = seq;
      }
      return (opts && opts.authoritative ? readState() : ctx.read(API_STATE))
        .then((data) => {
          if (!data || ctx.disposed) return false;
          if (seq < latestAppliedStateSeq || seq < minAcceptedStateSeq) return false;
          latestAppliedStateSeq = seq;
          const prevStatus = ui.state && ui.state.status;
          const prevReadyId = ui.state && ui.state.ready && ui.state.ready.export_id;
          const nextReadyId = data.ready && data.ready.export_id;
          const newJob = ui.state?.active_job?.job_id !== data.active_job?.job_id;
          setState(data);
          ui.stateUnread = false;
          if (data.status !== 'preparing' || newJob) ui.cancellingPrep = false;
          if (prevStatus !== data.status || prevReadyId !== nextReadyId || newJob) {
            ui.notice = '';
            ui.startError = null;
            ui.dismissedTerminal = false;
            ui.confirmDiscard = false;
            ui.discardConflict = false;
            ui.dismissedSavedCleanup = false;
            if (
              ui.nativeState &&
              (ui.nativeState.phase === 'error' || ui.nativeState.phase === 'failed') &&
              (!ui.nativeState.export_id || ui.nativeState.export_id === prevReadyId)
            ) {
              ui.nativeState = null;
            }
            if (data.status !== 'ready' || prevReadyId !== nextReadyId) {
              ui.browserStarted = false;
            }
          }
          lookFor('state', data);
          return true;
        })
        .catch(() => {
          ui.stateUnread = true;
          return false;
        });
    }

    // `ended` draws what became of the change, also when that comes late.
    //
    // `first` is for what is made anew each time. It reads what is there right
    // before the change goes, since the owner may have had a question to answer,
    // and gives the ending when the change isn't to be sent.
    // `of` is the read that shows the change, and `landed` draws what that read
    // can't, when it shows one that nobody could confirm.
    async function change(subject, url, init, { first, ended, of = 'state', landed, ...options }) {
      const where = global.location.pathname;
      let unsent = false;
      let closed = false;
      const tell = (result) => {
        if (ctx.disposed) return undefined;
        const end = unsent ? { state: 'not_sent' } : result.value?.instead || result;
        if (end.state === 'unconfirmed') inDoubt.set(subject, { of, shown: options.shown, landed });
        else if (end.state !== 'not_sent') inDoubt.delete(subject);
        return ended(end);
      };
      const settle = () => global.SolWrites.settle(ctx, {
        subject,
        intent: JSON.stringify([init.method, url, init.body ?? null]),
        send: async () => {
          if (first) {
            unsent = true;
            const instead = await first();
            if (ctx.disposed) {
              const title = global.SolWrites.unsettledText('not_sent');
              global.AppServices?.notifications?.show({ icon: 'triangle-alert', title, action: where });
              return { instead: { state: 'not_sent' } };
            }
            // Nothing is sent from behind the lock, or once the owner was told.
            if (closed || global.solDashboardLock?.covered === true) return { instead: { state: 'not_sent' } };
            unsent = false;
            if (instead) return { instead };
          }
          return ctx.read(url, { ...init, noAuthRedirect: true });
        },
        late: tell,
        ...options,
      });
      changesOut += 1;
      let result = await settle();
      // An older press was made after all, and this one sent nothing yet.
      if (first && result.earlier && !ctx.disposed) result = await settle();
      closed = true;
      changesOut -= 1;
      await tell(result);
      await readOwed();
    }

    // What the owner is told of a change that isn't known to be made.
    function unsaved(result) {
      return global.SolWrites.unsettledText(result.state) || (result.state === 'denied' && result.error.serverMessage) || '';
    }

    // The journal gives these codes only before it changes anything.
    function refusedWith(...codes) {
      return (error) => codes.includes(error.payload?.code);
    }

    const actions = {
      hasNativeExportHost: () => getNativeExportHost() !== null,
      isOlderPairedHost: () => isOlderPairedHost(),
      isSavedCleanupDismissed: () => ui.dismissedSavedCleanup,
      isRefreshingCopy: () => ui.refreshingCopy,
      selectMode(mode) {
        ui.mode = mode;
        ui.startError = null;
        draw();
      },
      async refreshEstimate() {
        const seq = ++estimateReqSeq;
        minAcceptedEstimateSeq = seq;
        const before = ui.estimate;
        let was = null;
        ui.notice = '';
        ui.estimate = Object.assign({}, before || {}, { status: 'measuring' });
        draw();
        await change('estimate', API_ESTIMATE_REFRESH, { method: 'POST' }, {
          kind: 'measure',
          of: 'estimate',
          repeatable: true,
          first: async () => {
            was = await readNow(API_ESTIMATE).catch(() => null);
            return was ? null : { state: 'not_sent' };
          },
          check: () => readNow(API_ESTIMATE),
          shown: (estimate) => Boolean(was) && (estimate.status === 'measuring' || estimate.measured_at !== was.measured_at),
          ended: async (result) => {
            if (result.state === 'dropped') return;
            ui.notice = '';
            if (result.state !== 'saved') {
              ui.estimate = was ? withSavedSize(was) : before;
              ui.notice = unsaved(result);
            } else if (!result.value) {
              await loadEstimate({ authoritative: true });
            } else if (seq >= latestAppliedEstimateSeq && seq >= minAcceptedEstimateSeq) {
              latestAppliedEstimateSeq = seq;
              ui.estimate = withSavedSize(result.value);
            }
            await reload();
          },
        });
      },
      async startPrepare() {
        if (ui.startingJob) return;
        const mode = ui.mode;
        let was = null;
        let read = null;
        const shown = (state) => Boolean(was) && (state.ready?.mode === mode
          || (state.active_job?.mode === mode && (state.status === 'preparing' || state.active_job.job_id !== was.active_job?.job_id)));
        ui.startingJob = true;
        ui.startError = null;
        ui.notice = '';
        ui.discardedBytes = null;
        ui.dismissedTerminal = true;
        draw();
        await change('prepared-copy', API_JOBS, {
          method: 'POST',
          headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
          body: JSON.stringify({ mode, replace: false }),
        }, {
          kind: 'prepare',
          refused: refusedWith('export_busy', 'active_download_in_progress', 'insufficient_journal_space', 'export_staging_unavailable', 'prepare_failed'),
          // Making a copy deletes the one that is ready. One this page doesn't
          // know of, from an earlier press or another page, is shown instead.
          first: async () => {
            if (!await loadState({ authoritative: true })) return { state: 'not_sent' };
            if (['preparing', 'ready'].includes(ui.state.status)) return { state: 'saved', there: true };
            was = ui.state;
            ui.dismissedTerminal = true;
            return null;
          },
          check: async () => (read = await readState()),
          shown,
          ended: async (result) => {
            ui.startingJob = false;
            ui.notice = '';
            if (result.state === 'saved') {
              // Under way whatever becomes of the next read.
              if (result.value?.status === 'preparing') {
                setState({ ...ui.state, status: 'preparing', active_job: { job_id: result.value.job_id, mode, phase: 'scanning' } });
              } else if (read && shown(read) && !shown(ui.state)) {
                setState(read);
              }
            } else if (result.state !== 'refused') {
              ui.notice = unsaved(result);
            }
            const again = ['saved', 'refused'].includes(result.state) && !result.there;
            const readAgain = again && await loadState({ authoritative: true });
            // The browser can send it twice, and the second is refused for the first's sake.
            if (result.state === 'refused' && !(readAgain && shown(ui.state))) ui.startError = { code: result.error.payload.code, detail: result.error.payload.detail };
            await reload();
          },
        });
      },
      async cancelPrepare(jobId) {
        if (ui.cancellingPrep) return;
        ui.cancellingPrep = true;
        ui.notice = '';
        draw();
        const running = (state) => state.status === 'preparing' && state.active_job?.job_id === jobId;
        await change(`job:${jobId}`, `${API_JOBS}/${encodeURIComponent(jobId)}/cancel`, { method: 'POST' }, {
          kind: 'cancel',
          // Not found is a copy that is no longer being made.
          refused: [404],
          // A cancelled copy takes a moment to stop.
          check: async () => {
            let state = await readState();
            for (let i = 0; i < 5 && running(state); i += 1) {
              await new Promise((resolve) => ctx.setTimeout(resolve, POLL_FAST_MS));
              state = await readState();
            }
            return state;
          },
          shown: (state) => !running(state),
          ended: async (result) => {
            ui.notice = '';
            if (['saved', 'refused'].includes(result.state)) {
              await reload(loadState({ authoritative: true }));
              return;
            }
            ui.cancellingPrep = false;
            ui.notice = unsaved(result);
            await reload();
          },
        });
      },
      openDiscardConfirm() {
        ui.confirmDiscard = true;
        ui.discardConflict = false;
        draw();
      },
      closeDiscardConfirm() {
        ui.confirmDiscard = false;
        draw();
      },
      async confirmDiscardNow(expectedExportId, expectedSizeBytes) {
        const ready = ui.state && ui.state.ready;
        if (!ready) return;
        const targetId = expectedExportId || ready.export_id;
        if (ready.export_id !== targetId) return;
        const sizeBytes = typeof expectedSizeBytes === 'number' ? expectedSizeBytes : ready.size_bytes;
        ui.notice = '';
        let read = null;
        const shown = (state) => state.ready
          ? Boolean(state.ready.export_id) && state.ready.export_id !== targetId
          : ['idle', 'preparing', 'cancelled', 'expired', 'failed', 'erased_invalidated'].includes(state.status);
        // Another copy may be ready by now, with a question or a save of its own.
        const onAnother = () => Boolean(ui.state?.ready) && ui.state.ready.export_id !== targetId;
        const discarded = (state) => {
          const pair = getNativeExportHost();
          if (targetId && unfinishedNativeId === targetId && pair?.host.types.includes(pair.contract.cancel)) {
            unfinishedNativeId = null;
            sendNative(pair.contract.cancel, { export_id: targetId });
          }
          if (onAnother()) return;
          ui.confirmDiscard = false;
          ui.discardConflict = false;
          ui.nativeState = null;
          // A discarded copy leaves nothing behind. One that expired, or was
          // replaced, is gone too, and the journal says which. One that another
          // requester's copy replaced looks discarded but for that copy.
          if (!state || !shown(state) || (state.status === 'idle' && !state.other_requester_busy)) ui.discardedBytes = sizeBytes;
        };
        await change(`copy:${targetId}`, `/app/export/api/ready/${encodeURIComponent(targetId)}`, { method: 'DELETE' }, {
          kind: 'discard',
          refused: refusedWith('export_not_found', 'active_download_in_progress', 'export_staging_unavailable'),
          check: async () => (read = await readState()),
          shown,
          landed: discarded,
          ended: async (result) => {
            if (result.state === 'dropped') return;
            ui.notice = '';
            // The browser can send it twice, and the second finds no copy.
            const missing = result.error?.payload?.code === 'export_not_found' && await readState().catch(() => null);
            if (missing && shown(missing)) {
              discarded(missing);
            } else if (result.state === 'refused') {
              if (!onAnother()) ui.confirmDiscard = false;
              if (result.error.payload.code === 'active_download_in_progress' && !onAnother()) {
                ui.discardConflict = true;
                draw();
                return;
              }
              await reload(loadState({ authoritative: true }));
              return;
            } else if (result.state !== 'saved') {
              ui.notice = unsaved(result);
              await reload();
              return;
            } else {
              discarded(read);
            }
            // Gone whatever becomes of the next read.
            if (ui.state?.ready?.export_id === targetId) {
              setState({ ...ui.state, status: 'idle', active_job: null, ready: null });
            }
            await reload(loadState({ authoritative: true }), loadEstimate({ authoritative: true }));
          },
        });
      },
      dismissSavedCleanup() {
        ui.dismissedSavedCleanup = true;
        draw();
      },
      // A browser shows a download that failed as a failed file, never our words.
      // So the journal is asked for the first byte before the browser asks for all.
      async startBrowserDownload(link, event) {
        const asked = link === ui.downloadAsked;
        ui.downloadAsked = null;
        const plain = !(event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey);
        // An older app follows only the press itself.
        if (asked || !plain || actions.isOlderPairedHost()) {
          ui.browserStarted = true;
          draw();
          return;
        }
        event.preventDefault();
        if (ui.askingDownload) return;
        ui.askingDownload = true;
        const copyId = ui.state?.ready?.export_id;
        // No answer in time says nothing about the copy: the browser asks for it itself.
        const asking = new AbortController();
        const limit = ctx.setTimeout(() => asking.abort(), DOWNLOAD_ANSWER_MS);
        const said = await global.fetch(link.getAttribute('href'), { headers: { Range: 'bytes=0-0' }, cache: 'no-store', signal: asking.signal })
          .then((response) => {
            if (!response.ok) return response.json();
            response.body?.cancel();
            return null;
          })
          .catch(() => null);
        ctx.clearTimeout(limit);
        ui.askingDownload = false;
        if (ctx.disposed) return;
        if (typeof said?.code !== 'string') {
          ui.startError = null;
          ui.downloadAsked = link;
          link.click();
          return;
        }
        await loadState({ authoritative: true });
        ui.browserStarted = false;
        ui.startError = { code: said.code, detail: said.detail, copyId };
        await reload();
      },
      dropFailedCopy() {
        const failed = ui.startError?.copyId;
        ui.startError = null;
        const ready = ui.state?.ready;
        if (ready && ready.export_id === failed) return actions.confirmDiscardNow(failed);
        // Another copy took its place, and nothing is wrong with that one.
        if (ready) return draw();
        ui.dismissedTerminal = true;
        return draw();
      },
      async copyChecksum({ export_id, sha256 }, button) {
        if (ctx.disposed) return;
        // A poll can have accepted the next archive while this button is still visible.
        button.textContent = t('journal.window.export.ready.checksum.copy');
        const attempt = { export_id, sha256, copied: false };
        ui.checksumCopy = currentChecksum(attempt) ? attempt : null;
        try {
          await global.navigator.clipboard.writeText(sha256);
        } catch {
          return;
        }
        if (ctx.disposed || ui.checksumCopy !== attempt) return;
        attempt.copied = true;
        draw();
      },
      clearError() {
        ui.startError = null;
        ui.dismissedTerminal = true;
        draw();
      },
      clearErrorAndPrepare() {
        ui.startError = null;
        ui.dismissedTerminal = true;
        actions.startPrepare();
      },
      clearErrorAndSelectLight() {
        ui.startError = null;
        ui.dismissedTerminal = true;
        ui.mode = 'without_processed_media';
        draw();
      },
      startNativeSave(ready) {
        const contract = getExportContract();
        if (!contract || ui.savingNative) return;
        ui.dismissedSavedCleanup = false;
        // Until the app says how it stands, a second press would start a second save.
        unfinishedNativeId = null;
        ui.savingNative = true;
        ctx.setTimeout(nativeAnswered, 10000);
        draw();
        sendNative(contract.start, {
          export_id: ready.export_id,
          download_path: ready.download_path,
          filename: ready.filename,
          size_bytes: ready.size_bytes,
          sha256: ready.sha256,
          etag: ready.etag,
          mode: ready.mode,
        });
      },
      retryNativeSave() {
        const ready = ui.state && ui.state.ready;
        ui.nativeState = null;
        if (ready) {
          actions.startNativeSave(ready);
        } else {
          draw();
        }
      },
      refreshCurrentCopy() {
        if (ui.refreshingCopy) return;
        endPoll();
        ui.refreshingCopy = true;
        changesOut += 1;
        draw();
        Promise.all([loadState({ authoritative: true }), loadEstimate({ authoritative: true })])
          .finally(() => { changesOut -= 1; })
          .then(([stateOk]) => {
            if (ctx.disposed) return;
            ui.refreshingCopy = false;
            if (stateOk) {
              ui.nativeState = null;
              ui.startError = null;
              ui.dismissedTerminal = false;
            }
            draw();
            schedulePoll();
            readOwed();
          })
          .catch(() => {
            if (ctx.disposed) return;
            ui.refreshingCopy = false;
            draw();
            schedulePoll();
          });
      },
      pauseNative() {
        const contract = getExportContract();
        if (!contract || !contract.pause) return;
        sendNative(contract.pause, { export_id: (ui.nativeState && ui.nativeState.export_id) || (ui.state && ui.state.ready && ui.state.ready.export_id) });
      },
      resumeNative() {
        const contract = getExportContract();
        if (!contract || !contract.resume) return;
        sendNative(contract.resume, { export_id: (ui.nativeState && ui.nativeState.export_id) || (ui.state && ui.state.ready && ui.state.ready.export_id) });
      },
      cancelNative() {
        const contract = getExportContract();
        if (!contract || !contract.cancel) return;
        sendNative(contract.cancel, { export_id: (ui.nativeState && ui.nativeState.export_id) || (ui.state && ui.state.ready && ui.state.ready.export_id) });
      },
      revealNative() {
        const contract = getExportContract();
        if (!contract || !contract.reveal) return;
        sendNative(contract.reveal, { export_id: (ui.nativeState && ui.nativeState.export_id) || (ui.state && ui.state.ready && ui.state.ready.export_id) });
      },
    };

    function draw() {
      // Until the first reads are back there is only a running save to show.
      if (!loaded && !ui.nativeState) return;
      const active = doc.activeElement;
      const focusKey = active && typeof active.getAttribute === 'function'
        ? active.getAttribute('data-export-focus')
        : null;
      const readiness = render(doc, root, ui, actions);
      for (const node of root.querySelectorAll('[data-export-focus]')) {
        node.setAttribute('data-place-part', node.getAttribute('data-export-focus'));
      }
      if (focusKey) {
        const again = Array.from(root.querySelectorAll('[data-export-focus]'))
          .find((node) => node.getAttribute('data-export-focus') === focusKey);
        if (again && typeof again.focus === 'function') again.focus({ preventScroll: true });
      }
      if (!reported) {
        reported = true;
        ctx.ready(readiness);
      }
    }

    const contract = getExportContract();
    if (contract) {
      ctx.on(global, contract.event, (event) => {
        if (event && event.detail) applyNativeStatus(event.detail);
      });
      if (getNativeExportHost()) {
        sendNative(contract.status, {});
        if (contract.deviceSpace) {
          const pair = getNativeExportHost();
          if (pair && pair.host.types.includes(contract.deviceSpace)) {
            sendNative(contract.deviceSpace, {});
          }
        }
      }
    }

    ctx.onReturn(readReturned);

    function load() {
      return Promise.all([loadEstimate(), loadState()]).then(([estimate, state]) => {
        if (ctx.disposed) return;
        if (!estimate && !state && !reported) {
          root.innerHTML = global.SurfaceState.error({ retry: true });
          root.querySelector('.surface-state-retry')?.addEventListener('click', load);
          ctx.ready('error');
          return;
        }
        loaded = true;
        draw();
        schedulePoll();
      });
    }
    load();
  }

  // A copy that is ready or being made is drawn without the sizes.
  async function needs(_route, read) {
    const state = await read(API_STATE);
    if (!['preparing', 'ready'].includes(state?.status)) await read(API_ESTIMATE);
  }

  const api = {
    formatBytes,
    getNativeExportHost,
    isOlderPairedHost,
    render,
    mount,
  };

  if (typeof module !== 'undefined' && module.exports) module.exports = api;
  if (global.SolViews && typeof global.SolViews.register === 'function') {
    global.SolViews.register('export', { needs, mount });
  }
})(typeof window !== 'undefined' ? window : globalThis);
