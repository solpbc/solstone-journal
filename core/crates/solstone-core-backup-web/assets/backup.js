// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

// Backup on the view contract (static/views.js). The script only registers the
// view, which always opens at its status, as far down as the owner was. Nothing
// it holds is kept: a shown key, a typed credential and an open confirmation end
// with it, and the owner is asked before something typed goes. What the owner
// started goes on without it. Its changes are the page's own, and tell of their
// end wherever the owner is by then.
(function () {
  const STATUS = '/app/backup/status';
  window.SolViews.register('backup', { needs: (_route, read) => read(STATUS), mount: mountBackup, rereadsOnReconnect: true });

  function mountBackup(ctx) {
  const page = window.SolWrites.page();

  const BACKUP_COPY = {
    "service_name": window.JournalI18n.render('journal.window.backup.copy.service.name'),
    "brand_lock": window.JournalI18n.render('journal.window.backup.copy.brand.lock'),
    "intro": {
      "title": window.JournalI18n.render('journal.window.backup.copy.intro.title'),
      "subtitle": window.JournalI18n.render('journal.window.backup.copy.intro.subtitle'),
      "bullets": [
        window.JournalI18n.render('journal.window.backup.copy.intro.bullets.item1'),
        window.JournalI18n.render('journal.window.backup.copy.intro.bullets.item2'),
        window.JournalI18n.render('journal.window.backup.copy.intro.bullets.item3')
      ],
      "optional": window.JournalI18n.render('journal.window.backup.copy.intro.optional'),
      "steps": window.JournalI18n.render('journal.window.backup.copy.intro.steps')
    },
    "educate": {
      "stakes": window.JournalI18n.render('journal.window.backup.copy.educate.stakes')
    },
    "key": {
      "theft_honesty": window.JournalI18n.render('journal.window.backup.copy.key.theft.honesty'),
      "pm_caution": window.JournalI18n.render('journal.window.backup.copy.key.pm.caution'),
      "save_key": window.JournalI18n.render('journal.window.backup.copy.key.save.key'),
      "save_failed": window.JournalI18n.render('journal.window.backup.copy.key.save.failed'),
      "copy_failed": window.JournalI18n.render('journal.window.backup.copy.key.copy.failed'),
      "copy_label": window.JournalI18n.render('journal.window.backup.copy.key.copy.label'),
      "continue": window.JournalI18n.render('journal.window.backup.copy.key.continue'),
      "clipboard_caveat": window.JournalI18n.render('journal.window.backup.copy.key.clipboard.caveat')
    },
    "confirm": {
      "prompt": window.JournalI18n.render('journal.window.backup.copy.confirm.prompt'),
      "escape": window.JournalI18n.render('journal.window.backup.copy.confirm.escape')
    },
    "destination": {
      "repository_hint": window.JournalI18n.render('journal.window.backup.copy.destination.repository.hint'),
      "object_lock_warning": window.JournalI18n.render('journal.window.backup.copy.destination.object.lock.warning'),
      "object_lock_summary": window.JournalI18n.render('journal.window.backup.copy.destination.object.lock.summary'),
      "field_labels": {
        "repository": window.JournalI18n.render('journal.window.backup.copy.destination.field.labels.repository'),
        "backend": window.JournalI18n.render('journal.window.backup.copy.destination.field.labels.backend'),
        "s3": "S3",
        "b2": "B2",
        "access_key_id": window.JournalI18n.render('journal.window.backup.copy.destination.field.labels.access.key.id'),
        "secret_access_key": window.JournalI18n.render('journal.window.backup.copy.destination.field.labels.secret.access.key'),
        "b2_key_id": window.JournalI18n.render('journal.window.backup.copy.destination.field.labels.b2.key.id'),
        "b2_application_key": window.JournalI18n.render('journal.window.backup.copy.destination.field.labels.b2.application.key')
      },
      "reason_labels": {
        "repo_exists": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.repo.exists'),
        "repo_missing": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.repo.missing'),
        "auth_failed": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.auth.failed'),
        "credentials_refused": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.credentials.refused'),
        "access": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.access'),
        "locked": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.locked'),
        "timeout": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.timeout'),
        "unreachable": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.unreachable'),
        "bucket_not_found": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.bucket.not.found'),
        "repository_key_refused": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.repository.key.refused'),
        "setup_cut_short": window.JournalI18n.render('journal.window.backup.copy.destination.reason.labels.setup.cut.short')
      },
      "in_use": {
        "saved": window.JournalI18n.render('journal.window.backup.copy.destination.in.use.saved'),
        "unsaved": window.JournalI18n.render('journal.window.backup.copy.destination.in.use.unsaved'),
        "unsaved_first": window.JournalI18n.render('journal.window.backup.copy.destination.in.use.unsaved.first')
      },
      "existing": {
        "title": window.JournalI18n.render('journal.window.backup.copy.destination.existing.title'),
        "lead": window.JournalI18n.render('journal.window.backup.copy.destination.existing.lead'),
        "shared": window.JournalI18n.render('journal.window.backup.copy.destination.existing.shared'),
        "action": window.JournalI18n.render('journal.window.backup.copy.destination.existing.action'),
        "back": window.JournalI18n.render('journal.window.backup.copy.destination.existing.back'),
        "saved": window.JournalI18n.render('journal.window.backup.copy.destination.existing.saved')
      },
      "edit": {
        "lead": window.JournalI18n.render('journal.window.backup.copy.destination.edit.lead'),
        "keep_hint": window.JournalI18n.render('journal.window.backup.copy.destination.edit.keep.hint'),
        "partial_credentials": window.JournalI18n.render('journal.window.backup.copy.destination.edit.partial.credentials'),
        "checking": window.JournalI18n.render('journal.window.backup.copy.destination.edit.checking'),
        "no_change": window.JournalI18n.render('journal.window.backup.copy.destination.edit.no.change'),
        "saved_credentials": window.JournalI18n.render('journal.window.backup.copy.destination.edit.saved.credentials'),
        "saved_existing": window.JournalI18n.render('journal.window.backup.copy.destination.edit.saved.existing'),
        "saved_new": window.JournalI18n.render('journal.window.backup.copy.destination.edit.saved.new'),
        "confirm_title": window.JournalI18n.render('journal.window.backup.copy.destination.edit.confirm.title'),
        "confirm_lead": window.JournalI18n.render('journal.window.backup.copy.destination.edit.confirm.lead'),
        "confirm_days_unavailable": window.JournalI18n.render('journal.window.backup.copy.destination.edit.confirm.days.unavailable'),
        "confirm_action": window.JournalI18n.render('journal.window.backup.copy.destination.edit.confirm.action'),
        "refusals": {
          "auth_failed": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.auth.failed'),
          "credentials_refused": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.auth.failed'),
          "access": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.access'),
          "backup_key_refused": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.backup.key.refused'),
          "bucket_not_found": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.bucket.not.found'),
          "repository_key_refused": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.repository.key.refused'),
          "unreachable": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.unreachable'),
          "timeout": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.timeout'),
          "locked": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.locked'),
          "setup_cut_short": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.setup.cut.short'),
          "destination_unchanged": window.JournalI18n.render('journal.window.backup.copy.destination.edit.refusals.destination.unchanged')
        }
      },
      "modes": {
        "byo": {
          "title": window.JournalI18n.render('journal.window.backup.copy.destination.modes.byo.title'),
          "desc": window.JournalI18n.render('journal.window.backup.copy.destination.modes.byo.desc'),
          "note": window.JournalI18n.render('journal.window.backup.copy.destination.modes.byo.note')
        },
        "hosted": {
          "title": window.JournalI18n.render('journal.window.backup.copy.destination.modes.hosted.title'),
          "desc": window.JournalI18n.render('journal.window.backup.copy.destination.modes.hosted.desc'),
          "note": window.JournalI18n.render('journal.window.backup.copy.destination.modes.hosted.note'),
          "cta": window.JournalI18n.render('journal.window.backup.copy.destination.modes.hosted.cta')
        }
      }
    },
    "hosted": {
      "setup_hint": window.JournalI18n.render('journal.window.backup.copy.hosted.setup.hint'),
      "location_label": window.JournalI18n.render('journal.window.backup.copy.hosted.location.label'),
      "location_detail_summary": window.JournalI18n.render('journal.window.backup.copy.hosted.location.detail.summary'),
      "manage_label": window.JournalI18n.render('journal.window.backup.copy.hosted.manage.label'),
      "open_portal": window.JournalI18n.render('journal.window.backup.copy.hosted.open.portal'),
      "manage_url": "https://services.solstone.app/services/backup"
    },
    "management": {
      "destructive_action": window.JournalI18n.render('journal.window.backup.copy.management.destructive.action'),
      "destructive_caption": window.JournalI18n.render('journal.window.backup.copy.management.destructive.caption'),
      "teardown_gate_unavailable_lead": window.JournalI18n.render('journal.window.backup.copy.management.teardown.gate.unavailable.lead'),
      "teardown_gate_zero_lead": window.JournalI18n.render('journal.window.backup.copy.management.teardown.gate.zero.lead'),
      "teardown_gate_hosted_unavailable_lead": window.JournalI18n.render('journal.window.backup.copy.management.teardown.gate.hosted.unavailable.lead'),
      "teardown_gate_hosted_zero_lead": window.JournalI18n.render('journal.window.backup.copy.management.teardown.gate.hosted.zero.lead'),
      "teardown_confirm_phrase": "delete",
      "teardown_confirm_prompt": window.JournalI18n.render('journal.window.backup.copy.management.teardown.confirm.prompt'),
      "teardown_confirm_action": window.JournalI18n.render('journal.window.backup.copy.management.teardown.confirm.action'),
      "teardown_cancel_action": window.JournalI18n.render('journal.window.backup.copy.management.teardown.cancel.action'),
      "teardown_restore_first_action": window.JournalI18n.render('journal.window.backup.copy.management.teardown.restore.first.action'),
      "teardown_hosted_done": window.JournalI18n.render('journal.window.backup.copy.management.teardown.hosted.done'),
      "rotate_key_summary": window.JournalI18n.render('journal.window.backup.copy.management.rotate.key.summary'),
      "rotate_key_caption": window.JournalI18n.render('journal.window.backup.copy.management.rotate.key.caption'),
      "rotate_confirm_title": window.JournalI18n.render('journal.window.backup.copy.management.rotate.confirm.title'),
      "rotate_confirm_body": window.JournalI18n.render('journal.window.backup.copy.management.rotate.confirm.body'),
      "rotate_confirm_leak_title": window.JournalI18n.render('journal.window.backup.copy.management.rotate.confirm.leak.title'),
      "rotate_confirm_leak": window.JournalI18n.render('journal.window.backup.copy.management.rotate.confirm.leak'),
      "rotate_confirm_leak_own": window.JournalI18n.render('journal.window.backup.copy.management.rotate.confirm.leak.own'),
      "rotate_confirm_leak_hosted": window.JournalI18n.render('journal.window.backup.copy.management.rotate.confirm.leak.hosted'),
      "rotate_confirm_leak_wait": window.JournalI18n.render('journal.window.backup.copy.management.rotate.confirm.leak.wait'),
      "rotate_failed_changing": window.JournalI18n.render('journal.window.backup.copy.management.rotate.failed.changing'),
      "rotate_confirm_action": window.JournalI18n.render('journal.window.backup.copy.management.rotate.confirm.action'),
      "rotate_confirm_cancel": window.JournalI18n.render('journal.window.backup.copy.management.rotate.confirm.cancel'),
      "retention_hint": window.JournalI18n.render('journal.window.backup.copy.management.retention.hint'),
      "pause": {
        "title": window.JournalI18n.render('journal.window.backup.copy.management.pause.title'),
        "caption": window.JournalI18n.render('journal.window.backup.copy.management.pause.caption')
      },
      "paused": {
        "title": window.JournalI18n.render('journal.window.backup.copy.management.paused.title'),
        "body": window.JournalI18n.render('journal.window.backup.copy.management.paused.body'),
        "hosted_note": window.JournalI18n.render('journal.window.backup.copy.management.paused.hosted.note')
      },
      "status_labels": {
        "last_backup": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.last.backup'),
        "last_successful_backup": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.last.successful.backup'),
        "backup_attempt_unknown": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.backup.attempt.unknown'),
        "backup_history_unknown": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.backup.history.unknown'),
        "backup_history_details": window.JournalI18n.render('journal.window.backup.history.details'),
        "backup_history_note": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.backup.history.note'),
        "last_prune": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.last.prune'),
        "last_prune_failed": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.last.prune.failed'),
        "last_verification": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.last.verification'),
        "not_available": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.not.available'),
        "not_yet": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.not.yet'),
        "enabled": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.enabled'),
        "disabled": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.disabled'),
        "destination": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.destination'),
        "retention": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.retention'),
        "setup": window.JournalI18n.render('journal.window.backup.copy.management.status.labels.setup')
      },
      "retention_labels": {
        "hourly": window.JournalI18n.render('journal.window.backup.copy.management.retention.labels.hourly'),
        "daily": window.JournalI18n.render('journal.window.backup.copy.management.retention.labels.daily'),
        "weekly": window.JournalI18n.render('journal.window.backup.copy.management.retention.labels.weekly'),
        "monthly": window.JournalI18n.render('journal.window.backup.copy.management.retention.labels.monthly')
      }
    },
    "status": {
      "last_backup": {
        "never_run": window.JournalI18n.render('journal.window.backup.copy.status.last.backup.never.run'),
      },
    },
    "offload": {
      "title": window.JournalI18n.render('journal.window.backup.copy.offload.title'),
      "unsupported": window.JournalI18n.render('journal.window.backup.copy.offload.unsupported'),
      "stakes": window.JournalI18n.render('journal.window.backup.copy.offload.stakes.v2'),
      "stalled_lead": window.JournalI18n.render('journal.window.backup.copy.offload.stalled.lead'),
      "backup_only_label": window.JournalI18n.render('journal.window.backup.copy.offload.backup.only.label'),
      "restore_report": {
        "files": window.JournalI18n.render('journal.window.backup.copy.offload.restore.report.files'),
        "held": window.JournalI18n.render('journal.window.backup.copy.offload.restore.report.held'),
        "dispositions": {
          "published": window.JournalI18n.render('journal.window.backup.copy.offload.restore.report.dispositions.published'),
          "already_present": window.JournalI18n.render('journal.window.backup.copy.offload.restore.report.dispositions.already.present'),
          "conflict": window.JournalI18n.render('journal.window.backup.copy.offload.restore.report.dispositions.conflict'),
          "unverified": window.JournalI18n.render('journal.window.backup.copy.offload.restore.report.dispositions.unverified'),
          "unattempted": window.JournalI18n.render('journal.window.backup.copy.offload.restore.report.dispositions.unattempted')
        }
      },
      "disable_note": window.JournalI18n.render('journal.window.backup.copy.offload.disable.note'),
      "paused_note": window.JournalI18n.render('journal.window.backup.copy.offload.paused.note'),
      "paused_enable_note": window.JournalI18n.render('journal.window.backup.copy.offload.paused.enable.note'),
      "unavailable_lead": window.JournalI18n.render('journal.window.backup.copy.offload.unavailable.lead'),
      "action_error": window.JournalI18n.render('journal.window.backup.copy.offload.action.error'),
      "invalid_limits": window.JournalI18n.render('journal.window.backup.copy.offload.invalid.limits'),
      "enable_hint": window.JournalI18n.render('journal.window.backup.copy.offload.enable.hint'),
      "not_ready": window.JournalI18n.render('journal.window.backup.copy.offload.not.ready'),
      "labels": {
        "gb_suffix": "GB",
        "budget_gb": window.JournalI18n.render('journal.window.backup.copy.offload.labels.budget.gb'),
        "floor_gb": window.JournalI18n.render('journal.window.backup.copy.offload.labels.floor.gb'),
        "budget_short": window.JournalI18n.render('journal.window.backup.copy.offload.labels.budget.short'),
        "floor_short": window.JournalI18n.render('journal.window.backup.copy.offload.labels.floor.short'),
        "raw_media": window.JournalI18n.render('journal.window.backup.copy.offload.labels.raw.media'),
        "known": window.JournalI18n.render('journal.window.backup.copy.offload.labels.known'),
        "device_free": window.JournalI18n.render('journal.window.backup.copy.offload.labels.device.free'),
        "device_total": window.JournalI18n.render('journal.window.backup.copy.offload.labels.device.total'),
        "last_offload": window.JournalI18n.render('journal.window.backup.copy.offload.labels.last.offload'),
        "last_verify": window.JournalI18n.render('journal.window.backup.copy.offload.labels.last.verify'),
        "last_restore": window.JournalI18n.render('journal.window.backup.copy.offload.labels.last.restore'),
        "last_completed": window.JournalI18n.render('journal.window.backup.copy.offload.labels.last.completed'),
        "days": window.JournalI18n.render('journal.window.backup.copy.offload.labels.days'),
      },
      "result_labels": {
        "ok": window.JournalI18n.render('journal.window.backup.copy.offload.result.labels.ok'),
        "skipped": window.JournalI18n.render('journal.window.backup.copy.offload.result.labels.skipped'),
        "stalled": window.JournalI18n.render('journal.window.backup.copy.offload.result.labels.stalled'),
        "partial": window.JournalI18n.render('journal.window.backup.copy.offload.result.labels.partial'),
        "error": window.JournalI18n.render('journal.window.backup.copy.offload.result.labels.error'),
        "unknown": window.JournalI18n.render('journal.window.backup.copy.offload.result.labels.unknown')
      },
      "reason_unavailable": window.JournalI18n.render('journal.window.backup.copy.offload.reason.unavailable'),
      "verification_integrity_failed": window.JournalI18n.render('journal.window.backup.copy.offload.verification.integrity.failed'),
      "actions": {
        "prepare": window.JournalI18n.render('journal.window.backup.copy.offload.actions.prepare'),
        "check_preparation": window.JournalI18n.render('journal.window.backup.copy.offload.actions.check.preparation'),
        "review_originals": window.JournalI18n.render('journal.window.backup.copy.offload.actions.review.originals'),
        "enable": window.JournalI18n.render('journal.window.backup.copy.offload.actions.enable'),
        "save": window.JournalI18n.render('journal.window.backup.copy.offload.actions.save'),
        "disable": window.JournalI18n.render('journal.window.backup.copy.offload.actions.disable'),
        "restore_day": window.JournalI18n.render('journal.window.backup.copy.offload.actions.restore.day')
      },
      "messages": {
        "saved": window.JournalI18n.render('journal.window.backup.copy.offload.messages.saved'),
        "empty_days": window.JournalI18n.render('journal.window.backup.copy.offload.messages.empty.days'),
        "incomplete": window.JournalI18n.render('journal.window.backup.copy.offload.messages.incomplete'),
        "degraded": window.JournalI18n.render('journal.window.backup.copy.offload.messages.degraded')
      },
      "prepare_hint": window.JournalI18n.render('journal.window.backup.copy.offload.prepare.hint'),
      "preparation": {
        "checking": window.JournalI18n.render('journal.window.backup.copy.offload.preparation.checking'),
        "pending": window.JournalI18n.render('journal.window.backup.copy.offload.preparation.pending'),
        "finished": window.JournalI18n.render('journal.window.backup.copy.offload.preparation.finished'),
        "failed": window.JournalI18n.render('journal.window.backup.copy.offload.preparation.failed'),
        "unavailable": window.JournalI18n.render('journal.window.backup.copy.offload.preparation.unavailable')
      },
      "stall_reason_labels": {
        "backup_not_ready": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.backup.not.ready'),
        "backup_failing": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.backup.failing'),
        "verification_missing": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.verification.missing'),
        "verification_overdue": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.verification.overdue'),
        "verification_failed": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.verification.failed'),
        "locked": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.locked'),
        "archive_failed": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.archive.failed'),
        "confirm_failed": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.confirm.failed'),
        "confirm_tool_failed": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.confirm.tool.failed'),
        "segment_identity": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.unexpected.error'),
        "unexpected_error": window.JournalI18n.render('journal.window.backup.copy.offload.stall.reason.labels.unexpected.error')
      },
      "restore_reason_labels": {
        "repository_mismatch": window.JournalI18n.render('journal.window.backup.offload.storage.skipped'),
        "archive_unbound": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.archive.unbound'),
        "auth_failed": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.auth.failed'),
        "backup_not_ready": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.backup.not.ready'),
        "destination_admission_failed": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.destination.admission.failed'),
        "failed": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.failed'),
        "hosted_entitlement_inactive": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.hosted.entitlement.inactive'),
        "insufficient_free_space": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.insufficient.free.space'),
        "ledger_degraded": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.ledger.degraded'),
        "legacy_read_failed": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.legacy.read.failed'),
        "legacy_review_held": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.legacy.review.held'),
        "legacy_verification_failed": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.legacy.verification.failed'),
        "locked": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.locked'),
        "missing_file_after_restore": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.missing.file.after.restore'),
        "nothing_to_restore": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.nothing.to.restore'),
        "repo_missing": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.repo.missing'),
        "restore_conflict": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.restore.conflict'),
        "restore_held": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.restore.held'),
        "restore_not_published": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.restore.not.published'),
        "segment_identity": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.segment.identity'),
        "segment_missing": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.segment.missing'),
        "timeout": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.timeout'),
        "verification_failed": window.JournalI18n.render('journal.window.backup.copy.offload.restore.reason.labels.verification.failed')
      }
    },
    "phase_labels": {
      "cleanup_pending": window.JournalI18n.render('journal.window.backup.copy.phase.labels.cleanup.pending'),
      "setting_up": window.JournalI18n.render('journal.window.backup.copy.phase.labels.setting.up'),
      "restoring": window.JournalI18n.render('journal.window.backup.copy.phase.labels.restoring'),
      "rotating": window.JournalI18n.render('journal.window.backup.copy.phase.labels.rotating'),
      "tearing_down": window.JournalI18n.render('journal.window.backup.copy.phase.labels.tearing.down'),
      "done": window.JournalI18n.render('journal.window.backup.copy.phase.labels.done'),
      "degraded": window.JournalI18n.render('journal.window.backup.copy.phase.labels.degraded'),
      "refused": window.JournalI18n.render('journal.window.backup.copy.phase.labels.refused'),
      "error": window.JournalI18n.render('journal.window.backup.copy.phase.labels.error'),
      "loading": window.JournalI18n.render('journal.window.backup.copy.phase.labels.loading'),
      "empty": window.JournalI18n.render('journal.window.backup.copy.phase.labels.empty')
    },
    "operation_reason_labels": {
      "backup_paused": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.paused'),
      "cleanup_pending": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.cleanup.pending'),
      "backup_busy": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.busy'),
      "destination_changed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.destination.changed'),
      "recovery_key_refused": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.recovery.key.refused'),
      "journal_busy": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.journal.busy'),
      "backup_setup_changed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.setup.changed'),
      "pds_recovery_bound": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.pds.recovery.bound'),
      "snapshot_catalog_invalid": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.snapshot.catalog.invalid'),
      "snapshot_selection_ambiguous": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.snapshot.selection.ambiguous'),
      "backup_changed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.changed'),
      "backup_unread": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.unread'),
      "backup_running": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.running'),
      "backup_not_confirmed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.not.confirmed'),
      "backup_operation_failed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.operation.failed'),
      "backup_unavailable": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.unavailable'),
      "invalid_key": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.invalid.key'),
      "invalid_config_value": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.invalid.config.value'),
      "invalid_operation_for_state": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.invalid.operation.for.state'),
      "invalid_request_value": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.invalid.request.value'),
      "repository_unsupported": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.repository.unsupported'),
      "repo_missing": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.repo.missing'),
      "auth_failed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.auth.failed'),
      "locked": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.locked'),
      "timeout": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.timeout'),
      "failed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.failed'),
      "incomplete": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.incomplete'),
      "body_rebuild_failed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.body.rebuild.failed'),
      "integrity_failed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.integrity.failed'),
      "integrity_unverified": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.integrity.unverified'),
      "missing_required_field": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.missing.required.field'),
      "recovery_key_mismatch": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.recovery.key.mismatch'),
      "expired": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.expired'),
      "restore_prepare_expired": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.restore.prepare.expired'),
      "malformed": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.malformed'),
      "network_error": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.network.error'),
      "portal_error": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.portal.error'),
      "broker_unreachable": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.broker.unreachable'),
      "broker_error": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.broker.error'),
      "hosted_entitlement_inactive": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.hosted.entitlement.inactive'),
      "backup_only_held": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.only.held'),
      "destination_unsupported": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.destination.unsupported'),
      "teardown_tool_unavailable": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.teardown.tool.unavailable'),
      "teardown_not_started": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.teardown.not.started'),
      "teardown_partial": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.teardown.partial'),
      "storage_unreached": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.storage.unreached'),
      "backup_only_unplaced": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.backup.only.unplaced'),
      "offload_record_unavailable": window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.offload.record.unavailable')
    },
    "action_labels": {
      "finish_cleanup": window.JournalI18n.render('journal.window.backup.copy.action.labels.finish.cleanup'),
      "finishing_cleanup": window.JournalI18n.render('journal.window.backup.copy.action.labels.finishing.cleanup'),
      "cleanup_waiting": window.JournalI18n.render('journal.window.backup.copy.action.labels.cleanup.waiting'),
      "cleanup_blocked": window.JournalI18n.render('journal.window.backup.copy.action.labels.cleanup.blocked'),
      "finish_task": window.JournalI18n.render('journal.window.backup.copy.action.labels.finish.task'),
      "finishing_task": window.JournalI18n.render('journal.window.backup.copy.action.labels.finishing.task'),
      "cleanup_checking": window.JournalI18n.render('journal.window.backup.copy.action.labels.cleanup.checking'),
      "cleanup_contended": window.JournalI18n.render('journal.window.backup.copy.action.labels.cleanup.contended'),
      "check_cleanup": window.JournalI18n.render('journal.window.backup.copy.action.labels.check.cleanup'),
      "start": window.JournalI18n.render('journal.window.backup.copy.action.labels.start'),
      "understand": window.JournalI18n.render('journal.window.backup.copy.action.labels.understand'),
      "save_destination": window.JournalI18n.render('journal.window.backup.copy.action.labels.save.destination'),
      "change_destination": window.JournalI18n.render('journal.window.backup.copy.action.labels.change.destination'),
      "pause": window.JournalI18n.render('journal.window.backup.copy.action.labels.pause'),
      "resume": window.JournalI18n.render('journal.window.backup.copy.action.labels.resume'),
      "enable": window.JournalI18n.render('journal.window.backup.copy.action.labels.enable'),
      "confirm_key": window.JournalI18n.render('journal.window.backup.copy.action.labels.confirm.key'),
      "confirm_rotated_key": window.JournalI18n.render('journal.window.backup.copy.action.labels.confirm.rotated.key'),
      "backup_now": window.JournalI18n.render('journal.window.backup.copy.action.labels.backup.now'),
      "view_key": window.JournalI18n.render('journal.window.backup.copy.action.labels.view.key'),
      "rotate_key": window.JournalI18n.render('journal.window.backup.copy.action.labels.rotate.key'),
      "teardown": window.JournalI18n.render('journal.window.backup.copy.action.labels.teardown'),
      "save_retention": window.JournalI18n.render('journal.window.backup.copy.action.labels.save.retention'),
      "try_again": window.JournalI18n.render('journal.window.backup.copy.action.labels.try.again'),
      "cancel": window.JournalI18n.render('journal.window.backup.copy.action.labels.cancel')
    },
    "error_intro": window.JournalI18n.render('journal.window.backup.copy.error.intro')
  };
  const copy = BACKUP_COPY;

  function backupCount(name, value, display = String(value)) {
    return [[name + '_quantity', window.JournalI18n.cardinalQuantity(value)], [name, display]];
  }
  // Sizes count in thousands, the way drives are sold and exports are measured.
  const BYTES_PER_GB = 1000000000;
  const BYTES_PER_MB = 1000000;
  const MAX_OFFLOAD_DAY_ROWS = 21;
  let state = {};
  let backupStatusCurrent = false;
  // What the last status read came back with, 0 when nothing answered.
  let backupStatusCame = 0;
  let offloadState = { status: 'loading', payload: null };
  const preparationPath = '/api/journal/maintenance/backup:offload';
  let preparation = { loaded: false, request: null, busy: false, error: null };
  let preparationRead = null;
  let currentRecoveryDisplay = '';
  let offloadDaysExpanded = false;
  let displayedRestoreOperation = null;
  let displayedRestoreReport = null;
  let stopPoll = null;
  let stopDoubtPoll = null;
  // The last status read while a recovery key is on the page.
  let keyStatus = null;
  // The key a lock took off the page, only to see whether it is still the one.
  let keyBefore = '';
  // An operation was seen running, and its end hasn't been.
  let watching = false;
  // The key change that is running, or ran last, was asked for here.
  let rotatedHere = false;
  let leftAsked = null;
  let statusRead = null;
  let statusDrawn = 0;
  let readAtRest = null;
  let changesOut = 0;
  // The page is back in use, and its read waits for a change that is out.
  let returnOwed = false;
  let statusReadAgain = false;
  let offloadRead = null;
  let offloadReadAgain = false;
  // A media run ended while the page was out of use.
  let offloadOwed = false;
  let initialStatusShown = false;
  // Whether the status now on the page says a backup is running.
  let backupRunDrawn = false;
  let initialLoadFailed = false;
  let disposed = false;
  const realtimeCleanup = [];
  let cleanupRequestRunning = false;
  const cleanupEligibility = new WeakMap();
  const cleanupMutationActions = new Set([
    'understand', 'enable-backup', 'enable-hosted', 'reconnect-hosted', 'backup-now', 'rotate-key', 'rotate-key-confirm',
    'teardown-confirm', 'teardown-restore-first',
    'offload-enable', 'offload-save', 'offload-disable', 'offload-restore-day',
    'offload-prepare',
    'pause', 'resume', 'destination-edit', 'switch-confirm', 'switch-restore-first', 'existing-confirm',
  ]);
  let destinationEditing = false;
  // Tells one edit from the next.
  let destinationEdits = 0;
  // What the server last saved from the first set-up's form, as it was sent.
  let destinationSaved = null;
  // What is on its way to the server from that form. The check can take minutes.
  let destinationSent = null;
  // The storage an owner is being asked about, kept from when it was asked: the
  // form and the saved destination can both change while the question is open.
  let existingBackup = null;
  const root = document.querySelector('[data-backup-root]');
  if (!root) return;

  function logMissingCopy(path) {
    const error = new Error(`missing backup copy path: ${path}`);
    if (window.logError) {
      window.logError(error, { context: 'backup copy render', path });
    } else if (window.console && window.console.error) {
      window.console.error(error);
    }
  }

  function copyValue(source, path) {
    let cursor = source;
    for (const part of path.split('.')) {
      if (cursor == null || typeof cursor !== 'object' || !(part in cursor)) {
        logMissingCopy(path);
        return undefined;
      }
      cursor = cursor[part];
    }
    if (cursor === undefined) logMissingCopy(path);
    return cursor;
  }

  function applyTextCopy(target, selector, attr, setter, source) {
    for (const element of target.querySelectorAll(selector)) {
      const path = element.getAttribute(attr);
      const value = path ? copyValue(source, path) : undefined;
      if (value !== undefined) setter(element, String(value));
    }
  }

  function applyCopy(target, source) {
    applyTextCopy(target, '[data-copy]', 'data-copy', (element, value) => {
      element.textContent = value;
    }, source);
    applyTextCopy(target, '[data-copy-href]', 'data-copy-href', (element, value) => {
      if (window.solstoneOutside?.setPortalHref) {
        window.solstoneOutside.setPortalHref(element, value);
      } else {
        element.setAttribute('href', value);
      }
    }, source);
    applyTextCopy(target, '[data-copy-aria-label]', 'data-copy-aria-label', (element, value) => {
      element.setAttribute('aria-label', value);
    }, source);
  }

  function renderIntroBullets(target, source) {
    const list = target.querySelector('[data-copy-list="intro.bullets"]');
    if (!list) return;
    const bullets = copyValue(source, 'intro.bullets');
    list.replaceChildren();
    if (!Array.isArray(bullets)) {
      logMissingCopy('intro.bullets');
      return;
    }
    for (const bullet of bullets) {
      const item = document.createElement('li');
      item.textContent = String(bullet);
      list.append(item);
    }
  }

  function renderRetentionGrid(target, source) {
    const grid = target.querySelector('[data-retention-grid]');
    if (!grid) return;
    const labels = copyValue(source, 'management.retention_labels');
    grid.replaceChildren();
    if (!labels || typeof labels !== 'object' || Array.isArray(labels)) {
      logMissingCopy('management.retention_labels');
      return;
    }
    for (const [key, labelText] of Object.entries(labels)) {
      const label = document.createElement('label');
      const text = document.createElement('span');
      text.textContent = String(labelText);
      const input = document.createElement('input');
      input.setAttribute('name', key);
      input.setAttribute('data-retention-field', key);
      input.setAttribute('type', 'number');
      input.setAttribute('min', '0');
      input.setAttribute('step', '1');
      label.append(text, input);
      grid.append(label);
    }
  }

  const phaseLabels = copy.phase_labels || {};
  const actionLabels = copy.action_labels || {};
  const destinationLabels = (copy.destination && copy.destination.reason_labels) || {};
  const operationLabels = copy.operation_reason_labels || {};
  const managementCopy = copy.management || {};
  const statusLabels = managementCopy.status_labels || {};
  const hostedCopy = copy.hosted || {};
  const offloadCopy = copy.offload || {};
  const editCopy = (copy.destination && copy.destination.edit) || {};
  const existingCopy = (copy.destination && copy.destination.existing) || {};
  const inUseCopy = (copy.destination && copy.destination.in_use) || {};
  const fieldLabels = (copy.destination && copy.destination.field_labels) || {};
  const offloadLabels = offloadCopy.labels || {};
  const offloadMessages = offloadCopy.messages || {};
  const offloadStallLabels = offloadCopy.stall_reason_labels || {};
  const offloadRestoreLabels = offloadCopy.restore_reason_labels || {};
  const offloadRouteErrorReasons = new Set([
    'invalid_config_value',
    'backup_not_confirmed',
    'invalid_operation_for_state',
    'backup_busy',
  ]);
  const BackupStatus = window.BackupStatus;

  function panel(name) {
    return root.querySelector(`[data-backup-panel="${name}"]`);
  }

  let teardownIsHosted = false;
  let hostedBackupDeleted = false;

  function showPanel(name) {
    if (name !== 'display') dropShownKey();
    // A turn-on that is refused comes back to the form from the management panel.
    if (name !== 'destination' && name !== 'management') dropAccepted();
    for (const item of root.querySelectorAll('[data-backup-panel]')) {
      item.hidden = item.getAttribute('data-backup-panel') !== name;
    }
    if (name === 'confirm') {
      const submitBtn = root.querySelector('[data-confirm-submit]');
      if (submitBtn) {
        const on = state.enabled || state.mode === 'operated';
        // With nowhere to back up to yet, it confirms the key and turns nothing on.
        submitBtn.textContent = on ? actionLabels.confirm_rotated_key
          : state.destination?.credentials_set ? actionLabels.enable : actionLabels.confirm_key;
      }
    }
    if (name === 'intro') {
      setElementHidden('[data-teardown-done-banner]', !hostedBackupDeleted);
    }
    drawArchiveKey();
  }

  // The archive keeps whole copies on a drive, and the same key opens them. It
  // is asked only where the shell lists it, and nothing here changes without it.
  let archive = null;
  let archiveRead = null;
  // It couldn't be read, which isn't the same as none. Said for as long as
  // nothing is known, and asked again until it is.
  let archiveUnread = false;
  let stopArchiveReads = null;
  const KEY_PANELS = ['intro', 'destination'];
  const archiveWords = (id, args) => window.JournalI18n.render(id, args);

  async function readArchive() {
    const shell = await window.solShellReady;
    if (!workspaceCurrent() || !shell?.app_names?.includes('archive')) return;
    const read = archiveRead ||= archiveNow().then((now) => ({ now }), (error) => ({ failed: error?.status !== 404 }));
    const { now, failed = false } = await read;
    // Everyone who waited for it gets here. The first one draws.
    if (!workspaceCurrent() || archiveRead !== read) return;
    archiveRead = null;
    archiveUnread = failed;
    if (now) {
      const keep = now.keep_key || [];
      const ahead = now.newer_key || [];
      // One that was turned off counts too: it can have bundles, and its key.
      const all = [now.drives, now.was && [now.was], now.unused, ahead, ...keep.map(({ places }) => places)].flatMap((drives) => drives || []);
      archive = { drives: all.filter((drive, at) => all.findIndex((one) => idOf(one) === idOf(drive)) === at), keep, ahead };
    }
    drawArchiveKey();
    followArchive();
  }

  // It's read again while the question is open, so a drive that gets plugged in
  // is seen, while nothing is known, and while a drive here is to get the key.
  function followArchive() {
    const isOn = (drive) => !drive.state && drive.opens !== true;
    const asked = root.querySelector('[data-rotate-gate]')?.hidden === false;
    const waits = root.querySelector('[data-archive-key]')?.hidden === false && archive?.keep.some(({ places }) => (places || []).some(isOn));
    if (asked || archiveUnread || waits) stopArchiveReads ||= window.AppServices.visibleInterval(readArchive, 3000);
    else { stopArchiveReads?.(); stopArchiveReads = null; }
  }

  // What was read, or only asked, before the key changed is no answer to what's
  // true after it, so nothing is said from it anymore.
  function readArchiveAnew() {
    archive = null;
    archiveRead = null;
    return readArchive();
  }

  // Which drives there are, and which key each of them knows.
  async function archiveNow() {
    const now = await ctx.read('/app/archive/api/now', { fresh: true });
    if (!now || now.archive !== 'on') return now;
    return { ...now, drives: (await ctx.read('/app/archive/api/places', { fresh: true }))?.places };
  }

  // The day of an instant where the owner is. Always a date, and never "today"
  // or only a weekday: which key it was has to be clear much later, too.
  const dayOf = (at) => {
    const { year, month, day } = window.JournalClock.parts(at);
    const two = (value) => String(value).padStart(2, '0');
    return window.JournalI18n.dateInSentence(window.JournalFormat.dayFull(`${year}${two(month)}${two(day)}`));
  };

  const driveName = (drive) => ['place', drive.name || archiveWords('journal.window.archive.setup.nameless')];
  const idOf = (drive) => drive.id || drive.place;
  // The same sentence as in the archive, for each drive that only knows an
  // earlier key, and for one that has a newer key than this journal.
  const newerKeys = () => archive.ahead.map((drive) => archiveWords('journal.window.archive.old.newer', [driveName(drive)]));
  const olderKeys = (id) => [...new Set(archive.keep.flatMap(({ before, places }) => (places || []).filter((drive) => !id || idOf(drive) === id)
    .map((drive) => (drive.opens === true ? archiveWords('journal.window.archive.old.part', [driveName(drive)]) : before ? archiveWords('journal.window.archive.why.key.earlier', [driveName(drive), ['day', dayOf(before)]]) : archiveWords('journal.window.archive.why.key.earlier.some', [driveName(drive)])))))];

  // What replacing the key means for each drive. One that's there gets the new
  // key by itself. Any other knows only the key of now until it's used again.
  function archiveDrives() {
    return [...newerKeys(), ...archive.drives.filter((drive) => !archive.ahead.some((one) => one.place === idOf(drive))).flatMap((drive) => {
      const behind = olderKeys(idOf(drive));
      // Something left over can need an old one where the key of now opens the rest.
      const opens = archive.keep.every(({ places }) => (places || []).every((one) => idOf(one) !== idOf(drive) || one.opens === true));
      // To keep every key comes last, so nothing after it sounds like an end to that.
      return [...(opens ? [archiveWords(drive.there === true && !drive.state ? 'journal.window.archive.change.here' : 'journal.window.archive.change.away', [driveName(drive)])] : []), ...behind];
    })];
  }

  function paragraphs(lines, name) {
    return lines.map((words) => {
      const line = document.createElement('p');
      line.className = name;
      line.textContent = words;
      return line;
    });
  }

  function drawArchiveKey() {
    const section = root.querySelector('[data-archive-key]');
    const change = root.querySelector('.backup-rotate-key');
    if (!section || !change) return;
    const unread = archiveUnread && !archive;
    const has = unread || Boolean(archive?.drives.length);
    const shown = shownPanel()?.getAttribute('data-backup-panel');
    const own = has && !managedMode() && state.recovery_key_set === true && KEY_PANELS.includes(shown);
    section.hidden = !own;
    // What's in storage is only about a backup.
    setElementHidden('[data-rotate-leak]', own);
    // There is one place to change the key. Without a backup it stands here.
    if (own && change.parentElement !== section) section.append(change);
    else if (managedMode() && change.parentElement === section) root.querySelector('[data-key-waiting]').insertAdjacentElement('afterend', change);
    const words = (selector, text) => { const element = root.querySelector(selector); if (element) element.textContent = text; };
    const drives = root.querySelector('[data-rotate-archive]');
    const copies = root.querySelector('[data-rotate-copies]');
    copies.hidden = !has;
    for (const line of ['rotate_key_caption', 'rotate_confirm_body']) words(`[data-copy="management.${line}"]`, copy.management[line]);
    if (!has) {
      // The question goes with the section it's open in.
      if (change.parentElement === section) resetRotateGate();
      drives.hidden = true;
      return;
    }
    copies.textContent = archiveWords('journal.window.archive.change.copies');
    if (own) {
      words('[data-archive-key-go]', archiveWords('journal.window.archive.setup.done.go'));
      words('[data-archive-key-title]', archiveWords('journal.window.archive.change.title'));
      words('[data-archive-key-why]', state.recovery_key_confirmed === false ? archiveWords('journal.window.archive.change.unconfirmed') : unread ? '' : archiveWords('journal.window.archive.change.only'));
      root.querySelector('[data-archive-key-older]').replaceChildren(...paragraphs(unread ? [archiveWords('journal.window.archive.change.unread')] : [...newerKeys(), ...olderKeys()], 'backup-note'));
      words('[data-copy="management.rotate_key_caption"]', `${archiveWords('journal.window.archive.change.caption')} ${archiveWords('journal.window.archive.change.copies')}`);
      words('[data-copy="management.rotate_confirm_body"]', archiveWords('journal.window.archive.change.body'));
    }
    const said = unread ? [archiveWords('journal.window.archive.change.unread')] : archiveDrives();
    drives.hidden = false;
    // It is read out, so it's drawn again only when it says something else.
    if (drives.getAttribute('data-said') === JSON.stringify(said)) return;
    drives.setAttribute('data-said', JSON.stringify(said));
    drives.replaceChildren(...paragraphs(said, 'backup-warning'));
  }

  // Decided once, from the turn-off's own result: what runs after it replaces
  // that result, and a backup another copy took over wasn't deleted.
  function showTeardownEnd(operation) {
    resetTeardownGate();
    if (showTeardownQuestion(operation)) return;
    hostedBackupDeleted = teardownIsHosted && operation.phase === 'done'
      && operation.report?.remote?.phase !== 'binding_superseded';
    if (!managedMode()) showPanel('intro');
  }

  function setText(selector, value) {
    const element = root.querySelector(selector);
    if (element) element.textContent = value || '';
  }

  function setElementHidden(selector, hidden) {
    const element = root.querySelector(selector);
    if (element) element.hidden = hidden;
  }

  function setTextWithTitle(selector, display) {
    const element = root.querySelector(selector);
    if (!element) return;
    element.textContent = (display && display.text) || '';
    const title = display && display.title;
    if (title) {
      element.title = title;
    } else {
      element.removeAttribute('title');
    }
  }

  function operationActive(operation) {
    return BackupStatus.operationActive(operation);
  }

  function cleanupRequired() {
    return BackupStatus.cleanupRequired(state);
  }

  function conflictsWithCleanup(button) {
    if (cleanupMutationActions.has(button.getAttribute('data-action'))) return true;
    return button.getAttribute('type') === 'submit'
      && Boolean(button.closest('[data-confirm-form], [data-destination-form], [data-retention-form]'));
  }

  function setButtonDisabled(button, disabled) {
    if (cleanupRequired() && conflictsWithCleanup(button)) {
      cleanupEligibility.set(button, Boolean(disabled));
      button.disabled = true;
    } else {
      cleanupEligibility.delete(button);
      button.disabled = Boolean(disabled);
    }
  }

  function applyCleanupFence() {
    const pending = cleanupRequired();
    for (const button of root.querySelectorAll('button')) {
      if (!conflictsWithCleanup(button)) continue;
      if (pending) {
        if (!cleanupEligibility.has(button)) cleanupEligibility.set(button, button.disabled);
        button.disabled = true;
      } else if (cleanupEligibility.has(button)) {
        button.disabled = cleanupEligibility.get(button);
        cleanupEligibility.delete(button);
      }
    }
  }

  function shouldPoll() {
    return operationActive(state.operation) || cleanupRequired();
  }

  function managedMode() {
    return BackupStatus.managedMode(state);
  }

  function labelForPhase(phase) {
    return phaseLabels[phase] || (phase ? window.JournalI18n.render('journal.window.stats.day.state.unknown') : '');
  }

  // The page's own words for a code, then the ones its status has for it.
  function knownReasonLabel(reason, restoring = false) {
    if (!reason) return '';
    // Only a restore asks for a key. Anything else used the one the journal keeps.
    if (reason === 'auth_failed' && !restoring) {
      return [BackupStatus.errorReasons.auth_failed,
        window.JournalI18n.render('journal.window.backup.status.step.key.is.kept')].join(' ');
    }
    const known = [operationLabels, destinationLabels, BackupStatus.errorReasons]
      .find(labels => Object.prototype.hasOwnProperty.call(labels, reason) && labels[reason]);
    return known ? known[reason] : '';
  }

  // The words are the whole cause here, and the step is in them. Everything else
  // gets a way to help, and the error itself.
  const plainReasons = new Set(['missing_required_field', 'invalid_config_value', 'invalid_request_value',
    'invalid_operation_for_state', 'repository_unsupported', 'recovery_key_mismatch', 'invalid_key', 'cancelled',
    'expired', 'restore_prepare_expired', 'backup_not_confirmed', 'backup_paused', 'backup_busy', 'backup_running',
    'journal_busy', 'backup_only_held', 'hosted_entitlement_inactive', 'existing_backup', 'destination_unchanged',
    'destination_changed', 'repository_key_refused', 'setup_cut_short']);

  const refusals = new WeakMap();

  // What a request that never answered, or an answer that can't be read, left.
  function unread({ payload, reasonCode, serverMessage, message }) {
    return { reason_code: payload?.reason_code || reasonCode, error_text: payload?.error_text || serverMessage || message };
  }

  // Under the line that says what went wrong, and gone with it. `heading` is for a
  // line whose text changes by itself, as one with a relative time does.
  function drawRefusal(line, error, heading = line.textContent) {
    const failed = error?.unsettled ? error.failed : error instanceof Error ? unread(error) : error;
    const code = failed?.reason_code;
    const plain = !failed || failed.dropped || failed.plain || plainReasons.has(code);
    const found = plain ? null : { code, message: failed.error_text };
    const says = JSON.stringify([found, heading]);
    const drawn = refusals.get(line);
    // The page reads its status every few seconds. A new drawing would close the
    // details and drop any selected text.
    if (drawn?.says === says) return;
    drawn?.block.remove();
    refusals.delete(line);
    if (!found) return;
    const block = document.createElement('div');
    block.className = 'backup-way-out';
    block.setAttribute('data-refusal', '');
    block.append(BackupStatus.helpAction(found, heading), BackupStatus.errorDetails([found]));
    line.insertAdjacentElement('afterend', block);
    refusals.set(line, { block, says });
  }

  // Which key the owner needs. The settings answer first: the change may have been
  // finished in the terminal since. "keep the one you saved" needs both the try
  // itself to say it left the key alone, and an owner who has confirmed that key.
  function keysLeft(reason, left) {
    // One that's left behind isn't finished by replacing the key again.
    if (state.recovery_key_revocation_unresolved === true) return leftBehind() === null ? 'changing' : null;
    if (reason === 'recovery_key_refused' || typeof state.recovery_key_confirmed !== 'boolean') return null;
    if (!state.recovery_key_confirmed) return 'replaced';
    return left === 'recovery_key_unchanged' ? 'unchanged' : null;
  }

  function rotationWords(reason, left) {
    if (reason === 'backup_setup_changed' && leftBehind() !== null) return rotateWords('failed.left');
    const own = ['journal_busy', 'pds_recovery_bound', 'backup_setup_changed'].includes(reason);
    const theirs = state.mode === 'operated' && hostedStorageReasons.has(reason);
    const why = reason === 'failed' || theirs ? '' : knownReasonLabel(reason);
    const keys = own ? null : keysLeft(reason, left);
    // Without a backup there's nothing for the new key to restore.
    const alone = keys === 'replaced' && !managedMode();
    return [why, keys && (alone ? archiveWords('journal.window.archive.change.failed') : window.JournalI18n.render(`journal.window.backup.copy.management.rotate.failed.${keys}`))]
      .filter(Boolean).join(' ') || copy.error_intro || '';
  }

  // The owner has no credentials or bucket to check for storage that isn't theirs.
  const hostedStorageReasons = new Set(['credentials_refused', 'access', 'bucket_not_found']);

  function operationWords({ kind, reason_code: reason, detail }) {
    if (kind === 'offload_restore') return offloadRestoreReasonLabel(reason);
    if (kind === 'rotate') return rotationWords(reason, detail);
    if (reason === 'backup_setup_changed' && kind === 'enable') return rotateWords('left.refused.enable');
    if (reason === 'backup_setup_changed' && kind === 'enable_hosted') return rotateWords('left.refused.hosted');
    // It stays held until the journal restarts, so trying again now can't work.
    if (kind === 'teardown' && reason === 'unknown') {
      return window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.teardown.unknown');
    }
    const restoring = kind.startsWith('restore');
    // Moving media ends with this code too, and nothing was restored there.
    if (restoring && reason === 'configuration_unconfirmed') {
      return window.JournalI18n.render('journal.window.backup.copy.operation.reason.labels.restored.unconfirmed');
    }
    if (kind.endsWith('_hosted') && hostedStorageReasons.has(reason)) return copy.error_intro || '';
    // Turning on is refused by the destination, which may be what rejected the credentials.
    return (kind === 'enable' && destinationLabels[reason]) || reasonLabel(reason, restoring);
  }

  function reasonLabel(reason, restoring = false) {
    return knownReasonLabel(reason, restoring) || copy.error_intro || '';
  }

  function backupErrorReasonLine(errorReason) {
    const labels = window.BackupStatus.errorReasons;
    if (errorReason === null || errorReason === undefined) {
      return labels._missing || null;
    }
    return Object.prototype.hasOwnProperty.call(labels, errorReason) ? labels[errorReason] : (labels._missing || null);
  }

  function offloadActionError(err) {
    const reason = err && err.reason_code;
    if (err?.unsettled) return err.error;
    if (reason === 'invalid_config_value') {
      return offloadCopy.invalid_limits || '';
    }
    if (offloadRouteErrorReasons.has(reason) && operationLabels[reason]) {
      return operationLabels[reason];
    }
    return offloadCopy.action_error || '';
  }

  function maybeOpenPortal(payload) {
    const operation = payload && payload.operation;
    if (operation && operation.portal_url) {
      window.solstoneOutside.openDelayed(operation.portal_url);
    }
  }

  function renderHostedLocation() {
    const hosted = state.hosted || {};
    setElementHidden('[data-hosted-reconnect]', !state.offer_hosted_reconnect);
    // What keeps someone out depends on whose storage it is. An unfinished change
    // comes first: replacing the key again only finishes that one, and the steps
    // for hosted storage need a whole new change after them.
    const unfinished = state.recovery_key_revocation_unresolved === true;
    setElementHidden('[data-rotate-unfinished]', !unfinished);
    setElementHidden('[data-rotate-wait]', !unfinished);
    setElementHidden('[data-rotate-own]', state.mode === 'operated' || unfinished);
    setElementHidden('[data-rotate-hosted]', state.mode !== 'operated' || unfinished);
    const section = root.querySelector('[data-hosted-location-section]');
    if (!section) return;
    const operated = state.mode === 'operated' && hosted.bound;
    section.hidden = !operated;
    const detail = root.querySelector('[data-hosted-location-detail]');
    if (!operated) {
      if (detail) detail.hidden = true;
      return;
    }
    setText('[data-hosted-location]', hostedCopy.location_label || '');
    // The heading asks where the backup lives, so the exact storage location is
    // available (G3-214) — as an exact id, it lives inside the disclosure.
    const bucket = typeof hosted.bucket === 'string' ? hosted.bucket.trim() : '';
    const prefix = typeof hosted.prefix === 'string' ? hosted.prefix.trim() : '';
    const exact = [bucket, prefix].filter(Boolean).join('/');
    setText('[data-hosted-location-exact]', exact);
    if (detail) detail.hidden = !exact;
  }

  // A pause is the owner's choice. It keeps every setting and stops only the
  // work that reaches the destination; the server enforces the same flag.
  function backupPaused() {
    return state.enabled === true && Number.isInteger(state.paused_at);
  }

  function renderPaused() {
    const paused = backupPaused();
    setElementHidden('[data-paused-section]', !paused);
    setElementHidden('[data-paused-hosted-note]', !(paused && state.mode === 'operated'));
    setElementHidden('[data-pause-section]', paused || state.enabled !== true);
    setElementHidden('[data-action="backup-now"]', paused);
  }

  // Removing erased things from the backups: while it runs it holds the
  // backup's lock, so the page says a backup waits; while backup is paused,
  // the paused panel says what waits. Read from the trash's own answer.
  const BACKUP_ERASE_COPY = {
    note: window.JournalI18n.render('journal.window.backup.window.explanation.a.backup.waits.until.this.finishes'),
  };
  let backupErase = null;
  let backupEraseReading = false;
  async function readBackupErase() {
    if (backupEraseReading) return;
    backupEraseReading = true;
    try {
      backupErase = await page.read('/app/settings/api/trash/backups');
    } catch (error) {
      if (window.readOutcome(error) !== 'transient') backupErase = null;
    } finally {
      backupEraseReading = false;
    }
    renderBackupErase();
  }
  function renderBackupErase() {
    const C = BACKUP_ERASE_COPY;
    const n = backupErase && Number(backupErase.pending) || 0;
    const banner = root.querySelector('[data-backup-erase-banner]');
    const running = Boolean(backupErase && backupErase.state === 'running' && n > 0);
    if (banner) {
      banner.hidden = !running;
      if (running) {
        setText('[data-backup-erase-phase]', window.JournalI18n.render('journal.window.backup.erasure.running.count', backupCount('things', n)));
        setText('[data-backup-erase-note]', C.note);
      }
    }
    const note = root.querySelector('[data-paused-erase-note]');
    if (note) {
      const show = backupPaused() && n > 0;
      note.hidden = !show;
      if (show) note.textContent = window.JournalI18n.render('journal.window.backup.erasure.paused.count', backupCount('things', n));
    }
  }

  function renderByoLocation() {
    const section = root.querySelector('[data-byo-location-section]');
    if (!section) return;
    const destination = state.destination || {};
    const repository = typeof destination.repository === 'string' ? destination.repository : '';
    const show = state.enabled === true && state.mode === 'byo' && repository !== '';
    section.hidden = !show;
    if (!show) return;
    const backend = destination.backend === 'b2' ? fieldLabels.b2 : fieldLabels.s3;
    setText('[data-byo-location-meta]', window.JournalI18n.render('journal.window.backup.storage.user.backend', [['storage_backend', backend || '']]));
    setText('[data-byo-location-repository]', repository);
  }

  function formatTime(value) {
    if (typeof value !== 'number' || !Number.isFinite(value) || value <= 0) {
      return statusLabels.not_yet || '';
    }
    try {
      if (window.JournalFormat?.relativeTimestamp) {
        return window.JournalFormat.relativeTimestamp(value * 1000);
      }
      if (window.JournalClock?.formatInstant) {
        return window.JournalClock.formatInstant(value * 1000);
      }
      return new Date(value * 1000).toLocaleString(window.JournalI18n.formatLocale);
    } catch (_err) {
      return statusLabels.not_yet || '';
    }
  }

  function validTimestamp(value) {
    return typeof value === 'number' && Number.isFinite(value) && value > 0;
  }

  function timestampRelativeLabel(value, family) {
    const elapsed = Date.now() - value * 1000;
    if (Number.isFinite(elapsed) && elapsed >= 0 && typeof relativeTime === 'function') {
      return relativeTime(elapsed, family);
    }
    return null;
  }

  function timestampDisplay(value) {
    if (!validTimestamp(value)) {
      return { text: statusLabels.not_yet || '', title: '' };
    }
    const title = formatTime(value);
    const text = timestampRelativeLabel(value, 'journal.window.backup.age.elapsed');
    return { text: title && text !== null ? text : title, title };
  }

  function resolveCopyPath(source, path) {
    return path.split('.').reduce((value, key) => value && value[key], source);
  }

  const lastBackupMessages = {
    ok: 'journal.window.backup.age.elapsed',
    error: 'journal.window.backup.age.backup.failed',
  };

  function lastBackupDisplay({ status, time }) {
    if (status == null) return { text: resolveCopyPath(copy, 'status.last_backup.never_run') || '', title: '' };
    const message = Object.hasOwn(lastBackupMessages, status) && lastBackupMessages[status];
    if (!message) return { text: statusLabels.backup_attempt_unknown || '', title: '' };
    if (!validTimestamp(time)) return timestampDisplay(time);
    const title = formatTime(time);
    const text = timestampRelativeLabel(time, message)
      || window.JournalI18n.render(`${message}.clock`, [['recorded_at', title]]);
    return { text, title };
  }

  function ensureBackupStatusNodes() {
    const backup = root.querySelector('[data-last-backup]');
    let reason = document.querySelector('[data-last-backup-reason]');
    if (backup && !reason) {
      reason = document.createElement('p');
      reason.setAttribute('data-last-backup-reason', '');
      reason.hidden = true;
      backup.insertAdjacentElement('afterend', reason);
    }
    const grid = root.querySelector('.backup-management-grid');
    let verification = document.querySelector('[data-last-verification]');
    if (grid && !verification) {
      const section = document.createElement('section');
      const heading = document.createElement('h2');
      verification = document.createElement('p');
      heading.textContent = resolveCopyPath(copy, 'management.status_labels.last_verification') || '';
      verification.setAttribute('data-last-verification', '');
      section.append(heading, verification);
      grid.append(section);
    }
    // G3-314: verification reads one slice of the backup data, and the tile
    // that answers 'when' has to keep the scope of what was read. The scope sits
    // under the age rather than inside it, so the tile keeps its siblings' shape.
    let subset = document.querySelector('[data-last-verification-subset]');
    if (verification && !subset) {
      subset = document.createElement('p');
      subset.setAttribute('data-last-verification-subset', '');
      subset.className = 'backup-status-subset';
      subset.hidden = true;
      verification.insertAdjacentElement('afterend', subset);
    }
    return { backup, reason, verification, subset };
  }

  function formatDay(value) {
    if (typeof value !== 'string' || value.length !== 8) return value || '';
    return `${value.slice(0, 4)}-${value.slice(4, 6)}-${value.slice(6, 8)}`;
  }

  function formatDisplayDay(value) {
    if (typeof value !== 'string' || value.length !== 8) return value || '';
    if (typeof formatDateShort === 'function') {
      const formatted = formatDateShort(value);
      if (formatted && formatted !== value) return formatted;
    }
    return formatDay(value);
  }

  function formatGbInput(bytes) {
    if (typeof bytes !== 'number' || !Number.isFinite(bytes) || bytes <= 0) {
      return '';
    }
    const value = bytes / BYTES_PER_GB;
    return String(Math.round(value * 10) / 10 || value);
  }

  // A saved limit can fall between round numbers. The field shows it rounded,
  // and saving an unchanged field sends the saved bytes back exactly.
  const savedGbFields = new WeakMap();

  function setGbField(field, bytes) {
    const shown = formatGbInput(bytes);
    drawField(field, shown);
    savedGbFields.set(field, { shown, bytes });
  }

  // A field changed since it was drawn keeps what the owner typed.
  const drawnFields = new WeakMap();

  function drawField(field, value) {
    const drawn = drawnFields.get(field);
    drawnFields.set(field, value);
    if (drawn === undefined || field.value === drawn) field.value = value;
    // What is saved isn't the owner's typing, for the page's own question too.
    field.defaultValue = value;
  }

  // The numbers on their way to the journal, by field, as the last press sent them.
  const sentNumbers = new Map();

  // What is typed now, and a way to say it was saved: unless it has changed
  // since, the next draw shows the saved value. `held` is false once the owner
  // has typed something else, which nothing said of this press is about.
  function typedFields(fields) {
    const typed = Array.from(fields).filter(Boolean).map((field) => [field, field.value]);
    return {
      async sending(send) {
        const sent = typed.map(([field, value]) => [field, { value }]);
        for (const [field, number] of sent) sentNumbers.set(field, number);
        try {
          return await send();
        } finally {
          for (const [field, number] of sent) if (sentNumbers.get(field) === number) sentNumbers.delete(field);
        }
      },
      saved() {
        for (const [field, value] of typed) if (field.value === value) drawnFields.delete(field);
      },
      held: () => typed.every(([field, value]) => field.value === value || field.value === drawnFields.get(field)),
    };
  }

  const limitFields = () => ['budget', 'floor'].map((name) => root.querySelector(`[data-offload-${name}-input]`));

  function gbFieldBytes(field) {
    const saved = savedGbFields.get(field);
    return saved && saved.shown && saved.shown === field.value ? saved.bytes : gbToBytes(field.value);
  }

  function applyOffloadSuggestion(field, hintSelector, suggestedBytes) {
    const suggestion = formatGbInput(suggestedBytes);
    // The input carries the owner's answer and nothing else. A placeholder here
    // reads as a set value at a glance (G3-203); the caption below is the only
    // place the suggestion appears.
    field.removeAttribute('placeholder');
    const hint = root.querySelector(hintSelector);
    if (!hint) return;
    hint.textContent = suggestion
      ? window.JournalI18n.render('journal.window.backup.offload.capacity.suggested', [['suggested_size', formatBytes(suggestedBytes)]])
      : '';
    hint.hidden = !hint.textContent;
  }

  function formatBytes(bytes, { sourceEnglish = false } = {}) {
    const render = sourceEnglish ? window.JournalI18n.renderEnglish : window.JournalI18n.render;
    const locale = sourceEnglish ? undefined : window.JournalI18n.formatLocale;
    if (typeof bytes !== 'number' || !Number.isFinite(bytes) || bytes < 0) {
      return render('journal.window.backup.copy.management.status.labels.not.available');
    }
    if (bytes === 0) return render('journal.window.backup.capacity.gb', [['amount', '0']]);
    if (bytes < BYTES_PER_MB) return render('journal.window.backup.copy.offload.labels.under.one.mb');
    const isGb = bytes >= BYTES_PER_GB;
    const value = bytes / (isGb ? BYTES_PER_GB : BYTES_PER_MB);
    const rounded = value >= 10 ? Math.round(value) : Math.round(value * 10) / 10;
    const id = isGb ? 'journal.window.backup.capacity.gb' : 'journal.window.backup.capacity.mb';
    return render(id, [['amount', rounded.toLocaleString(locale)]]);
  }

  function gbToBytes(value) {
    const parsed = Number.parseFloat(value);
    if (!Number.isFinite(parsed) || parsed <= 0) return 0;
    return Math.round(parsed * BYTES_PER_GB);
  }

  function offloadReady() {
    return state.enabled === true && state.recovery_key_confirmed === true;
  }

  function offloadStallReasonLabel(reason) {
    if (!reason) return '';
    return Object.prototype.hasOwnProperty.call(offloadStallLabels, reason)
      ? offloadStallLabels[reason] : offloadCopy.reason_unavailable || '';
  }

  function offloadRestoreReasonLabel(reason) {
    if (!reason) return '';
    const label = Object.prototype.hasOwnProperty.call(offloadRestoreLabels, reason) ? offloadRestoreLabels[reason]
      : knownReasonLabel(reason);
    if (!label) logMissingCopy(`offload.restore_reason_labels.${reason}`);
    return label || offloadRestoreLabels.failed || '';
  }

  // A restore of the whole journal is on the same row, with codes of its own.
  function lastRestoreLabel({ scope, reason }) {
    return scope === 'journal' ? knownReasonLabel(reason, true) || offloadCopy.reason_unavailable || ''
      : offloadRestoreReasonLabel(reason);
  }

  function workingVerificationReasonLabel(reason, result) {
    // An older version saved any failed check as damage.
    if (result.proven === false) return offloadStallReasonLabel('verification_failed');
    if (reason === 'integrity_failed' || reason === 'read_data_mismatch') {
      return offloadCopy.verification_integrity_failed || '';
    }
    const labels = window.BackupStatus.errorReasons;
    return Object.prototype.hasOwnProperty.call(labels, reason)
      ? labels[reason] : offloadCopy.reason_unavailable || '';
  }

  function renderWorkingProof(selector, historySelector, result, reasonLabel) {
    const element = root.querySelector(selector);
    if (!element) return;
    const labels = offloadCopy.result_labels || {};
    const hasResult = Boolean(result && typeof result.status === 'string' && result.status);
    const knownStatus = hasResult && Object.prototype.hasOwnProperty.call(labels, result.status)
      && result.status !== 'unknown';
    const status = hasResult ? (knownStatus ? result.status : 'unknown') : 'missing';
    element.setAttribute('data-result-status', status);
    const display = hasResult ? timestampDisplay(result.time) : { text: statusLabels.not_yet || '', title: '' };
    const reason = hasResult && result.status !== 'ok' && result.reason ? reasonLabel(result.reason, result) : '';
    setTextWithTitle(selector, {
      text: hasResult ? [(result.finished === false ? labels.stalled : labels[status]) || labels.unknown || '', display.text, reason].filter(Boolean).join(' · ') : display.text,
      title: display.title,
    });
    const history = root.querySelector(historySelector);
    if (history) {
      const available = Boolean(result && validTimestamp(result.last_ok_time));
      history.hidden = !available;
      setTextWithTitle(`${historySelector} [data-offload-success-time]`, available
        ? timestampDisplay(result.last_ok_time) : { text: '', title: '' });
    }
  }

  // The words for these are the whole cause, and it passes by itself.
  const OFFLOAD_WAITS = ['backup_failing', 'backup_not_ready', 'locked', 'verification_failed',
    'verification_missing', 'verification_overdue'];

  // Why the last run stopped, under its line, and what to do about it. The time
  // in that line moves on by itself, and a new drawing closes the details, so
  // this is drawn again only when it says something else.
  let drawnOffloadWhy = '';
  function renderOffloadWhy(result, again) {
    const block = root.querySelector('[data-offload-last-run-why]');
    if (!block) return;
    const { time, reason: code, error_text: message } = result || {};
    const stopped = ['stalled', 'error'].includes(result?.status) && !OFFLOAD_WAITS.includes(code);
    const why = stopped ? JSON.stringify([time, code, message, again]) : '';
    if (why === drawnOffloadWhy) return;
    drawnOffloadWhy = why;
    block.hidden = !why;
    if (!why) return block.replaceChildren();
    const step = document.createElement('p');
    step.textContent = window.JournalI18n.render(again
      ? 'journal.window.backup.offload.stopped.step.daily' : 'journal.window.backup.offload.stopped.step.once');
    block.replaceChildren(
      step,
      BackupStatus.helpAction({ code, message }, offloadStallReasonLabel(code)),
      BackupStatus.errorDetails([{ label: code, message }]),
    );
  }

  function formatRestoreResultDisplay(result) {
    if (!result || !result.status) return { text: statusLabels.not_yet || '', title: '' };
    const display = timestampDisplay(result.time);
    const parts = [display.text];
    if (result.files_unreadable > 0) parts.push(restoreEffectText(result), restoreReasonText(result));
    else if (result.status !== 'ok') parts.push(lastRestoreLabel(result));
    return { text: parts.filter(Boolean).join(' · '), title: display.title };
  }

  function unreadableText(name, params) {
    return window.JournalI18n.render(`journal.window.backup.offload.restore.unreadable.${name}`, params);
  }

  // What a bring-back that passed over files says: what stopped it, if anything
  // did, then how many it couldn't read. Older uploads have words of their own.
  const OWN_WORDS = ['legacy_read_failed', 'legacy_verification_failed'];
  function restoreReasonText(result) {
    const count = result.files_unreadable;
    return [
      result.reason !== 'file_unreadable' && offloadRestoreReasonLabel(result.reason),
      !OWN_WORDS.includes(result.reason) && unreadableText('files', backupCount('files', count,
        count.toLocaleString(window.JournalI18n.formatLocale))),
    ].filter(Boolean).join(' ');
  }

  // What to do about a bring-back, by what stopped it. The words for these say
  // what it waits for, or all there is to know.
  const RESTORE_PLAIN = ['repository_mismatch', 'locked', 'nothing_to_restore', 'restore_not_published'];
  // Trying again can't change these, and the backup may hold the only copy.
  const RESTORE_KEEP = ['archive_unbound', 'auth_failed', 'ledger_degraded', 'legacy_read_failed',
    'legacy_review_held', 'legacy_verification_failed', 'missing_file_after_restore', 'repo_missing', 'segment_identity',
    'segment_missing', 'verification_failed'];
  const RESTORE_STEPS = { __proto__: null, backup_not_ready: 'help', rclone_unavailable: 'help', restic_unavailable: 'help',
    destination_admission_failed: 'online', hosted_entitlement_inactive: 'portal', insufficient_free_space: 'space',
    restore_conflict: 'conflict', timeout: 'online' };
  // Steps that don't end in trying again, so they fit also while only a restart
  // lets the journal go. The terminal's own bring-back always lets go.
  const RESTORE_WAITS = ['conflict', 'help', 'keep'];
  function restoreStep({ scope, reason, files_unreadable: count, held }) {
    // Nothing about bringing media back again fits a restore of the whole journal.
    if (scope === 'journal') return window.JournalI18n.render('journal.window.backup.status.step.get.help');
    if (count > 0) return unreadableText('step');
    if (!reason || RESTORE_PLAIN.includes(reason)) return '';
    const fits = RESTORE_KEEP.includes(reason) ? 'keep' : RESTORE_STEPS[reason] || 'again';
    const step = held && !RESTORE_WAITS.includes(fits) ? 'restart' : fits;
    return window.JournalI18n.render(step === 'help' ? 'journal.window.backup.status.step.get.help'
      : `journal.window.backup.offload.restore.step.${step}`);
  }

  // Under the last bring-back that couldn't finish, for as long as it is the last
  // one and the page doesn't show it at the top. The page reads this every few
  // seconds, so it's drawn again only when it has changed: a new drawing closes
  // the details.
  let drawnRestoreWhy = '';
  function renderRestoreWhy(result) {
    const block = root.querySelector('[data-offload-last-restore-why]');
    if (!block) return;
    const { reason: code, error_text: message, files_unreadable: count, status } = result || {};
    const above = state.operation;
    const shown = above?.kind === 'offload_restore' && (above.error_text || '') === (message || '');
    const says = status && status !== 'ok' ? restoreStep(result) : '';
    const why = (message || says) && !shown ? JSON.stringify([result.time, code, count, message]) : '';
    if (why === drawnRestoreWhy) return;
    drawnRestoreWhy = why;
    block.hidden = !why;
    if (!why) return block.replaceChildren();
    const step = document.createElement('p');
    step.textContent = says;
    step.hidden = !step.textContent;
    block.replaceChildren(
      step,
      BackupStatus.helpAction({ code, message },
        count > 0 ? unreadableText('heading') : lastRestoreLabel(result)),
      BackupStatus.errorDetails([{ label: code, message }]),
    );
  }

  function offloadRestoreExpectation(bytes) {
    if (typeof bytes !== 'number' || !Number.isFinite(bytes) || bytes < 0) return '';
    return window.JournalI18n.render('journal.window.backup.offload.restore.capacity.expectation', [['restore_size', formatBytes(bytes)]]);
  }

  // What a restore of the whole journal left for its owner to settle: files it
  // set aside, and files that didn't come back with nothing to say why. Hidden
  // on this device once the owner has seen it, until something about it changes.
  const RESTORED_SEEN_KEY = 'solstone.backup.restored_seen';
  let restoredSeen = null;
  // A link to these files shows them, hidden here or not.
  if (window.location?.hash !== '#restored') {
    try { restoredSeen = window.localStorage?.getItem(RESTORED_SEEN_KEY); } catch (_) {}
  }
  // What was hidden, without the paths in it: they can name a person or a place,
  // and this browser may not be on the journal's computer.
  function digestOf(text) {
    let [one, two] = [0x811c9dc5, 0x9e3779b1];
    for (let at = 0; at < text.length; at += 1) {
      one = Math.imul(one ^ text.charCodeAt(at), 0x01000193);
      two = Math.imul(two ^ text.charCodeAt(at), 0x85ebca6b) ^ (two >>> 15);
    }
    return [one, two].map(half => (half >>> 0).toString(16)).join('-');
  }
  let drawnRestored = '';
  function restoredText(name, count) {
    const counted = count === undefined ? undefined
      : backupCount('files', count, count.toLocaleString(window.JournalI18n.formatLocale));
    // The sentences after the first don't say the number again.
    return window.JournalI18n.render(`journal.window.backup.restored.${name}`,
      name.includes('.') ? counted?.filter(([slot]) => slot === 'files_quantity') : counted);
  }

  function renderRestored() {
    const block = root.querySelector('[data-backup-restored]');
    if (!block) return;
    const { count = 0, files = [] } = state.set_aside || {};
    const untold = state.last_restore?.files_untold;
    const left = count > 0 || untold ? JSON.stringify([count, files, untold]) : '';
    const stored = managedMode();
    const seen = left && digestOf(left);
    const shown = left && seen !== restoredSeen ? `${stored} ${left}` : '';
    if (shown === drawnRestored) return;
    drawnRestored = shown;
    block.hidden = !shown;
    if (!shown) return block.replaceChildren();
    const says = [];
    const found = [];
    if (count > 0) {
      says.push([restoredText('aside', count), stored && restoredText('aside.stored', count), restoredText('aside.step', count)]
        .filter(Boolean).join(' '));
      found.push({ code: 'files_set_aside', message: files.join('\n') });
    }
    if (untold) {
      says.push(untold.files > 0 ? restoredText('untold', untold.files) : restoredText('untold.unknown'));
      found.push({ code: 'files_untold', message: untold.error_text });
    }
    const lines = says.map(text => {
      const line = document.createElement('p');
      line.textContent = text;
      return line;
    });
    const hide = document.createElement('button');
    hide.type = 'button';
    hide.className = 'backup-way-out-help';
    hide.setAttribute('data-restored-hide', '');
    hide.textContent = restoredText('hide');
    hide.addEventListener('click', () => {
      restoredSeen = seen;
      try { window.localStorage?.setItem(RESTORED_SEEN_KEY, seen); } catch (_) {}
      renderRestored();
      root.querySelector('[data-backup-summary]')?.focus?.();
    });
    const actions = document.createElement('div');
    actions.className = 'backup-way-out-actions';
    // Which files stays here: a path can name a person or a place.
    actions.append(BackupStatus.helpAction({
      code: found.map(item => item.code).join(','),
      message: [count > 0 && `set aside: ${count}`, untold && `not back: ${untold.files || 'unknown'}`].filter(Boolean).join('; '),
    }, lines[0].textContent), hide);
    block.replaceChildren(...lines, actions,
      BackupStatus.errorDetails(found.map(item => ({ ...item, label: item.code, code: undefined }))));
  }

  let teardownBlocked = false;
  // What a turn-off stopped to ask. Only the code of what is on screen goes back
  // with a yes, and the journal checks that nothing about it changed.
  let teardownQuestion = null;
  // The question answered with "keep backup". It's asked again only when turning
  // off is tried again, not each time the page opens.
  const KEPT_QUESTION_KEY = 'solstone.backup.kept_question';

  function keptQuestion() {
    try { return window.localStorage?.getItem(KEPT_QUESTION_KEY); } catch (_) { return null; }
  }

  function keepQuestion(code) {
    try {
      if (code) window.localStorage?.setItem(KEPT_QUESTION_KEY, code);
      else window.localStorage?.removeItem(KEPT_QUESTION_KEY);
    } catch (_) {}
  }

  function teardownConfirmPhrase() {
    return managementCopy.teardown_confirm_phrase || '';
  }

  function teardownInputValue() {
    const input = root.querySelector('[data-teardown-input]');
    return input && typeof input.value === 'string' ? input.value : '';
  }

  function teardownConfirmSatisfied() {
    if (teardownBlocked) return false;
    const phrase = teardownConfirmPhrase();
    return phrase !== '' && teardownInputValue() === phrase;
  }

  function updateTeardownConfirmState() {
    const button = root.querySelector('[data-action="teardown-confirm"]');
    if (button) setButtonDisabled(button, !teardownConfirmSatisfied());
  }

  function offloadDayUncertain(day) {
    return Boolean(day && (day.backup_only_complete === false || day.raw_media_complete === false ||
      day.unbound_files > 0 || day.unknown_files > 0 || day.degraded === true));
  }

  function storageNotice(days = offloadState.payload?.days) {
    if (!Array.isArray(days)) return '';
    return ['elsewhere', 'unknown'].map(location => {
      const dates = [...new Set(days.filter(day => day?.recording_storage?.includes(location))
        .map(day => day.day).filter(Boolean))];
      if (!dates.length) return '';
      if (dates.length <= 3) {
        return window.JournalI18n.render('journal.window.backup.offload.storage.' + location, [
          ['dates', dates.map(formatDisplayDay).join(', ')],
        ]);
      }
      return window.JournalI18n.render('journal.window.backup.offload.storage.' + location + '.days', [
        ['days_quantity', window.JournalI18n.cardinalQuantity(dates.length)],
        ['days', dates.length.toLocaleString(window.JournalI18n.formatLocale)],
      ]);
    }).filter(Boolean).join(' ');
  }

  function restoreExpectation(bytes, days) {
    return storageNotice(days) ? window.JournalI18n.render('journal.window.backup.offload.storage.restore')
      : offloadRestoreExpectation(bytes);
  }

  function offloadDayHasBackupOnly(day) {
    return Boolean(
      day &&
        (day.backup_only_bytes > 0 ||
          day.backup_only_segments > 0 ||
          offloadDayUncertain(day)),
    );
  }

  function hasBackupOnly(payload) {
    const backupOnly = payload && payload.backup_only;
    if (backupOnly && typeof backupOnly === 'object' && !Array.isArray(backupOnly)) {
      if (
        backupOnly.total_bytes > 0 ||
        backupOnly.total_segments > 0 ||
        backupOnly.total_days > 0 ||
        backupOnly.degraded === true ||
        backupOnly.complete === false ||
        backupOnly.unbound_files > 0 ||
        backupOnly.unknown_files > 0
      ) {
        return true;
      }
    }
    return Array.isArray(payload && payload.days) && payload.days.some(offloadDayHasBackupOnly);
  }

  function backupOnlyTotalsForTeardown() {
    // Totals from before a missed read stay drawn, but don't speak for now.
    if (offloadState.status !== 'ready' || offloadOwed) return null;
    const payload = offloadState.payload || {};
    const backupOnly = payload.backup_only;
    if (!backupOnly || typeof backupOnly !== 'object' || Array.isArray(backupOnly)) return null;
    if (backupOnly.degraded !== false || backupOnly.complete !== true) return null;
    const days = backupOnly.total_days;
    const bytes = backupOnly.total_bytes;
    if (typeof days !== 'number' || !Number.isFinite(days) || days < 0) return null;
    if (typeof bytes !== 'number' || !Number.isFinite(bytes) || bytes < 0) return null;
    return { days, bytes };
  }

  function teardownQuestionText(id, args) {
    return window.JournalI18n.render('journal.window.backup.teardown.question.' + id, args);
  }

  function teardownQuestionDetails(amount) {
    const text = teardownQuestionText;
    const size = typeof amount.bytes === 'number' ? formatBytes(amount.bytes) : text('size.unknown');
    if (!Array.isArray(amount.uploaded)) return text('details.undated', [['size', size]]);
    // Whole dates: "uploaded on yesterday" doesn't read.
    const [first, last] = amount.uploaded.map(seconds => new Date(seconds * 1000)
      .toLocaleDateString(window.JournalI18n.formatLocale, { dateStyle: 'medium' }));
    return first === last
      ? text('details.day', [['size', size], ['date', first]])
      : text('details.range', [['size', size], ['first', first], ['last', last]]);
  }

  function showTeardownQuestion(operation, moveFocus = true) {
    const question = operation?.kind === 'teardown' && BackupStatus.operationAsks(operation)
      ? operation.report?.refusal : null;
    const box = root.querySelector('[data-teardown-question]');
    if (!box || question?.kind !== 'question') return false;
    teardownQuestion = question;
    const text = teardownQuestionText;
    const amount = (id, name, value) => value.count > 0 && text(id, [
      ...backupCount(name, value.count, value.count.toLocaleString(window.JournalI18n?.formatLocale)),
      ['details', teardownQuestionDetails(value)],
    ]);
    const lead = document.createElement('p');
    lead.id = 'backup-teardown-question-lead';
    const strong = document.createElement('strong');
    strong.textContent = text(question.changed ? 'again' : 'lead');
    lead.append(strong);
    const line = function (words) {
      const paragraph = document.createElement('p');
      paragraph.textContent = words;
      return paragraph;
    };
    box.replaceChildren(lead, ...[
      amount('copies', 'files', question.copies),
      amount('others', 'backups', question.others),
    ].filter(Boolean).map(line));
    if (!question.looked) {
      const why = document.createElement('div');
      why.className = 'backup-way-out';
      why.append(
        BackupStatus.errorDetails([{ label: operation.detail, message: operation.error_text }]),
        BackupStatus.helpAction({ code: operation.detail, message: operation.error_text }, text('unlooked')),
      );
      box.append(line(text('unlooked')), why);
    }
    box.append(line(text('keep')));
    box.hidden = false;
    renderTeardownGate({ days: 0, bytes: 0 });
    // It says the journal stays untouched, right under what may be lost for good.
    setElementHidden('[data-teardown-stakes]', true);
    setElementHidden('[data-teardown-gate]', false);
    setElementHidden('[data-action="teardown-open"]', true);
    if (moveFocus) box.focus?.();
    return true;
  }

  function renderTeardownGate(totals) {
    const stakes = root.querySelector('[data-teardown-stakes]');
    if (!stakes) return;
    if (totals !== null) drawRefusal(stakes, null);
    const gate = root.querySelector('[data-teardown-gate]');
    const confirmField = root.querySelector('[data-teardown-confirm-field]');
    const hosted = state.mode === 'operated';
    const restoreFirst = root.querySelector('[data-action="teardown-restore-first"]');
    const confirmBtn = root.querySelector('[data-action="teardown-confirm"]');
    const blocked = Boolean(totals !== null && (totals.days > 0 || totals.bytes > 0));
    const modeChanged = teardownBlocked !== blocked;
    teardownBlocked = blocked;
    if (modeChanged) showMessage('[data-teardown-status]', '');
    if (gate) {
      if (blocked) gate.setAttribute('data-teardown-mode', 'blocked');
      else gate.removeAttribute('data-teardown-mode');
    }
    if (confirmField) confirmField.hidden = blocked;
    if (confirmBtn) {
      confirmBtn.hidden = blocked;
      confirmBtn.textContent = managementCopy.teardown_confirm_action || actionLabels.teardown || '';
    }
    if (blocked) {
      const input = root.querySelector('[data-teardown-input]');
      if (input) input.value = '';
      if (modeChanged) {
        const active = document.activeElement;
        if (active === input || active === confirmBtn) {
          root.querySelector('[data-action="teardown-cancel"]')?.focus?.();
        }
      }
    }
    updateTeardownConfirmState();
    const locationNote = offloadOwed ? '' : storageNotice();
    if (totals === null) {
      stakes.textContent = hosted
        ? (managementCopy.teardown_gate_hosted_unavailable_lead || managementCopy.teardown_gate_unavailable_lead || '')
        : (managementCopy.teardown_gate_unavailable_lead || '');
      if (locationNote) stakes.textContent += ' ' + locationNote;
      if (restoreFirst) {
        restoreFirst.hidden = false;
        restoreFirst.classList?.remove('primary');
        setButtonDisabled(restoreFirst, false);
      }
      return;
    }
    if (totals.days === 0 && totals.bytes === 0) {
      stakes.textContent = hosted
        ? (managementCopy.teardown_gate_hosted_zero_lead || managementCopy.teardown_gate_zero_lead || '')
        : (managementCopy.teardown_gate_zero_lead || '');
      if (restoreFirst) {
        restoreFirst.hidden = true;
        restoreFirst.classList?.remove('primary');
        setButtonDisabled(restoreFirst, true);
      }
      return;
    }
    const key = hosted
      ? 'journal.window.backup.consent.teardown.hosted.backup.only.days'
      : 'journal.window.backup.consent.teardown.backup.only.days';
    stakes.textContent = locationNote || window.JournalI18n.render(key, [
      ...backupCount('days', totals.days, totals.days.toLocaleString(window.JournalI18n?.formatLocale)),
      ['backup_size', formatBytes(totals.bytes)],
    ]);
    if (restoreFirst) {
      restoreFirst.hidden = false;
      restoreFirst.classList?.add('primary');
      setButtonDisabled(restoreFirst, false);
    }
  }

  const rotateWords = (name, args) => window.JournalI18n.render(`journal.window.backup.copy.management.rotate.${name}`, args);
  const leftBehind = () => (typeof state.recovery_key_left_behind === 'string' ? state.recovery_key_left_behind : null);

  // An earlier key change can have stopped at storage the journal has left. Giving
  // that one up is the owner's choice. The answer belongs to what they read, so it's
  // kept from when the question opened, whatever the status says by then.
  function drawLeftBehind() {
    leftAsked = leftBehind();
    const part = root.querySelector('[data-rotate-left]');
    if (!part) return;
    part.hidden = leftAsked === null;
    const where = state.recovery_key_left_behind_where;
    const at = where === 'operated' ? rotateWords('left.hosted') : where ? rotateWords('left.at', [['where', where]]) : rotateWords('left.earlier');
    part.replaceChildren(...(leftAsked === null ? [] : paragraphs([at, rotateWords('left.body')], 'backup-warning backup-rotate-left')));
  }

  function showRotateGate() {
    const gate = root.querySelector('[data-rotate-gate]');
    drawLeftBehind();
    if (gate) gate.hidden = false;
    readArchive();
    followArchive();
    setElementHidden('[data-action="rotate-key"]', true);
    root.querySelector('[data-action="rotate-key-cancel"]')?.focus?.();
  }

  function resetRotateGate() {
    const gate = root.querySelector('[data-rotate-gate]');
    if (gate) gate.hidden = true;
    followArchive();
    setElementHidden('[data-action="rotate-key"]', false);
  }

  function showTeardownGate() {
    const gate = root.querySelector('[data-teardown-gate]');
    if (gate) gate.hidden = false;
    setElementHidden('[data-action="teardown-open"]', true);
    updateTeardownConfirmState();
    root.querySelector('[data-action="teardown-cancel"]')?.focus?.();
  }

  function disarmTeardownConfirm() {
    const input = root.querySelector('[data-teardown-input]');
    if (input) input.value = '';
    updateTeardownConfirmState();
  }

  function resetTeardownGate() {
    const gate = root.querySelector('[data-teardown-gate]');
    if (gate) {
      gate.hidden = true;
      gate.removeAttribute('data-teardown-mode');
    }
    teardownBlocked = false;
    teardownQuestion = null;
    setElementHidden('[data-teardown-question]', true);
    setElementHidden('[data-teardown-stakes]', false);
    setElementHidden('[data-action="teardown-open"]', false);
    disarmTeardownConfirm();
    showMessage('[data-teardown-status]', '');
  }

  // These metadata totals explain the confirmation. The server owns teardown
  // admission and fresh checks; this page does not grant deletion authority.
  async function openTeardownGate() {
    let missed = null;
    try {
      await refreshOffloadStatus();
      const totals = backupOnlyTotalsForTeardown();
      renderTeardownGate(totals);
    } catch (err) {
      if (window.logError) {
        window.logError(err, { context: 'backup teardown offload status failed' });
      }
      offloadMissed(err);
      renderTeardownGate(null);
      missed = err;
    }
    const stakes = root.querySelector('[data-teardown-stakes]');
    if (stakes) drawRefusal(stakes, missed);
    showTeardownGate();
  }

  function offloadConfigBody() {
    const budgetField = root.querySelector('[data-offload-budget-input]') || {};
    const floorField = root.querySelector('[data-offload-floor-input]') || {};
    return {
      budget_bytes: gbFieldBytes(budgetField),
      floor_bytes: gbFieldBytes(floorField),
    };
  }

  function offloadLimitState() {
    const budgetField = root.querySelector('[data-offload-budget-input]') || {};
    const floorField = root.querySelector('[data-offload-floor-input]') || {};
    const budgetBytes = gbFieldBytes(budgetField);
    const floorBytes = gbFieldBytes(floorField);
    const budgetPositive = budgetBytes > 0;
    const floorPositive = floorBytes > 0;
    return {
      bothPositive: budgetPositive && floorPositive,
      exactlyOnePositive: budgetPositive !== floorPositive,
    };
  }

  function offloadCoverageUncertain(days, payload) {
    return Boolean(
      (payload && payload.raw_media && payload.raw_media.complete === false) ||
      (payload && payload.backup_only && (payload.backup_only.degraded === true ||
        payload.backup_only.complete === false || payload.backup_only.unbound_files > 0 ||
        payload.backup_only.unknown_files > 0)) ||
        (Array.isArray(days) && days.some(offloadDayUncertain)),
    );
  }

  // The rows as last drawn. The same rows stay, and so do their focus and a
  // press under way.
  let drawnDays = null;

  function renderOffloadDays(days) {
    const target = root.querySelector('[data-offload-days]');
    if (!target) return;
    const drawing = JSON.stringify([days || null, offloadDaysExpanded, offloadCoverageUncertain(days, offloadState.payload)]);
    if (drawing === drawnDays) return;
    drawnDays = drawing;
    const template = root.querySelector('[data-offload-day-template]');
    target.replaceChildren();
    const payload = offloadState.payload || {};
    const filtered = Array.isArray(days)
      ? days
          .filter(offloadDayHasBackupOnly)
          .slice()
          .sort((left, right) => String(right.day || '').localeCompare(String(left.day || '')))
      : [];
    if (filtered.length === 0) {
      if (offloadCoverageUncertain(days, payload)) {
        const degraded = document.createElement('p');
        degraded.className = 'backup-warning';
        degraded.textContent = offloadMessages.incomplete || '';
        target.append(degraded);
        return;
      }
      const empty = document.createElement('p');
      empty.className = 'backup-note';
      empty.textContent = offloadMessages.empty_days || '';
      target.append(empty);
      return;
    }
    const visible = offloadDaysExpanded ? filtered : filtered.slice(0, MAX_OFFLOAD_DAY_ROWS);
    for (const day of visible) {
      const clone = template.content.cloneNode(true);
      applyCopy(clone, copy);
      const row = clone.querySelector('.backup-offload-day');
      const details = clone.querySelector('[data-offload-day-detail]');
      const heading = clone.querySelector('strong[data-offload-day-value]');
      const displayDay = formatDisplayDay(day.day);
      if (heading) heading.textContent = displayDay;
      const raw = clone.querySelector('[data-offload-day-raw-bytes]');
      if (raw) raw.textContent = formatBytes(day.raw_media_bytes);
      const rawRow = clone.querySelector('[data-offload-day-raw-row]');
      if (rawRow) rawRow.hidden = day.raw_media_bytes === 0;
      const backupOnly = clone.querySelector('[data-offload-day-backup-only-bytes]');
      if (backupOnly) backupOnly.textContent = formatBytes(day.backup_only_bytes);

      const note = storageNotice([day]);
      if (offloadDayUncertain(day) || note) {
        const degraded = document.createElement('p');
        degraded.className = 'backup-warning';
        degraded.textContent = [offloadDayUncertain(day) && offloadMessages.incomplete, note].filter(Boolean).join(' ');
        if (details) details.append(degraded);
      }

      const button = clone.querySelector('[data-offload-day-restore]');
      if (button) {
        button.setAttribute('data-offload-day-value', day.day || '');
        button.title = restoreExpectation(day.backup_only_bytes, [day]);
        button.setAttribute(
          'aria-label',
          displayDay
            ? window.JournalI18n.render('journal.window.backup.offload.restore.day.accessible.name', [['day', displayDay]])
            : window.JournalI18n.render('journal.window.backup.copy.offload.actions.restore.day'),
        );
        const elsewhere = day.recording_storage?.length === 1 && day.recording_storage[0] === 'elsewhere';
        setButtonDisabled(button, elsewhere || !day.backup_only_segments);
      }
      if (row) target.append(row);
    }
    const remaining = filtered.length - visible.length;
    if (remaining > 0) {
      const button = document.createElement('button');
      button.type = 'button';
      button.setAttribute('data-action', 'offload-show-all-days');
      button.textContent = window.JournalI18n.render('journal.window.backup.offload.days.show.all',
        backupCount('days', filtered.length, filtered.length.toLocaleString(window.JournalI18n.formatLocale)));
      target.append(button);
    }
  }

  function offloadLastCounted() {
    const last = state.media_last_counted;
    return last && [last.counted_at, last.raw_bytes, last.backup_only_bytes].every(Number.isFinite) ? last : null;
  }

  function renderOffload() {
    const section = root.querySelector('[data-offload-section]');
    if (!section) return;
    section.setAttribute('data-offload-state', offloadState.status);

    const ready = offloadReady();
    const loading = offloadState.status === 'loading';
    const unavailable = offloadState.status === 'unavailable';
    const payload = offloadState.payload || {};
    const supported = payload.enable_supported !== false;
    const offload = payload.offload || {};
    const enabled = ready && offload.enabled === true;
    const hasBackupOnlyMedia = hasBackupOnly(payload);
    const showControls = supported && ready && !unavailable && !loading;
    // While the journal is counted again, the last count is shown with its date.
    // It fills these two totals and nothing else: no control reads it.
    const last = loading && ready && offloadLastCounted();
    const showUsage = Boolean(last) || ready && !unavailable && !loading;
    const showProof = ready && !unavailable && !loading && (enabled || hasBackupOnlyMedia);
    const loadingElement = root.querySelector('[data-offload-loading]');
    if (loadingElement) {
      loadingElement.hidden = !loading;
      loadingElement.textContent = last
        ? window.JournalI18n.render('journal.window.backup.offload.counting.again', [['counted_at', formatTime(last.counted_at)]])
        : copy.phase_labels.loading;
    }
    const unavailableElement = root.querySelector('[data-offload-unavailable]');
    if (unavailableElement) {
      unavailableElement.hidden = !unavailable;
      drawRefusal(unavailableElement, unavailable ? offloadState.error : null);
    }
    const unsupportedElement = root.querySelector('[data-offload-unsupported]');
    if (unsupportedElement) unsupportedElement.hidden = supported || unavailable || loading;

    const readiness = root.querySelector('[data-offload-readiness]');
    if (readiness) readiness.hidden = !supported || ready || unavailable || loading;
    const form = root.querySelector('[data-offload-enable-form]');
    const summary = root.querySelector('[data-offload-summary]');
    const proof = root.querySelector('[data-offload-proof]');
    const tiering = root.querySelector('.backup-offload-tiering');
    if (form) form.hidden = !showControls;
    if (summary) summary.hidden = !showUsage;
    if (proof) proof.hidden = !showProof;
    if (tiering) tiering.hidden = !showProof;

    // A suggestion is never shown as if it were the setting: only a configured
    // limit fills the input or captions a tile. The suggestion lives in the hint
    // line alone, and the server still applies it when enable posts no config.
    const suggestedDefaults = payload.suggested_defaults || {};
    const budget = offload.budget_bytes;
    const floor = offload.floor_bytes;
    const budgetField = root.querySelector('[data-offload-budget-input]');
    const floorField = root.querySelector('[data-offload-floor-input]');
    if (budgetField && offloadState.status === 'ready') {
      setGbField(budgetField, budget);
      applyOffloadSuggestion(budgetField, '[data-offload-budget-hint]', suggestedDefaults.budget_bytes);
    }
    if (floorField && offloadState.status === 'ready') {
      setGbField(floorField, floor);
      applyOffloadSuggestion(floorField, '[data-offload-floor-hint]', suggestedDefaults.floor_bytes);
    }
    for (const field of [budgetField, floorField]) {
      if (field) field.disabled = !showControls;
    }

    // Paused: offload runs with backup, so it reads as paused too, and turning
    // it on waits for resume.
    const paused = backupPaused();
    const pausedNote = root.querySelector('[data-offload-paused-note]');
    if (pausedNote) {
      pausedNote.textContent = paused
        ? (enabled ? offloadCopy.paused_note : offloadCopy.paused_enable_note) || '' : '';
      pausedNote.hidden = !paused || (!enabled && !showControls);
    }
    if (form && paused && !enabled) form.hidden = true;

    const stakes = root.querySelector('[data-offload-stakes]');
    if (stakes) {
      stakes.hidden = !showControls || (paused && !enabled);
      stakes.classList.toggle('backup-offload-stakes--warning', showControls && !enabled);
      stakes.classList.toggle('backup-offload-stakes--note', showControls && enabled);
    }
    setElementHidden('[data-offload-on-chip]', !enabled);
    const enableButton = root.querySelector('[data-action="offload-enable"]');
    if (enableButton) {
      enableButton.hidden = !showControls || enabled;
      setButtonDisabled(enableButton, !showControls || enabled);
    }
    const saveButton = root.querySelector('[data-action="offload-save"]');
    if (saveButton) {
      saveButton.hidden = !showControls || !enabled;
      setButtonDisabled(saveButton, !showControls || !enabled);
    }
    const disableButton = root.querySelector('[data-offload-disable]');
    if (disableButton) {
      disableButton.hidden = !enabled;
      setButtonDisabled(disableButton, !enabled);
    }
    setElementHidden('[data-offload-disable-note]', !enabled);

    const rawMedia = payload.raw_media || {};
    const backupOnly = payload.backup_only || {};
    setText('[data-offload-raw-bytes]', formatBytes(last ? last.raw_bytes : rawMedia.complete === true ? rawMedia.total_bytes : null));
    setText('[data-offload-backup-only-bytes]', formatBytes(last ? last.backup_only_bytes : backupOnly.complete === true ? backupOnly.total_bytes : null));
    for (const tile of root.querySelectorAll('[data-offload-device]')) tile.hidden = Boolean(last);
    for (const [name, population] of [['raw', rawMedia], ['backup-only', backupOnly]]) {
      const showKnown = population.complete === false && Number.isFinite(population.known_bytes);
      setElementHidden('[data-offload-' + name + '-known-row]', !showKnown);
      setText('[data-offload-' + name + '-known-bytes]', showKnown ? formatBytes(population.known_bytes) : '');
    }
    const uncertain = offloadCoverageUncertain(payload.days, payload);
    const coverage = [uncertain && offloadMessages.incomplete, storageNotice(payload.days)].filter(Boolean).join(' ');
    setElementHidden('[data-offload-coverage-note]', !coverage);
    setText('[data-offload-coverage-note]', coverage);
    setText('[data-offload-device-free]', formatBytes(payload.device && payload.device.free_bytes));
    setText('[data-offload-device-total]', formatBytes(payload.device && payload.device.total_bytes));
    const budgetValid = typeof budget === 'number' && Number.isFinite(budget) && budget > 0;
    const floorValid = typeof floor === 'number' && Number.isFinite(floor) && floor > 0;
    setElementHidden('[data-offload-budget-row]', !budgetValid);
    setElementHidden('[data-offload-floor-row]', !floorValid);
    setText('[data-offload-budget]', budgetValid ? formatBytes(budget) : '');
    setText('[data-offload-floor]', floorValid ? formatBytes(floor) : '');
    renderWorkingProof(
      '[data-offload-last-run]',
      '[data-offload-run-history]', payload.last_offload, offloadStallReasonLabel,
    );
    renderOffloadWhy(payload.last_offload, enabled && !paused);
    renderWorkingProof('[data-offload-last-verify]', '[data-offload-verify-history]', payload.last_verification, workingVerificationReasonLabel);
    setTextWithTitle('[data-offload-last-restore]', formatRestoreResultDisplay(payload.last_restore));
    renderRestoreWhy(payload.last_restore);

    // Historical summaries do not describe the current owning operation.
    const stallElement = root.querySelector('[data-offload-stall-reason]');
    if (stallElement) {
      stallElement.hidden = true;
      stallElement.textContent = '';
    }

    renderOffloadDays(showProof ? payload.days : []);
    renderPreparation();
    const teardownGate = root.querySelector('[data-teardown-gate]');
    if (teardownGate && !teardownGate.hidden && !teardownQuestion) {
      renderTeardownGate(backupOnlyTotalsForTeardown());
    }
  }

  function preparationRequest(value) {
    if (!value || typeof value !== 'object' || Array.isArray(value)
        || !/^[A-Za-z0-9_-]{1,64}$/.test(value.request_id || '')
        || typeof value.terminal !== 'boolean'
        || value.terminal && !Number.isInteger(value.exit_code)) {
      throw new Error('preparation receipt unavailable');
    }
    return value;
  }

  function renderPreparation() {
    const supported = offloadState.status === 'ready'
      && offloadState.payload?.prepare_supported === true;
    setElementHidden('[data-offload-prepare]', !supported);
    const request = preparation.request;
    const pending = request && !request.terminal;
    const prepare = root.querySelector('[data-action="offload-prepare"]');
    if (prepare) setButtonDisabled(prepare, !supported || !offloadReady()
      || offloadState.payload?.offload?.enabled !== true || backupPaused()
      || operationActive(state.operation)
      || !preparation.loaded || preparation.busy || preparation.error || pending);
    const check = root.querySelector('[data-action="offload-prepare-check"]');
    if (check) check.disabled = preparation.busy;
    const labels = offloadCopy.preparation;
    const message = preparation.busy ? labels.checking
      : preparation.error ? labels.unavailable
      : pending ? labels.pending
      : request ? request.exit_code === 0 ? labels.finished : labels.failed : '';
    setText('[data-offload-prepare-status]', message);
    const line = root.querySelector('[data-offload-prepare-status]');
    if (line && !preparation.busy) drawRefusal(line, preparation.error);
  }

  function refreshPreparation() {
    if (!workspaceCurrent() || offloadState.payload?.prepare_supported !== true) {
      return Promise.resolve();
    }
    if (preparationRead) return preparationRead;
    preparation.busy = true;
    renderPreparation();
    const id = preparation.request?.request_id;
    const path = preparationPath + '/requests' + (id ? '/' + encodeURIComponent(id) : '');
    preparationRead = (async function () {
      try {
        const payload = await page.read(path, { fresh: true });
        const value = id ? preparationRequest(payload)
          : payload?.request === null ? null : preparationRequest(payload?.request);
        if (id && value.request_id !== id) throw new Error('preparation identity changed');
        if (!workspaceCurrent()) return;
        preparation.request = value;
        preparation.loaded = true;
        preparation.error = null;
      } catch (error) {
        if (workspaceCurrent()) preparation.error = error;
      } finally {
        preparationRead = null;
        preparation.busy = false;
        if (workspaceCurrent()) renderPreparation();
      }
    })();
    return preparationRead;
  }

  async function prepareCopies() {
    if (!preparation.loaded || preparation.busy || preparation.error
        || preparation.request && !preparation.request.terminal) return;
    // Retain this identity before dispatch. An uncertain reply only offers a
    // read of this receipt; it never automatically sends another mutation.
    if (typeof window.crypto?.getRandomValues !== 'function') {
      preparation.error = new Error('secure random values unavailable');
      renderPreparation();
      return;
    }
    const bytes = window.crypto.getRandomValues(new Uint8Array(16));
    const id = 'ui-' + Array.from(bytes, (byte) => byte.toString(16).padStart(2, '0')).join('');
    preparation.request = { request_id: id, terminal: false };
    preparation.busy = true;
    renderPreparation();
    try {
      const value = preparationRequest(await postJson(preparationPath, { request_id: id }));
      if (value.request_id !== id) throw new Error('preparation identity changed');
      if (workspaceCurrent()) preparation.request = value;
    } catch (error) {
      if (workspaceCurrent()) preparation.error = error;
    } finally {
      preparation.busy = false;
      if (workspaceCurrent()) renderPreparation();
    }
  }

  function restoreEffectText(value) {
    const validCount = (count) => Number.isSafeInteger(count) && count >= 0;
    const files = validCount(value.files_restored)
      ? value.files_restored.toLocaleString(window.JournalI18n.formatLocale) : statusLabels.not_available || '';
    const size = formatBytes(validCount(value.bytes_restored) ? value.bytes_restored : null);
    return window.JournalI18n.render('journal.window.backup.offload.restore.effects', [
      ...backupCount('files', value.files_restored, files), ['size', size],
    ]);
  }

  function renderRestoreReport(operation) {
    const container = root.querySelector('[data-operation-restore-report]');
    const summary = root.querySelector('[data-operation-restore-summary]');
    const details = root.querySelector('[data-operation-restore-details]');
    const rows = root.querySelector('[data-operation-restore-files]');
    if (!container || !summary || !details || !rows) return;
    const report = operation && operation.kind === 'offload_restore' && operation.report;
    if (!report || typeof report !== 'object' || Array.isArray(report)) {
      container.hidden = true;
      summary.textContent = '';
      rows.replaceChildren();
      details.hidden = true;
      details.removeAttribute('open');
      displayedRestoreOperation = null;
      displayedRestoreReport = null;
      return;
    }
    container.hidden = false;
    if (operation === displayedRestoreOperation && report === displayedRestoreReport) return;
    displayedRestoreOperation = operation;
    displayedRestoreReport = report;
    const results = Array.isArray(report.files) ? report.files : report.details;
    const skipped = Array.isArray(results) ? results.map(file => ({
      day: file?.day, recording_storage: file?.reason === 'repository_mismatch' ? ['elsewhere']
        : file?.reason === 'archive_unbound' ? ['unknown'] : [],
    })) : [];
    summary.textContent = [restoreEffectText(report), storageNotice(skipped)].filter(Boolean).join(' ');
    rows.replaceChildren();
    details.removeAttribute('open');
    const files = Array.isArray(report.files) ? report.files : [];
    details.hidden = files.length === 0;
    const labels = offloadCopy.restore_report || {};
    const dispositions = labels.dispositions || {};
    const unavailable = (offloadCopy.result_labels || {}).unknown || '';
    for (const file of files) {
      const row = document.createElement('li');
      if (!file || typeof file !== 'object' || Array.isArray(file)) {
        row.setAttribute('data-restore-disposition', 'unknown');
        row.textContent = unavailable;
      } else {
        const known = typeof file.disposition === 'string'
          && Object.prototype.hasOwnProperty.call(dispositions, file.disposition);
        row.setAttribute('data-restore-disposition', known ? file.disposition : 'unknown');
        const location = [file.day, file.stream, file.segment, file.name]
          .filter((part) => typeof part === 'string' && part.length > 0).join('/');
        const held = file.evidence && typeof file.evidence === 'object'
          && !Array.isArray(file.evidence) && file.evidence.hold != null;
        row.textContent = ['file_unreadable', ...OWN_WORDS].includes(file.reason)
          ? [location || unavailable, unreadableText('file')].join(' · ') : [location || unavailable,
          known ? dispositions[file.disposition] : unavailable,
          restoreEffectText(file), held ? labels.held : ''].filter(Boolean).join(' · ');
      }
      rows.appendChild(row);
    }
  }

  function renderOperation() {
    const operation = state.operation;
    renderRestoreReport(operation);
    const banner = root.querySelector('[data-operation-banner]');
    if (!banner) return;
    if (
      !operation ||
      operation.phase === 'needs_subscription' ||
      operation.phase === 'cleanup_pending' ||
      BackupStatus.operationAsks(operation)
    ) {
      banner.hidden = true;
      return;
    }
    banner.hidden = false;
    const report = operation.kind === 'offload_restore' && operation.report;
    const passedOver = !operationActive(operation) && report?.files_unreadable > 0;
    // Its files are checked one by one, so it never came back unchecked.
    const partly = passedOver || (operation.kind === 'offload_restore' && operation.phase === 'degraded');
    setText('[data-operation-phase]', partly ? unreadableText('heading') : labelForPhase(operation.phase));
    const spinner = banner.querySelector('.backup-spinner');
    if (spinner) spinner.hidden = !operationActive(operation);
    // The press opens it too, but its reply can be lost and its window blocked.
    setElementHidden('[data-action="open-portal"]', !operation.portal_url || !operationActive(operation));
    const hasGuidance = typeof operation.guidance === 'string' && operation.guidance.length > 0;
    const errorLabel = hasGuidance ? operation.guidance
      : passedOver ? `${restoreReasonText(report)} ${unreadableText('step')}`
      : !operation.reason_code ? ''
      : operation.kind !== 'offload_restore' ? operationWords(operation)
      : [operationWords(operation), restoreStep({ reason: operation.reason_code, held: operation.journal_held })].filter(Boolean).join(' ');
    setText('[data-operation-error]', errorLabel);
  }

  // With nothing else wrong, an action that failed has the way out under its own line.
  function placeWayOut() {
    const summary = root.querySelector('[data-backup-summary]');
    const block = root.querySelector('[data-backup-way-out]');
    const banner = root.querySelector('[data-operation-banner]');
    if (!summary || !block) return;
    const action = backupStatusCurrent && !state.next && window.BackupStatus.failedOperation(state);
    const line = action && banner && !banner.hidden ? banner : summary;
    if (line.nextElementSibling !== block) line.insertAdjacentElement('afterend', block);
  }

  function renderCleanup() {
    const banner = root.querySelector('[data-cleanup-banner]');
    const button = root.querySelector('[data-action="finish-cleanup"]');
    if (!banner || !button) return;
    const own = state.operation?.phase === 'cleanup_pending';
    const contended = !own && state.cleanup_admission === 'contended';
    banner.hidden = !cleanupRequired();
    button.hidden = banner.hidden;
    button.disabled = cleanupRequestRunning;
    setText('[data-cleanup-heading]', own ? phaseLabels.cleanup_pending
      : contended ? actionLabels.cleanup_checking : actionLabels.cleanup_waiting);
    setText('[data-cleanup-reason]', own ? reasonLabel('cleanup_pending')
      : contended ? actionLabels.cleanup_contended : actionLabels.cleanup_blocked);
    button.textContent = cleanupRequestRunning
      ? (own ? actionLabels.finishing_cleanup : actionLabels.finishing_task)
      : own ? actionLabels.finish_cleanup
      : contended ? actionLabels.check_cleanup : actionLabels.finish_task;
  }

  function renderStatus() {
    backupRunDrawn = window.BackupStatus.running();
    const summary = window.BackupStatus.renderSummary(root.querySelector('[data-backup-summary]'), backupStatusCurrent ? state : null, backupStatusCame);
    const schedule = root.querySelector('[data-backup-schedule-note]');
    if (schedule) {
      schedule.textContent = backupStatusCurrent ? window.BackupStatus.scheduleNote(state) : '';
      schedule.hidden = !schedule.textContent;
    }
    root.setAttribute(
      'data-state',
      operationActive(state.operation) ? state.operation.phase : managedMode() ? 'done' : 'empty',
    );
    const lastBackup = state.last_backup || {};
    const lastVerification = state.last_verification || {};
    const nodes = ensureBackupStatusNodes();
    if (nodes.backup) {
      const display = lastBackupDisplay(lastBackup);
      nodes.backup.textContent = display.text;
      if (display.title) {
        nodes.backup.title = display.title;
      } else {
        nodes.backup.removeAttribute('title');
      }
    }
    if (nodes.reason) {
      // A backup that stored a copy but couldn't read everything (restic's exit 3)
      // is recorded as ok with the reason incomplete.
      const reason = lastBackup.status === 'error'
          || (lastBackup.status === 'ok' && lastBackup.error_reason === 'incomplete')
        ? backupErrorReasonLine(lastBackup.error_reason)
        : null;
      nodes.reason.textContent = reason || '';
      nodes.reason.hidden = !reason;
    }
    // An absent history field can still have an intact successful attempt.
    // Explicit null means success history is unknown, not "never backed up".
    const success = window.BackupStatus.lastSuccessfulCopy(lastBackup);
    const links = root.querySelector('[data-backup-linked-folders]');
    if (links) {
      const folders = backupStatusCurrent && Array.isArray(success?.linked_folders)
        ? success.linked_folders.filter(name => typeof name === 'string' && name) : [];
      links.textContent = folders.length
        ? window.JournalI18n.render('journal.window.backup.linked.folders', [['folders', window.JournalI18n.list(folders)]]) : '';
      links.hidden = !links.textContent;
    }
    const latestIsSuccess = Boolean(success && lastBackup.status === 'ok'
      && lastBackup.time === success.time
      && (lastBackup.error_reason ?? null) === (success.error_reason ?? null)
      && (lastBackup.snapshot_id ?? null) === (success.snapshot_id ?? null));
    const attempt = root.querySelector('[data-backup-attempt]');
    // Under an earlier setup, the summary already says what this failure is.
    if (attempt) attempt.hidden = latestIsSuccess
      || (state.answer === 'earlier_setup' && lastBackup.status === 'error');
    // The summary already says when this copy finished. The tile stays for
    // anything the summary doesn't say about it.
    setElementHidden('[data-backup-success]', latestIsSuccess && Boolean(summary.saysFinished)
      && state.last_success_current_setup === true);
    setTextWithTitle('[data-last-successful-backup]', success
      ? timestampDisplay(success.time)
      : { text: statusLabels.backup_history_unknown || '', title: '' });
    const successSetup = root.querySelector('[data-last-successful-backup-setup]');
    if (successSetup) {
      successSetup.textContent = backupStatusCurrent && success
        ? window.BackupStatus.copySetupNote(state.last_success_current_setup) : '';
      successSetup.hidden = !successSetup.textContent;
    }
    const successReason = root.querySelector('[data-last-successful-backup-reason]');
    if (successReason) {
      const reason = success?.status === 'ok' && success.error_reason === 'incomplete'
        ? backupErrorReasonLine(success.error_reason) : '';
      successReason.textContent = reason || '';
      successReason.hidden = !reason;
    }
    for (const selector of ['[data-backup-history-details]', '[data-backup-history-note]']) {
      const history = root.querySelector(selector);
      if (history) history.hidden = !success;
    }
    // A check has its own outcome even if the latest attempt is missing.
    if (nodes.verification) {
      if (lastVerification.status === 'ok') {
        const passed = window.JournalI18n.render('journal.window.backup.verification.passed');
        const at = validTimestamp(lastVerification.time) ? timestampDisplay(lastVerification.time) : {};
        nodes.verification.textContent = [passed, at.text].filter(Boolean).join(' · ');
        nodes.verification.title = at.title || '';
      } else {
        nodes.verification.textContent = lastVerification.status == null
          ? statusLabels.not_yet
          : window.BackupStatus.resultText(lastVerification, true);
        nodes.verification.removeAttribute('title');
      }
    }
    if (nodes.subset) {
      const line = lastVerification.status === 'ok'
        ? window.BackupStatus.verificationSubsetLine(lastVerification.checked_subset) : '';
      nodes.subset.textContent = line;
      nodes.subset.hidden = !line;
    }
    const cleanup = state.last_prune || {};
    const cleaned = timestampDisplay(cleanup.time);
    const cleanupFailed = cleanup.status === 'error';
    // These have a step of their own and no error under them, so the line says it.
    const cleanupStep = cleanupFailed && plainReasons.has(cleanup.error_reason) ? knownReasonLabel(cleanup.error_reason) : '';
    setTextWithTitle('[data-last-prune]', !cleanupFailed ? cleaned : {
      text: [statusLabels.last_prune_failed, validTimestamp(cleanup.time) && cleaned.text, cleanupStep].filter(Boolean).join(' · '),
      title: cleaned.title,
    });
    const cleanupLine = root.querySelector('[data-last-prune]');
    if (cleanupLine) {
      drawRefusal(cleanupLine, cleanupFailed && { reason_code: cleanup.error_reason, error_text: cleanup.error_text },
        statusLabels.last_prune_failed);
    }
    const retention = state.retention || {};
    for (const input of root.querySelectorAll('[data-retention-field]')) {
      const key = input.getAttribute('data-retention-field');
      if (key && retention[key] != null) drawField(input, String(retention[key]));
    }
    // Backups open only with this key, and nobody has confirmed that they have it.
    const keyWaits = state.recovery_key_set === true && state.recovery_key_confirmed === false
      && !(state.operation?.kind === 'rotate' && operationActive(state.operation));
    showMessage('[data-key-waiting]', keyWaits ? actionLabels.confirm_rotated_key : '');
    renderOperation();
    renderRestored();
    placeWayOut();
    renderCleanup();
    drawArchiveKey();
    renderHostedLocation();
    renderByoLocation();
    renderPaused();
    renderBackupErase();
    renderOffload();
    applyCleanupFence();
    const heading = root.querySelector('h1[data-copy="intro.title"]') || document.querySelector('h1');
    if (heading && window.JournalClock?.placeNote) {
      window.JournalClock.placeNote(heading, { inside: false });
    }
  }

  function applyPayload(payload) {
    if (!payload) return;
    const next = Object.assign({}, payload);
    delete next.success;
    state = Object.assign({}, state, next);
    renderStatus();
    if (state.enabled) dropAccepted();
    syncDestinationInUse();
  }

  async function readJson(response) {
    const payload = await response.json();
    if (!response.ok) throw payload;
    return payload;
  }

  async function postJson(path, body) {
    const options = {
      method: 'POST',
      headers: { Accept: 'application/json' },
    };
    if (body) {
      options.headers['Content-Type'] = 'application/json';
      options.body = JSON.stringify(body);
    }
    return readJson(await fetch(path, options));
  }

  // Answered also when the page has moved on, so what waits for it can end.
  function readSavedStatus() {
    return page.read(STATUS, { fresh: true, scope: 'shell' });
  }

  // A POST that may be made again freely, and has no saved state to look for.
  async function ask(path) {
    try {
      return await page.read(path, { method: 'POST', noAuthRedirect: true });
    } catch (error) {
      throw unsaved({ state: 'failed', error });
    }
  }

  // What the error lines are told of a change that wasn't shown to be saved.
  function unsaved({ state, error }) {
    if (state === 'dropped') return { dropped: true };
    const unsettled = window.SolWrites.unsettledText(state);
    const refusal = error?.payload || {};
    // The journal can have said what failed and still not know what was saved.
    if (unsettled) return { error: unsettled, unsettled: state, failed: refusal.error_text ? refusal : null };
    return { ...refusal, error: refusal.error || error?.serverMessage
      || window.JournalI18n.render('journal.window.shared.api.window.explanation.couldn.t.finish.that.request') };
  }

  // Changes nobody could confirm, by what they set, until the page's own reads
  // show them.
  const inDoubt = new Map();

  function settleDoubts(read) {
    for (const [subject, doubt] of Array.from(inDoubt)) {
      if (doubt.shown(read) !== true) continue;
      inDoubt.delete(subject);
      window.SolWrites.settled(page, subject);
      doubt.landed();
    }
    followDoubts();
  }

  // What was started and may still come is asked about now and then.
  function followDoubts() {
    if (Array.from(inDoubt.values()).some((doubt) => doubt.starts)) {
      stopDoubtPoll ||= window.AppServices.visibleInterval(
        () => (statusRead || returnOwed ? undefined : refreshChangedStatus()), 15000);
    } else {
      stopDoubtPoll?.();
      stopDoubtPoll = null;
    }
  }

  // For an owner who has left the page, where nothing on it can say this.
  function tellElsewhere({ state, error }, where) {
    const title = window.SolWrites.unsettledText(state) || (state === 'refused' ? error?.serverMessage : '');
    if (title) window.AppServices?.notifications?.show({ icon: 'triangle-alert', title, action: where });
  }

  // The last press on each subject. One that sets something else doesn't stand
  // for the one before it, whose end is then told in a notice that names it.
  const lastPress = new Map();

  // Stands for what was sent wherever it is only told from the next one, so that
  // no key or password is kept there. The same text gives the same mark, on this
  // page only.
  let salt = null;
  function markOf(text) {
    salt ??= window.crypto.getRandomValues(new Uint32Array(2));
    let [a, b] = salt;
    for (const char of text) {
      a = Math.imul(a ^ char.codePointAt(0), 2654435761);
      b = Math.imul(b ^ char.codePointAt(0), 1597334677);
    }
    return `${a >>> 0}.${b >>> 0}`;
  }

  // One change to the journal, sent once. When its reply is lost, writes.js
  // looks for the change in the saved status. Answers with the reply, or with
  // the status that shows the change; throws what to tell the owner. `tell`
  // hears of an answer that came after that, or null when the change was made.
  //
  // `first` is given the status as it is right before the change goes, since the
  // owner may have had a question to answer; without that status nothing goes.
  // `choice` tells presses that set different things apart, `name` is what the
  // owner pressed, and `more` is for a first step that another one follows.
  // `starts` is for what runs on after its reply. `over` says of a status whether
  // an older press, found to have been made, is finished with; then this one goes.
  async function change(path, body, options) {
    const drawn = statusDrawn;
    changesOut += 1;
    try {
      return await changed(path, body, options);
    } finally {
      changesOut -= 1;
      // The reply drawn next can be older than a status drawn since the press.
      const older = options.shown && drawn !== statusDrawn;
      if ((returnOwed || older) && !changesOut && !window.solContinuity.resting()) refreshChangedStatus();
    }
  }

  async function changed(path, body, {
    subject, tell, shown, first, starts = false, over, seen = (read) => read, refused = [400, 409],
    kind, choice = kind, name = '', more = false, ...options
  }) {
    let sent = body ? JSON.stringify(body) : undefined;
    const where = window.location.pathname;
    let read = null;
    let went = false;
    const press = { choice, open: true };
    lastPress.set(subject, press);
    const still = window.solContinuity.visit();
    let cut = window.solContinuity.resting();
    const stopRest = window.solContinuity.onReturn(() => {}, { onRest() { cut = true; } });
    const landed = () => {
      if (starts) watching = true;
      tell(null);
    };
    // A browser can send one change twice, and the second copy is refused for
    // what the first one does. The status tells, or after a cut nobody can.
    async function readBack(result) {
      if (result.state !== 'refused' || !shown) return result;
      const now = await readSavedStatus().catch(() => null);
      if (now && shown(now) === true) {
        read = now;
        return { state: 'saved' };
      }
      return (cut || !now) && result.error?.reasonCode === 'backup_busy' && !operationActive(now?.operation)
        ? { state: 'unconfirmed' } : result;
    }
    const tellOvertaken = (result) => window.AppServices?.notifications?.show({
      icon: 'triangle-alert', title: offloadActionError(unsaved(result)), message: name, action: where,
    });
    // No answer to a press that another one took over from. Once that one waits
    // no more, or after a lock, writes.js tells of it.
    async function missed(result) {
      const by = lastPress.get(subject);
      const untold = () => still() && workspaceCurrent();
      if (press.open || press.told || !by.open || by.choice === choice || result.state === 'denied' || !untold()) return;
      if (result.state === 'unknown') {
        const now = shown && await readSavedStatus().catch(() => null);
        result = { state: now && shown(now) === true ? 'saved' : 'unconfirmed' };
      } else if (!starts) result = await readBack(result);
      if (result.state !== 'saved' && untold()) tellOvertaken(result);
    }
    function ended({ state }) {
      if (shown && state === 'unconfirmed') inDoubt.set(subject, { shown, starts, landed });
      else if (state !== 'not_sent' && state !== 'dropped') inDoubt.delete(subject);
      if (workspaceCurrent()) followDoubts();
    }
    const settle = () => window.SolWrites.settle(page, {
      subject,
      kind,
      intent: `${path} ${markOf(sent || '')}`,
      ...(first ? { async first(end) {
        const now = await readSavedStatus();
        if (workspaceCurrent()) first(now);
        else end({ state: 'not_sent' });
      } } : {}),
      send: async () => {
        const request = {
          method: 'POST',
          headers: sent ? { 'Content-Type': 'application/json' } : {},
          body: sent,
          noAuthRedirect: true,
        };
        sent = null;
        went = true;
        const reply = page.read(path, request);
        reply.catch((error) => missed({ state: window.writeOutcome(error, { refused }), error }));
        return reply;
      },
      refused,
      async late(answer) {
        const result = await readBack(answer);
        ended(result);
        if (!workspaceCurrent()) {
          tellElsewhere(result, where);
          return;
        }
        if (result.state === 'saved') {
          if (starts) applyPayload(result.value || read);
          landed();
        } else {
          tell(unsaved(result));
        }
        refreshChangedStatus();
      },
      ...(shown ? { shown, check: async () => (read = await readSavedStatus()) } : {}),
      ...options,
    });
    let result = await settle();
    if (result.earlier && workspaceCurrent() && over?.(read)) result = await settle();
    press.open = false;
    stopRest();
    if (result.state === 'dropped' && workspaceCurrent()) {
      // Another press took over, and may end without a status that shows this one.
      returnOwed = true;
      press.told = (!went || more) && lastPress.get(subject).choice !== choice;
      if (press.told) tellOvertaken({ state: 'not_sent' });
      throw { dropped: true };
    }
    result = await readBack(result);
    ended(result);
    if (!workspaceCurrent()) {
      tellElsewhere(result, where);
      throw { dropped: true };
    }
    if (result.state !== 'saved') throw unsaved(result);
    if (!read || (result.value && !result.earlier)) return result.value || {};
    if (changesOut === 1) returnOwed = false;
    return seen(read);
  }

  function workspaceCurrent() {
    return !disposed && root.isConnected !== false;
  }

  function refreshStatus() {
    if (!workspaceCurrent()) return Promise.resolve(null);
    if (statusRead) {
      statusReadAgain = true;
      return statusRead;
    }
    if (!changesOut) returnOwed = false;
    statusRead = (async function () {
      let payload = null;
      let failure = null;
      do {
        statusReadAgain = false;
        try {
          backupStatusCame = 0;
          payload = await readSavedStatus();
          backupStatusCame = 200;
          if (!workspaceCurrent()) return null;
          if (payload?.success !== true) throw new Error('backup status unavailable');
          backupStatusCurrent = Boolean(window.BackupStatus.select(payload).snapshot);
          applyPayload(payload);
          statusDrawn += 1;
          followShownKey(payload);
          settleDoubts(payload);
          failure = null;
        } catch (error) {
          if (!workspaceCurrent()) return null;
          failure = error;
          backupStatusCame ||= Number(error?.status) || 0;
          // What is drawn stays through a read that got no answer.
          if (initialStatusShown && window.readOutcome(error) === 'transient') continue;
          backupStatusCurrent = false;
          window.BackupStatus.renderSummary(root.querySelector('[data-backup-summary]'), null, backupStatusCame);
          placeWayOut();
          setElementHidden('[data-backup-schedule-note]', true);
          setElementHidden('[data-last-successful-backup-setup]', true);
          setElementHidden('[data-backup-success]', false);
        }
      } while (statusReadAgain && workspaceCurrent());
      if (failure) throw failure;
      return payload;
    })().finally(function () { statusRead = null; });
    return statusRead;
  }

  function revealInitialStatus() {
    if (initialStatusShown || !workspaceCurrent()) return;
    initialStatusShown = true;
    root.querySelector('[data-backup-loading]').hidden = true;
    showPanel(initialPanel());
    turnOnRefused(state);
    const asked = state.operation?.report?.refusal?.code;
    if (!asked || asked !== keptQuestion()) showTeardownQuestion(state.operation, false);
    readBackupErase();
    refreshOffloadStatus().catch(function (error) {
      if (window.logError) window.logError(error, { context: 'backup offload initial status failed' });
      if (workspaceCurrent()) offloadMissed(error);
    });
    ctx.ready('content');
  }

  function refreshChangedStatus() {
    return refreshStatus().then(function (payload) {
      if (!payload || !workspaceCurrent()) return;
      if (initialStatusShown) readBackupErase();
      revealInitialStatus();
      return followStatus(payload);
    }).catch(function (error) {
      if (window.logError) window.logError(error, { context: 'backup result refresh failed' });
    });
  }

  function refreshChangedOffloadStatus() {
    return refreshOffloadStatus().catch(function (error) {
      if (window.logError) window.logError(error, { context: 'backup offload result refresh failed' });
      if (workspaceCurrent()) offloadMissed(error);
    });
  }

  function disposeRealtime() {
    if (disposed) return;
    disposed = true;
    for (const cleanup of realtimeCleanup) cleanup();
    stopPolling();
    stopDoubtPoll?.();
    stopArchiveReads?.();
    dropShownKey();
    forgetTyped();
  }

  // A change that is still out keeps this markup, and so does a page the
  // browser may bring back whole. Neither keeps what was typed in it. The
  // number fields show saved settings.
  function forgetTyped() {
    for (const field of root.querySelectorAll('input,textarea')) {
      if (field.getAttribute('type') !== 'number') field.value = '';
    }
    disarmTeardownConfirm();
    hideExistingGate();
    destinationSaved = null;
  }

  function wireRealtime() {
    if (!window.appEvents) return;
    realtimeCleanup.push(window.appEvents.listen('supervisor', function (message) {
      if (!workspaceCurrent()) { disposeRealtime(); return; }
      if (message.event === 'status') {
        if (initialStatusShown && window.BackupStatus.running() !== backupRunDrawn) renderStatus();
        return;
      }
      if (message.event !== 'stopped') return;
      const routines = ['backup:run', 'backup:verify', 'backup:prune', 'backup:offload'];
      const relevant = message.service === 'backup' && routines.includes(message.routine)
        || routines.some(function (routine) { return message.service === 'maintenance:' + routine; });
      const offloadFinished = message.service === 'backup' && message.routine === 'backup:offload'
        || message.service === 'maintenance:backup:offload';
      if (window.solContinuity.resting()) {
        offloadOwed ||= offloadFinished;
        return;
      }
      if (relevant) refreshChangedStatus();
      if (offloadFinished) refreshChangedOffloadStatus();
    }));
    let seenConnected = false;
    let reconnectNeeded = false;
    if (window.appEvents.onConnectionState) {
      realtimeCleanup.push(window.appEvents.onConnectionState(function (connection) {
        if (!workspaceCurrent()) { disposeRealtime(); return; }
        if (connection.connected) {
          if (reconnectNeeded || initialLoadFailed) {
            reconnectNeeded = false;
            initialLoadFailed = false;
            refreshChangedStatus();
            refreshChangedOffloadStatus();
          }
          seenConnected = true;
        } else if (seenConnected) {
          reconnectNeeded = true;
        }
      }));
    }
    // Back in use: one read, which waits while a change is out. The polls leave
    // it to this one, and a reconnect may have asked already.
    realtimeCleanup.push(window.solContinuity.onReturn(() => {}, { onRest() { readAtRest = statusRead; } }));
    realtimeCleanup.push(page.onReturn(function () {
      if (!workspaceCurrent()) { disposeRealtime(); return undefined; }
      if (offloadOwed) refreshChangedOffloadStatus();
      returnOwed = changesOut > 0;
      return returnOwed || (statusRead && statusRead !== readAtRest) ? undefined : refreshChangedStatus();
    }));
    realtimeCleanup.push(page.onReturn(checkShownKey));
    ctx.on(window, 'sol-dashboard-pin-needed', coverKey);
    ctx.on(window, 'pagehide', () => {
      if (keyStatus) showPanel(initialPanel());
      forgetTyped();
    });
  }

  function applyOffloadPayload(payload) {
    if (!validOffloadPayload(payload)) {
      const error = new Error('malformed backup offload status payload');
      if (window.logError) {
        window.logError(error, { context: 'backup offload status payload' });
      } else if (window.console && window.console.error) {
        window.console.error(error);
      }
      renderOffloadUnavailable(error);
      return false;
    }
    const next = Object.assign({}, payload || {});
    delete next.success;
    delete next.operation;
    offloadState = { status: 'ready', payload: next };
    renderOffload();
    applyCleanupFence();
    return true;
  }

  function validOffloadPayload(payload) {
    return Boolean(
      payload &&
        typeof payload === 'object' &&
        !Array.isArray(payload) &&
        payload.offload &&
        typeof payload.offload === 'object' &&
        !Array.isArray(payload.offload) &&
        Array.isArray(payload.days),
    );
  }

  function refreshOffloadStatus() {
    if (!workspaceCurrent()) return Promise.resolve(null);
    if (offloadRead) {
      offloadReadAgain = true;
      return offloadRead;
    }
    offloadRead = Promise.resolve().then(async function () {
      try {
        let payload = null;
        let failure = null;
        do {
          offloadReadAgain = false;
          try {
            payload = await page.read('/app/backup/offload/status', { fresh: true });
            if (!workspaceCurrent()) return null;
            offloadOwed = false;
            applyOffloadPayload(payload);
            if (payload.prepare_supported === true) await refreshPreparation();
            failure = null;
          } catch (error) {
            if (!workspaceCurrent()) return null;
            failure = error;
          }
        } while (offloadReadAgain && workspaceCurrent());
        if (failure) throw failure;
        return payload;
      } finally {
        offloadRead = null;
      }
    });
    return offloadRead;
  }

  // What is drawn stays through a read that got no answer.
  function offloadMissed(error) {
    if (offloadState.status === 'ready' && window.readOutcome(error) === 'transient') offloadOwed = true;
    else renderOffloadUnavailable(error);
  }

  function renderOffloadUnavailable(error) {
    offloadState = { status: 'unavailable', payload: null, error };
    renderOffload();
  }

  function showMessage(selector, value) {
    const element = root.querySelector(selector);
    if (!element) return;
    // Another line isn't what the block under the old one is about.
    if (element.textContent !== (value || '')) drawRefusal(element, null);
    element.textContent = value || '';
    element.hidden = !value;
  }

  // `err` is null once what it told of turned out to be done.
  function errorText(err) {
    if (err === null) return '';
    // The journal's own sentence says what isn't running.
    const label = err?.reason_code === 'backup_unavailable' ? '' : knownReasonLabel(err?.reason_code);
    return label || err?.error || copy.error_intro || '';
  }

  function showError(selector, err) {
    if (err?.dropped) return;
    showMessage(selector, errorText(err));
    const line = root.querySelector(selector);
    if (line) drawRefusal(line, err);
  }

  // Beside the control that was pressed, where nothing else says what became
  // of it. The banner at the top is only there while it has an operation.
  let actionNote = null;
  let actionNoted = null;

  function showActionNote(button, err) {
    if (err?.dropped) return;
    if (actionNote) drawRefusal(actionNote, null);
    actionNote?.remove();
    actionNote = null;
    const text = errorText(err);
    if (!text) return;
    actionNoted = button;
    actionNote = document.createElement('p');
    actionNote.className = 'backup-error';
    actionNote.setAttribute('data-action-error', '');
    actionNote.setAttribute('role', 'alert');
    actionNote.textContent = text;
    (button.closest('.backup-panel-actions') || button).insertAdjacentElement('afterend', actionNote);
    drawRefusal(actionNote, err);
  }

  function shownPanel() {
    return Array.from(root.querySelectorAll('[data-backup-panel]')).find((item) => !item.hidden);
  }

  // Only the very same press again does nothing while the first is out: `press`
  // names the control and what it sends. Another choice goes on, and waits its
  // turn in writes.js.
  const pressing = new Map();

  async function once(press, button, act) {
    if (pressing.has(press)) return;
    pressing.set(press, button);
    button?.setAttribute('aria-busy', 'true');
    try {
      await act();
    } finally {
      pressing.delete(press);
      if (!Array.from(pressing.values()).includes(button)) button?.removeAttribute('aria-busy');
    }
  }

  function renderRecoveryGrid(display) {
    currentRecoveryDisplay = display || '';
    const grid = root.querySelector('[data-recovery-grid]');
    if (!grid) return;
    grid.replaceChildren();
    for (const group of currentRecoveryDisplay.split(/\s+/).filter(Boolean)) {
      const block = document.createElement('code');
      block.setAttribute('data-recovery-block', '');
      block.textContent = group;
      grid.append(block);
    }
  }

  // A journal that has a key already answers with that one.
  async function generateRecoveryKey(tell) {
    const payload = await change('/app/backup/keys/generate', null, {
      subject: 'recovery-key', kind: 'generate', shown: (read) => read.recovery_key_set === true, tell,
    });
    if (payload.recovery_key_display) return payload;
    applyPayload(payload);
    return revealRecoveryKey().catch(() => { throw unsaved({ state: 'unconfirmed' }); });
  }

  function revealRecoveryKey() {
    return ask('/app/backup/recovery-key/reveal');
  }

  const rotating = () => state.operation?.kind === 'rotate' && operationActive(state.operation);

  // The key is drawn only over the panel it was asked for from. While another
  // one is being made, what the journal answers is on its way out.
  async function showRecoveryKey(get) {
    const from = shownPanel();
    const payload = await get();
    const status = await refreshStatus().catch((error) => { throw unsaved({ state: 'failed', error }); });
    if (!status || shownPanel() !== from || window.solDashboardLock?.covered === true) return;
    if (rotating()) {
      rotatedHere = true;
      showPanel(initialPanel());
      return;
    }
    renderRecoveryGrid(payload.recovery_key_display || '');
    showPanel('display');
    keyStatus = status;
  }

  function coverKey() {
    dropAccepted();
    keyBefore = currentRecoveryDisplay || keyBefore;
    renderRecoveryGrid('');
  }

  function dropShownKey() {
    keyStatus = null;
    keyBefore = '';
    renderRecoveryGrid('');
  }

  // The key on the page opens the backup only until the next one is made. The
  // other panel has the button that shows the current one.
  function followShownKey(status) {
    if (!keyStatus) return;
    if (startedSince('rotate', keyStatus, status)) showPanel(initialPanel());
    else keyStatus = status;
  }

  // One made and ended meanwhile can leave the status as it was, so a return
  // asks for the key too. After a lock only the same one is drawn again.
  async function checkShownKey() {
    if (!keyStatus) return;
    try {
      await (statusRead || refreshStatus());
      if (!keyStatus) return;
      const now = (await revealRecoveryKey()).recovery_key_display;
      if (!keyStatus || window.solDashboardLock?.covered === true) return;
      if (now !== (currentRecoveryDisplay || keyBefore)) showPanel(initialPanel());
      else if (!currentRecoveryDisplay) renderRecoveryGrid(now);
    } catch (error) {
      if (window.logError) window.logError(error, { context: 'backup recovery key check failed' });
      // Nobody can say that it is still the one. The button shows the current one.
      if (keyStatus) showPanel(initialPanel());
    }
  }

  async function copyRecoveryKey() {
    if (!currentRecoveryDisplay) return;
    try {
      if (!navigator.clipboard) throw new Error('clipboard unavailable');
      await navigator.clipboard.writeText(currentRecoveryDisplay);
    } catch (_) {
      throw { error: copy.key.copy_failed, plain: true };
    }
  }

  async function saveRecoveryKey() {
    if (!currentRecoveryDisplay) return;
    const file = new File([currentRecoveryDisplay + '\n'], 'journal-recovery-key.txt', { type: 'text/plain' });
    if (navigator.canShare && navigator.canShare({ files: [file] })) {
      try {
        await navigator.share({ files: [file] });
      } catch (error) {
        if (error.name !== 'AbortError') throw { error: copy.key.save_failed, plain: true };
      }
      return;
    }
    const url = URL.createObjectURL(file);
    const link = document.createElement('a');
    link.href = url;
    link.download = file.name;
    document.body.appendChild(link);
    link.click();
    link.remove();
    // Let the browser accept the download before retiring its source.
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }

  function syncBackendFields() {
    const select = root.querySelector('[data-field="backend"]');
    const value = select ? select.value : 's3';
    for (const group of root.querySelectorAll('[data-backend-fields]')) {
      group.hidden = group.getAttribute('data-backend-fields') !== value;
    }
  }

  function formValue(form, name) {
    const field = form.elements[name];
    return field && typeof field.value === 'string' ? field.value.trim() : '';
  }

  function destinationBody(form, backend = formValue(form, 'backend') || 's3') {
    const credentials = {};
    if (backend === 's3') {
      credentials.access_key_id = formValue(form, 'access_key_id');
      credentials.secret_access_key = formValue(form, 'secret_access_key');
    } else {
      credentials.account_id = formValue(form, 'account_id');
      credentials.account_key = formValue(form, 'account_key');
    }
    return {
      repository: formValue(form, 'repository'),
      backend,
      credentials,
    };
  }

  function pollUntilTerminal() {
    if (!workspaceCurrent()) return;
    watching = true;
    stopPoll ||= window.AppServices.visibleInterval(pollStatus, 800);
  }

  function stopPolling() {
    stopPoll?.();
    stopPoll = null;
  }

  async function pollStatus() {
    if (!workspaceCurrent()) { stopPolling(); return; }
    if (statusRead || returnOwed) return;
    try {
      const payload = await refreshStatus();
      if (payload && workspaceCurrent()) await followStatus(payload);
    } catch (error) {
      // A missed read says nothing about the operation, which runs in the
      // journal. It stays as drawn, and the next read asks again.
      if (window.readOutcome(error) === 'denied') stopPolling();
    }
  }

  // Whoever read the status: what is running is watched, and what its end asks
  // for is done once.
  async function followStatus(payload) {
    if (shouldPoll()) {
      pollUntilTerminal();
      return;
    }
    stopPolling();
    if (!watching) return;
    watching = false;
    await operationEnded(payload);
  }

  async function operationEnded(payload) {
    readBackupErase();
    const operation = payload.operation;
    // The drives may need the key that was replaced now, also when the change
    // ended in trouble after the new one was already in use.
    if (operation?.kind === 'rotate') readArchiveAnew();
    if (operation?.kind === 'teardown') {
      showTeardownEnd(operation);
    } else if (turnOnRefused(payload)) {
      return;
    } else if (operation?.kind === 'offload_restore') {
      showMessage('[data-offload-restore-status]', '');
      try {
        await refreshOffloadStatus();
      } catch (err) {
        if (window.logError) {
          window.logError(err, { context: 'backup offload status after restore failed' });
        }
        offloadMissed(err);
      }
    } else if (
      (operation?.kind === 'enable_hosted' || operation?.kind === 'restore_hosted') &&
      operation.phase === 'done'
    ) {
      showPanel('management');
    } else if (operation?.kind === 'rotate' && operation.phase === 'done'
        && payload.recovery_key_confirmed === false) {
      // The new key opens by itself only for the owner who asked for it here
      // and is still looking. Anyone else has the button that shows it.
      const asked = rotatedHere && (panel('management')?.hidden === false || root.querySelector('[data-archive-key]')?.hidden === false)
        && !window.solContinuity.resting();
      rotatedHere = false;
      if (!asked) return;
      try {
        await showRecoveryKey(revealRecoveryKey);
      } catch (_) {
        showActionNote(root.querySelector('[data-action="rotate-key"]'), unsaved({ state: 'unconfirmed' }));
      }
    }
  }

  // The operation that was asked for, and not one from before it. The status
  // has no name for a single run, so it is told by what is different.
  function startedSince(kind, before, now) {
    const [was, is] = [before.operation, now.operation];
    if (is?.kind !== kind || operationActive(was)) return false;
    return operationActive(is) || JSON.stringify(is) !== JSON.stringify(was || null)
      || (kind === 'rotate' && before.recovery_key_confirmed === true && now.recovery_key_confirmed === false)
      || (kind === 'enable' && before.enabled !== true && now.enabled === true)
      || (kind === 'teardown' && before.enabled === true && now.enabled !== true);
  }

  // Starts what runs on after its reply. An earlier run can look the same, so
  // it is told by what was there right before.
  async function startOperation(path, body, kind, tell, name) {
    let before = null;
    const payload = await change(path, body, {
      subject: kind, kind, tell, starts: true, choice: `${kind} ${body?.day || body?.answer || ''}`, name,
      first(now) { before = now; },
      shown: (now) => before !== null && startedSince(kind, before, now),
      // A new key that waits to be saved is shown first, and so is what runs.
      over: (now) => !operationActive(now.operation)
        && (kind === 'offload_restore' || (kind === 'rotate' && now.recovery_key_confirmed !== false)),
    });
    applyPayload(payload);
    watching = true;
    await followStatus(payload);
    return payload;
  }

  async function rotateKey(tell, left = null) {
    // Still asked for here while nobody knows what became of it.
    const told = (err) => {
      if (err && err.unsettled !== 'unconfirmed') rotatedHere = false;
    };
    rotatedHere = true;
    try {
      await startOperation('/app/backup/recovery-key/rotate', left === null ? null : { leave_behind: left }, 'rotate', (err) => {
        told(err);
        tell(err);
      });
    } catch (err) {
      told(err);
      throw err;
    }
  }

  // What a status says of the destination in `body`. With the same place as
  // before only the credentials change, and those never come back to the page.
  const isAt = ({ repository, backend }, { destination }) => destination?.repository === repository
    && destination.backend === backend && destination.credentials_set === true;
  function movedTo({ repository, backend }) {
    let was = true;
    return {
      first(read) { was = isAt({ repository, backend }, read); },
      shown: (read) => !was && isAt({ repository, backend }, read),
    };
  }

  // Checking storage can take more than a minute. These 502 and 503 come before
  // anything is saved; a gateway's name no reason, and the journal's own gate
  // names another.
  function changeDestination(body, moved, tell) {
    return change('/app/backup/destination', body, {
      subject: 'destination', kind: 'destination', repeatable: true, limitMs: 300000, ...moved, tell,
      refused: ({ status, reasonCode }) => status === 400 || status === 409
        || (status === 502 && Boolean(reasonCode)) || reasonCode === 'restic_unavailable',
    });
  }

  // Secrets that were accepted have no more use in the form.
  function clearCredentials(form) {
    for (const name of ['access_key_id', 'secret_access_key', 'account_id', 'account_key']) {
      if (form.elements[name]) form.elements[name].value = '';
    }
  }

  // The journal keeps the saved ones for blank ones only once backup is on.
  // Until then every save needs them again, so they stay in the form of the
  // first setup, until that is left or a lock covers it.
  function dropAccepted() {
    const form = root.querySelector('[data-destination-form]');
    const typed = () => markOf(JSON.stringify(destinationBody(form)));
    if (!form || destinationEditing || !destinationSaved || typed() !== destinationSaved) return;
    clearCredentials(form);
    destinationSaved = typed();
  }

  async function saveDestination(form, tell) {
    const body = destinationBody(form);
    const typed = () => markOf(JSON.stringify(destinationBody(form)));
    const mark = typed();
    destinationSent = mark;
    const keep = () => { destinationSaved = mark; };
    hideExistingGate();
    destinationMessage(editCopy.checking, null);
    const save = root.querySelector('[data-destination-save]');
    if (save) save.disabled = true;
    try {
      const payload = await changeDestination(body, movedTo(body), (err) => {
        if (err === null) {
          keep();
          syncDestinationInUse();
        }
        tell(err);
      });
      const status = payload.destination_status || {};
      const saved = status.saved !== false;
      if (saved) keep();
      applyPayload(payload);
      if (!saved) destinationMessage(editRefusal({ reason_code: status.reason_code, error: status.message }), 'refused', status);
      // Something else is typed by now: the line below names what was saved.
      else if (typed() !== destinationSaved) destinationMessage('', null);
      else if (status.reason_code === 'existing_backup') destinationMessage(existingCopy.saved, null);
      else destinationMessage(destinationLabels[status.reason_code] || status.message || '', null);
    } finally {
      destinationSent = null;
      if (save) save.disabled = false;
    }
  }

  // Turning on uses the saved destination, so it waits while the form holds
  // anything else. The menu alone isn't something typed.
  function syncDestinationInUse() {
    const form = root.querySelector('[data-destination-form]');
    const line = root.querySelector('[data-destination-in-use]');
    if (!form || !line) return;
    const body = destinationBody(form);
    const typed = Boolean(body.repository) || credentialsFilled(body) !== 'none';
    const unsaved = typed && markOf(JSON.stringify(body)) !== destinationSaved;
    const repository = (state.destination || {}).repository || '';
    const enable = root.querySelector('[data-action="enable-backup"]');
    if (enable) setButtonDisabled(enable, unsaved);
    const text = unsaved ? (repository ? inUseCopy.unsaved : inUseCopy.unsaved_first)
      : repository ? inUseCopy.saved : '';
    line.hidden = destinationEditing || !text;
    setText('[data-destination-in-use-text]', text);
    setText('[data-destination-in-use-repository]', repository);
  }

  function hideExistingGate() {
    existingBackup = null;
    setElementHidden('[data-existing-gate]', true);
    setElementHidden('[data-destination-actions]', false);
  }

  // `edit` is the change that was refused, as it was sent but for its secrets.
  function openExistingGate(repository, edit) {
    hideSwitchGate();
    existingBackup = { repository, edit };
    destinationMessage('', null);
    setText('[data-existing-repository]', repository);
    setElementHidden('[data-destination-actions]', true);
    setElementHidden('[data-existing-gate]', false);
  }

  async function turnOn(body, tell) {
    const from = shownPanel();
    const arrive = () => {
      if (!turnOnRefused(state) && shownPanel() === from) showPanel('management');
    };
    await startOperation('/app/backup/enable', body, 'enable', (err) => {
      tell(err);
      if (err === null) arrive();
    });
    arrive();
  }

  // Refused, or stopped to ask: either way what comes next is in the destination
  // step. A question about storage that isn't the saved one any more is over.
  function turnOnRefused(payload) {
    const operation = payload?.operation;
    if (operation?.kind !== 'enable' || operation.phase !== 'error' || state.enabled) return false;
    hideExistingGate();
    if (BackupStatus.operationAsks(operation) && operation.detail
        && operation.detail === (state.destination || {}).repository) {
      openExistingGate(operation.detail, null);
    }
    setMode('byo');
    showPanel('destination');
    return true;
  }

  async function useExistingBackup(tell) {
    if (!existingBackup) return;
    const { repository, edit } = existingBackup;
    if (edit) {
      const { credentials } = destinationBody(root.querySelector('[data-destination-form]'));
      await sendDestinationEdit(Object.assign({}, edit, { credentials, use_existing_backup: repository }));
      return;
    }
    hideExistingGate();
    try {
      await turnOn({ use_existing_backup: repository }, tell);
    } catch (err) {
      if (err?.reason_code !== 'destination_changed') throw err;
      destinationMessage(err.error, 'refused', err);
      await refreshStatus();
    }
  }

  // `error` is what the line is about, where something went wrong.
  function destinationMessage(text, tone, error = null) {
    const element = root.querySelector('[data-destination-status]');
    if (!element) return;
    element.textContent = text || '';
    element.hidden = !text;
    if (tone) element.setAttribute('data-tone', tone);
    else element.removeAttribute('data-tone');
    drawRefusal(element, text ? error : null);
  }

  function syncKeepHint() {
    const form = root.querySelector('[data-destination-form]');
    const current = (state.destination || {}).backend;
    setElementHidden('[data-destination-keep-hint]',
      !(destinationEditing && form && formValue(form, 'backend') === current));
  }

  function hideSwitchGate() {
    setElementHidden('[data-switch-gate]', true);
    setElementHidden('[data-destination-actions]', false);
  }

  function setDestinationEditMode(editing) {
    destinationEditing = editing;
    setElementHidden('[data-destination-setup-heading]', editing);
    setElementHidden('[data-destination-edit-heading]', !editing);
    setElementHidden('[data-destination-edit-lead]', !editing);
    setElementHidden('.backup-modes', editing);
    setElementHidden('[data-action="enable-backup"]', editing);
    setElementHidden('[data-action="destination-edit-cancel"]', !editing);
    root.querySelector('[data-destination-save]')?.classList.toggle('primary', editing);
    hideSwitchGate();
    hideExistingGate();
    syncKeepHint();
    syncDestinationInUse();
  }

  // Secrets never come back to the page, so the credential fields start empty;
  // empty with the same backend keeps the current ones.
  function openDestinationEdit() {
    const form = root.querySelector('[data-destination-form]');
    if (!form) return;
    destinationEdits += 1;
    const destination = state.destination || {};
    form.elements.repository.value = destination.repository || '';
    form.elements.backend.value = destination.backend === 'b2' ? 'b2' : 's3';
    clearCredentials(form);
    setMode('byo');
    syncBackendFields();
    setDestinationEditMode(true);
    destinationMessage('', null);
    showMessage('[data-byo-location-status]', '');
    showPanel('destination');
  }

  function closeDestinationEdit(savedMessage) {
    clearCredentials(root.querySelector('[data-destination-form]'));
    setDestinationEditMode(false);
    destinationMessage('', null);
    showPanel('management');
    showMessage('[data-byo-location-status]', savedMessage || '');
  }

  function editRefusal(err) {
    const code = err && err.reason_code;
    if (code === 'backup_setup_changed') return rotateWords('left.refused');
    return (editCopy.refusals || {})[code] || knownReasonLabel(code) || (err && err.error) || copy.error_intro || '';
  }

  function credentialsFilled(body) {
    const values = Object.values(body.credentials);
    const filled = values.filter(Boolean).length;
    return filled === 0 ? 'none' : filled === values.length ? 'all' : 'some';
  }

  // These totals explain the confirmation; the server still asks for it.
  async function openSwitchGate() {
    try {
      await refreshOffloadStatus();
    } catch (err) {
      if (window.logError) window.logError(err, { context: 'backup switch offload status failed' });
      offloadMissed(err);
    }
    const totals = backupOnlyTotalsForTeardown();
    const kept = Boolean(totals && (totals.days > 0 || totals.bytes > 0));
    let line = '';
    if (totals === null) line = editCopy.confirm_days_unavailable || '';
    else if (kept) {
      line = window.JournalI18n.render('journal.window.backup.consent.destination.backup.only.days', [
        ...backupCount('days', totals.days, totals.days.toLocaleString(window.JournalI18n?.formatLocale)),
        ['backup_size', formatBytes(totals.bytes)],
      ]);
    }
    const locationNote = offloadOwed ? '' : storageNotice();
    showMessage('[data-switch-days]', totals === null ? [line, locationNote].filter(Boolean).join(' ') : locationNote || line);
    setElementHidden('[data-action="switch-restore-first"]', !kept);
    destinationMessage('', null);
    setElementHidden('[data-destination-actions]', true);
    setElementHidden('[data-switch-gate]', false);
  }

  async function submitDestinationEdit(form, confirmed) {
    const body = destinationBody(form);
    hideExistingGate();
    if (credentialsFilled(body) === 'some') {
      destinationMessage(editCopy.partial_credentials, 'refused');
      return;
    }
    const current = state.destination || {};
    if (!confirmed && (body.repository !== current.repository || body.backend !== current.backend)) {
      await openSwitchGate();
      return;
    }
    if (confirmed) body.confirm_new_repository = true;
    await sendDestinationEdit(body);
  }

  async function sendDestinationEdit(body) {
    const form = root.querySelector('[data-destination-form]');
    const typed = markOf(JSON.stringify(destinationBody(form)));
    destinationSent = typed;
    const { credentials: _secret, ...edit } = body;
    const opened = destinationEdits;
    const isOpen = () => destinationEditing && destinationEdits === opened;
    const notice = (icon, title) => window.AppServices?.notifications?.show({
      icon, title, message: edit.repository, action: window.location.pathname,
    });
    // The check can take minutes. What was typed or opened since is left alone,
    // and a notice names the place this is about.
    const close = (savedMessage) => {
      // The confirmation read described the previous destination.
      offloadState = { status: 'loading', payload: null };
      refreshOffloadStatus().catch(offloadMissed);
      if (isOpen()) destinationMessage('', null);
      if (!destinationEditing) showMessage('[data-byo-location-status]', savedMessage);
      else if (isOpen() && markOf(JSON.stringify(destinationBody(form))) === typed) closeDestinationEdit(savedMessage);
      else notice('circle-check', savedMessage);
    };
    const tell = (err) => {
      if (err === null) close(offloadMessages.saved);
      else if (!isOpen()) {
        if (!err.dropped) notice('triangle-alert', editRefusal(err));
      } else if (err.dropped) destinationMessage('', null);
      else if (err.reason_code === 'existing_backup') openExistingGate(edit.repository, edit);
      else destinationMessage(editRefusal(err), 'refused', err);
    };
    hideSwitchGate();
    hideExistingGate();
    destinationMessage(editCopy.checking, null);
    const save = root.querySelector('[data-destination-save]');
    if (save) save.disabled = true;
    try {
      const payload = await changeDestination(body, movedTo(body), tell);
      applyPayload(payload);
      const status = payload && payload.destination_status;
      if (!status && isAt(body, payload)) {
        close(offloadMessages.saved);
        return;
      }
      if (!status || (status.change !== 'credentials' && !status.reason_code && payload.ok !== true)) {
        tell({});
        return;
      }
      close(status.change === 'credentials' ? editCopy.saved_credentials
        : status.reason_code === 'repo_missing' ? editCopy.saved_new : editCopy.saved_existing);
    } catch (err) {
      tell(err);
    } finally {
      destinationSent = null;
      if (save) save.disabled = false;
    }
  }

  // Typed here, and neither saved nor on its way: it goes with the page. An open
  // confirmation isn't: leaving is one way to say no to it.
  function typedHere() {
    const shown = shownPanel()?.getAttribute('data-backup-panel');
    // The key can be looked at again while it is being typed.
    if (['confirm', 'display'].includes(shown)) {
      const key = root.querySelector('[data-confirm-input]').value;
      if (key.trim() && !pressing.has(`confirm ${markOf(key)}`)) return true;
    }
    if (shown === 'destination' && typedStorage()) return true;
    // The numbers stay as typed behind the storage form and a new key. They are
    // on the page before the journal says that backup is on.
    return (shown === 'management' || managedMode())
      && [...root.querySelectorAll('[data-retention-field]'), ...limitFields()].some((field) => (
        drawnFields.has(field) && ![drawnFields.get(field), sentNumbers.get(field)?.value].includes(field.value)));
  }

  // For either kind of storage, as the menu hides what was typed for the other.
  // The menu alone isn't something typed.
  function typedStorage() {
    const form = root.querySelector('[data-destination-form]');
    const bodies = ['s3', 'b2'].map((backend) => destinationBody(form, backend));
    const settled = (body) => [destinationSaved, destinationSent].includes(markOf(JSON.stringify(body)));
    if (bodies.some((body) => credentialsFilled(body) !== 'none' && !settled(body))) return true;
    const address = destinationEditing ? (state.destination || {}).repository || '' : '';
    return bodies[0].repository !== address && !bodies.some(settled);
  }

  function bindIntro() {
    root.addEventListener('click', async function (event) {
      const button = event.target.closest('[data-action]');
      const action = button && button.getAttribute('data-action');
      if (!button || button.disabled) return;
      if (cleanupRequired() && cleanupMutationActions.has(action)) {
        applyCleanupFence();
        return;
      }
      const limits = typedFields(limitFields());
      const tell = (err) => tellAction(button, action, err, limits);
      try {
        if (action === 'offload-prepare') {
          await prepareCopies();
          return;
        }
        if (action === 'offload-prepare-check') {
          await refreshStatus();
          await refreshPreparation();
          await refreshChangedOffloadStatus();
          return;
        }
        if (action === 'finish-cleanup') {
          if (cleanupRequestRunning || !cleanupRequired()) return;
          cleanupRequestRunning = true;
          renderCleanup();
          try {
            applyPayload(await ask('/app/backup/api/cleanup/retry'));
          } finally {
            cleanupRequestRunning = false;
            renderCleanup();
            if (shouldPoll()) pollUntilTerminal();
          }
          return;
        }
        const day = button.getAttribute('data-offload-day-value') || '';
        const sent = ['offload-save', 'offload-enable'].includes(action) ? JSON.stringify(offloadConfigBody()) : day;
        await once(`${action} ${sent}`, button, () => {
          showActionNote(button, null);
          return act(action, day, tell, button.getAttribute('aria-label') || button.textContent);
        });
      } catch (err) {
        if (!err?.dropped && ['offload-restore-day', 'teardown-restore-first', 'switch-restore-first'].includes(action)) {
          showMessage('[data-offload-restore-status]', '');
        }
        tell(err);
      }
    });
  }

  function showOffload(selector, err, done) {
    showMessage(selector, err === null ? done : offloadActionError(err));
    const line = root.querySelector(selector);
    if (line) drawRefusal(line, err);
  }

  // Where each control's errors are said.
  function tellAction(button, action, err, limits) {
    if (err?.dropped) return;
    if (['copy-key', 'save-key'].includes(action)) {
      showError('[data-recovery-error]', err);
    } else if (action.startsWith('teardown-')) {
      showError('[data-teardown-status]', err);
    } else if (action === 'offload-restore-day' || action === 'switch-restore-first') {
      showOffload('[data-offload-restore-status]', err, '');
    } else if (action.startsWith('offload-')) {
      showOffload('[data-offload-config-status]', err, limits.held() && offloadMessages.saved);
    } else if (['enable-backup', 'existing-confirm'].includes(action)) {
      destinationMessage(errorText(err), 'refused', err);
    } else {
      // The gate that confirms a key change is closed by then.
      const pressed = action.startsWith('rotate-') ? root.querySelector('[data-action="rotate-key"]') : button;
      // One that is done after all takes away only what was said of itself.
      if (err !== null || actionNoted === pressed) showActionNote(pressed, err);
    }
  }

  async function changeOffload(path, body, options) {
    const { saved, sending } = typedFields(limitFields());
    const send = () => change(path, body, {
      subject: 'offload',
      // The status has the settings, and the media is as it was drawn.
      seen(read) {
        applyPayload(read);
        refreshChangedOffloadStatus();
        return Object.assign({ days: [] }, offloadState.payload, { offload: read.offload });
      },
      ...options,
      tell(err) {
        if (err === null && body) saved();
        if (err === null) refreshChangedOffloadStatus();
        options.tell(err);
      },
    });
    const payload = await (body ? sending(send) : send());
    if (body) saved();
    return applyOffloadPayload(payload);
  }

  function saveOffloadLimits(tell, options) {
    const body = offloadConfigBody();
    return changeOffload('/app/backup/offload/config', body, {
      kind: 'offload-limits', repeatable: true, tell, ...options,
      shown: ({ offload }) => offload?.budget_bytes === body.budget_bytes && offload?.floor_bytes === body.floor_bytes,
    });
  }

  async function act(action, day, tell, name) {
    const still = window.solContinuity.visit();
    if (action === 'destination-edit') openDestinationEdit();
    if (action === 'destination-edit-cancel') closeDestinationEdit('');
    if (action === 'switch-cancel') hideSwitchGate();
    if (action === 'switch-confirm') {
      await submitDestinationEdit(root.querySelector('[data-destination-form]'), true);
    }
    if (action === 'existing-cancel') {
      hideExistingGate();
      root.querySelector('[data-destination-form]')?.elements.repository?.focus?.();
    }
    if (action === 'existing-confirm') await useExistingBackup(tell);
    if (action === 'pause' || action === 'resume') {
      applyPayload(await change(`/app/backup/${action}`, null, {
        subject: 'paused', kind: 'pause', repeatable: true, tell,
        shown: (read) => Number.isInteger(read.paused_at) === (action === 'pause'),
      }));
    }
    if (action === 'start') showPanel('educate');
    if (action === 'understand') {
      await showRecoveryKey(state.recovery_key_set === true ? revealRecoveryKey : () => generateRecoveryKey(tell));
    }
    if (action === 'continue-confirm') showPanel('confirm');
    if (action === 'see-key-again' || action === 'view-key') await showRecoveryKey(revealRecoveryKey);
    if (action === 'copy-key') {
      showMessage('[data-recovery-error]', '');
      await copyRecoveryKey();
    }
    if (action === 'save-key') {
      showMessage('[data-recovery-error]', '');
      await saveRecoveryKey();
    }
    if (action === 'enable-backup') await turnOn(undefined, tell);
    if (action === 'enable-hosted' || action === 'reconnect-hosted') {
      const payload = await startOperation('/app/backup/enable-hosted', null, 'enable_hosted', tell);
      maybeOpenPortal(payload);
    }
    if (action === 'open-portal') maybeOpenPortal(state);
    if (action === 'backup-now') {
      // Acceptance returns an earlier status snapshot, not this run's result.
      // No read shows that a run was asked for, so only its reply can say so.
      await change('/app/backup/backup-now', null, {
        subject: 'backup-now', kind: 'run', refused: [409, 'backup_unavailable'], tell,
      });
      await refreshChangedStatus();
    }
    if (action === 'rotate-key') {
      if (root.querySelector('[data-rotate-gate]')) {
        showRotateGate();
      } else {
        await rotateKey(tell);
      }
    }
    if (action === 'rotate-key-cancel') resetRotateGate();
    if (action === 'rotate-key-confirm') {
      resetRotateGate();
      await rotateKey(tell, leftAsked);
    }
    if (action === 'teardown-open') await openTeardownGate();
    if (action === 'teardown-cancel') {
      if (teardownQuestion) keepQuestion(teardownQuestion.code);
      resetTeardownGate();
      root.querySelector('[data-action="teardown-open"]')?.focus?.();
    }
    if (action === 'teardown-confirm') {
      if (!teardownConfirmSatisfied()) return;
      teardownIsHosted = state.mode === 'operated';
      disarmTeardownConfirm();
      const answer = teardownQuestion?.code;
      keepQuestion(null);
      await startOperation('/app/backup/teardown', answer ? { answer } : null, 'teardown', tell);
    }
    if (action === 'switch-restore-first') {
      closeDestinationEdit('');
      const totalBytes = offloadState.payload?.backup_only?.total_bytes;
      showMessage('[data-offload-restore-status]', restoreExpectation(totalBytes));
      await startOperation('/app/backup/offload/restore', { all: true }, 'offload_restore', tell, name);
    }
    if (action === 'teardown-restore-first') {
      const totalBytes =
        offloadState.payload &&
        offloadState.payload.backup_only &&
        offloadState.payload.backup_only.total_bytes;
      showMessage('[data-offload-restore-status]', restoreExpectation(totalBytes));
      await startOperation('/app/backup/offload/restore', { all: true }, 'offload_restore', tell, name);
      if (root.querySelector('[data-teardown-gate]')?.hidden) return;
      resetTeardownGate();
      root.querySelector('[data-action="teardown-open"]')?.focus?.();
    }
    if (['offload-enable', 'offload-save', 'offload-disable'].includes(action)) showMessage('[data-offload-config-status]', '');
    if (action === 'offload-enable') {
      const limits = offloadLimitState();
      if (limits.exactlyOnePositive) {
        showMessage('[data-offload-config-status]', offloadCopy.invalid_limits || '');
        return;
      }
      if (limits.bothPositive) {
        if (!await saveOffloadLimits(tell, { choice: 'offload-on', name, more: true })) return;
        if (!still()) throw unsaved({ state: 'not_sent' });
      }
      // This also starts the first check, so it isn't sent again unasked.
      if (await changeOffload('/app/backup/offload/enable', null, {
        kind: 'offload-on', shown: ({ offload }) => offload?.enabled === true, tell, name,
      })) tell(null);
    }
    if (action === 'offload-save' && await saveOffloadLimits(tell, { name })) tell(null);
    if (action === 'offload-disable') {
      if (await changeOffload('/app/backup/offload/disable', null, {
        kind: 'offload-off', repeatable: true, shown: ({ offload }) => offload?.enabled === false, tell, name,
      })) tell(null);
    }
    if (action === 'offload-restore-day') {
      const entry =
        offloadState.payload &&
        Array.isArray(offloadState.payload.days) &&
        offloadState.payload.days.find((candidate) => candidate && candidate.day === day);
      showMessage(
        '[data-offload-restore-status]',
        restoreExpectation(entry && entry.backup_only_bytes, [entry]),
      );
      await startOperation('/app/backup/offload/restore', { day }, 'offload_restore', tell, name);
    }
    if (action === 'offload-show-all-days') {
      offloadDaysExpanded = true;
      renderOffloadDays((offloadState.payload && offloadState.payload.days) || []);
    }
  }

  function bindForms() {
    const confirmForm = root.querySelector('[data-confirm-form]');
    if (confirmForm) {
      confirmForm.addEventListener('submit', async function (event) {
        event.preventDefault();
        if (cleanupRequired()) return;
        const from = shownPanel();
        const tell = (err) => {
          showError('[data-confirm-error]', err);
          if (err === null) matched();
          if (err === null && shownPanel() === from) showPanel(managedMode() ? 'management' : 'destination');
        };
        const input = root.querySelector('[data-confirm-input]');
        const typed = markOf(input.value);
        // Once it has matched, the key has no more use here.
        const matched = () => {
          if (markOf(input.value) === typed) input.value = '';
          // What was read before doesn't know of the key that was replaced.
          readArchiveAnew();
        };
        const still = window.solContinuity.visit();
        await once(`confirm ${typed}`, root.querySelector('[data-confirm-submit]'), async function () {
          try {
            // Already confirmed, no read can say that this key matched.
            let was = true;
            const payload = await change('/app/backup/confirm', { recovery_key: input.value }, {
              subject: 'recovery-key-confirmed', kind: 'confirm', repeatable: true, tell,
              first(read) { was = read.recovery_key_confirmed === true; },
              shown: (read) => !was && read.recovery_key_confirmed === true,
            });
            matched();
            applyPayload(payload);
            showMessage('[data-confirm-error]', '');
            if (shownPanel() !== from) return;
            // It matched. Turning on takes a press of its own after a lock.
            if (!still()) { tell(null); return; }
            if (state.mode === 'operated' || (state.destination && state.destination.credentials_set)) {
              if (state.mode !== 'operated' && !state.enabled) await turnOn(undefined, tell);
              else showPanel('management');
            } else {
              showPanel('destination');
              const on = shownPanel();
              const at = document.activeElement;
              await readArchive();
              // Nobody who has gone on by then is taken somewhere else.
              if (shownPanel() !== on || document.activeElement !== at) return;
              // Without a backup it was asked for on the archive's account, and that's
              // where it goes on. Nobody has to turn a backup on for it.
              const own = root.querySelector('[data-archive-key]');
              if (archive && own && !own.hidden) own.querySelector('h2').focus();
            }
          } catch (err) {
            tell(err);
          }
        });
      });
    }

    const destinationForm = root.querySelector('[data-destination-form]');
    if (destinationForm) {
      destinationForm.addEventListener('submit', async function (event) {
        event.preventDefault();
        if (cleanupRequired()) return;
        const tell = (err) => destinationMessage(err?.dropped ? '' : errorText(err), null, err);
        await once('destination', null, async function () {
          if (destinationEditing) {
            await submitDestinationEdit(destinationForm, false);
            return;
          }
          try {
            await saveDestination(destinationForm, tell);
          } catch (err) {
            tell(err);
          }
        });
      });
      destinationForm.addEventListener('input', syncDestinationInUse);
      destinationForm.addEventListener('change', syncDestinationInUse);
    }

    const retentionForm = root.querySelector('[data-retention-form]');
    if (retentionForm) {
      retentionForm.addEventListener('submit', async function (event) {
        event.preventDefault();
        if (cleanupRequired()) return;
        const body = {};
        const fields = retentionForm.querySelectorAll('[data-retention-field]');
        for (const input of fields) {
          body[input.getAttribute('data-retention-field')] = input.value;
        }
        const { saved, held, sending } = typedFields(fields);
        const tell = (err) => {
          if (err === null) saved();
          showError('[data-retention-status]', err);
        };
        await once(`retention ${JSON.stringify(body)}`, retentionForm.querySelector('button[type="submit"]'), async function () {
          showMessage('[data-retention-status]', '');
          try {
            const payload = await sending(() => change('/app/backup/retention', body, {
              subject: 'retention', kind: 'retention', repeatable: true, tell,
              shown: ({ retention }) => Object.keys(body).every((key) => String(retention?.[key]) === body[key]),
            }));
            saved();
            applyPayload(payload);
            showMessage('[data-retention-status]', held() && phaseLabels.done);
          } catch (err) {
            tell(err);
          }
        });
      });
    }

    // What was saved is said only until something else is typed.
    for (const [form, line, said] of [
      ['[data-retention-form]', '[data-retention-status]', phaseLabels.done],
      ['[data-offload-enable-form]', '[data-offload-config-status]', offloadMessages.saved],
    ]) {
      root.querySelector(form)?.addEventListener('input', function () {
        if (root.querySelector(line)?.textContent === said) showMessage(line, '');
      });
    }

    const teardownInput = root.querySelector('[data-teardown-input]');
    if (teardownInput) {
      teardownInput.addEventListener('input', updateTeardownConfirmState);
    }
  }

  function bindBackendSwitching() {
    const destinationBackend = root.querySelector('[data-field="backend"]');
    if (destinationBackend) {
      destinationBackend.addEventListener('change', function () {
        syncBackendFields();
        syncKeepHint();
        // A phone's late blur as the menu closes goes back to the select.
        window.SolFocus.keepAfterPick(destinationBackend);
      });
    }
    syncBackendFields();
  }

  function setMode(mode) {
    for (const button of root.querySelectorAll('.backup-mode')) {
      const selected = button.getAttribute('data-mode') === mode;
      button.classList.toggle('is-selected', selected);
      button.setAttribute('aria-checked', selected ? 'true' : 'false');
    }
    for (const item of root.querySelectorAll('[data-mode-panel]')) {
      item.hidden = item.getAttribute('data-mode-panel') !== mode;
    }
  }

  function bindModeSwitching() {
    for (const button of root.querySelectorAll('.backup-mode')) {
      button.addEventListener('click', function () {
        setMode(button.getAttribute('data-mode'));
      });
    }
  }

  function initialPanel() {
    if (shouldPoll()) pollUntilTerminal();
    return BackupStatus.initialPanel(state);
  }

  async function bind() {
    applyCopy(root, copy);
    const noticeText = window.JournalI18n?.portalEnglishNotice?.();
    if (noticeText) {
      for (const sel of ['[data-mode-panel="hosted"]', '[data-hosted-location-section]', '[data-teardown-done-banner]']) {
        const host = root.querySelector(sel);
        if (host && !host.querySelector('[data-portal-english-notice]')) {
          const note = document.createElement('p');
          note.className = 'backup-note';
          note.setAttribute('data-portal-english-notice', '');
          note.textContent = noticeText;
          host.appendChild(note);
        }
      }
    }
    renderIntroBullets(root, copy);
    renderRetentionGrid(root, copy);
    bindIntro();
    bindForms();
    bindBackendSwitching();
    bindModeSwitching();
    ctx.keep({ blocks: typedHere });
    wireRealtime();
    readArchive();
    try {
      await refreshStatus();
    } catch (err) {
      initialLoadFailed = true;
      if (window.logError) {
        window.logError(err, { context: 'backup initial status failed' });
      }
      if (workspaceCurrent()) {
        // The summary says so, with what to do about it.
        root.querySelector('[data-backup-loading]').hidden = true;
        ctx.ready('error');
      }
      return;
    }
    revealInitialStatus();
  }

  bind();
  return { dispose: disposeRealtime };
  }
})();
