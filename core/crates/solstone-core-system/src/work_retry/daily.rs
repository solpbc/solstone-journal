// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use super::Unit;
use solstone_core_journal_io::{DailyUnitIdentity, DailyUnitStatus};
use std::path::Path;

pub const INPUT_CONTRACT: &str = "solstone.retry-input.v1";

pub fn identity(unit: &Unit) -> Result<DailyUnitIdentity, String> {
    identity_in(unit, solstone_core_cli_copy::ENGLISH)
}

fn identity_in(unit: &Unit, locale: &str) -> Result<DailyUnitIdentity, String> {
    unit.validate_in(locale)?;
    match unit {
        Unit::Daily { day, talent, facet } => {
            Ok(DailyUnitIdentity::new(day, talent, facet.clone()))
        }
        _ => Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.reprocess.retry.not.daily",
            &[],
        )),
    }
}

pub fn evidence(
    journal: &Path,
    unit: &Unit,
) -> Result<crate::daily_evidence::DailyEvidence, String> {
    evidence_in(journal, unit, solstone_core_cli_copy::ENGLISH)
}

fn evidence_in(
    journal: &Path,
    unit: &Unit,
    locale: &str,
) -> Result<crate::daily_evidence::DailyEvidence, String> {
    let (talents, apps) = crate::daily_coverage::package_roots_in(locale)?;
    evidence_with_roots_in(journal, unit, &talents, &apps, locale)
}

pub fn evidence_with_roots(
    journal: &Path,
    unit: &Unit,
    talents: &Path,
    apps: &Path,
) -> Result<crate::daily_evidence::DailyEvidence, String> {
    evidence_with_roots_in(
        journal,
        unit,
        talents,
        apps,
        solstone_core_cli_copy::ENGLISH,
    )
}

fn evidence_with_roots_in(
    journal: &Path,
    unit: &Unit,
    talents: &Path,
    apps: &Path,
    locale: &str,
) -> Result<crate::daily_evidence::DailyEvidence, String> {
    let id = identity_in(unit, locale)?;
    let configs = crate::daily_coverage::daily_configs_in(journal, talents, apps, locale)?;
    let config = configs.iter().find(|c| c.key == id.name).ok_or_else(|| {
        solstone_core_cli_copy::render_for(locale, "journal.cli.reprocess.retry.disabled", &[])
    })?;
    let today = crate::daily_coverage::local_day(journal, jiff::Timestamp::now());
    let day = if id.name == "daily_schedule" {
        &today
    } else {
        &id.day
    };
    crate::daily_evidence::compute_daily_evidence_cached(
        journal,
        day,
        &config.key,
        &config.metadata,
        &config.body,
        id.facet.as_deref(),
        None,
        &mut crate::daily_evidence::DayProjectionCache::new_in(journal, day, locale),
    )
}

/// Existing daily records already retain capped state beyond log retention.
/// Project the input under a fixed contract so upgrades grant no permission.
pub fn observe(journal: &Path, unit: &Unit) -> Result<Option<String>, String> {
    observe_checked(journal, unit, EndedDeferral::Keep, &|| Ok(()))
}

/// What to do with the hold of a review whose deferral has ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndedDeferral {
    /// The day's own run may take the review up again, so its hold ends.
    Release,
    /// The caller is acting on the hold itself, for the owner or a grant.
    Keep,
}

pub fn observe_checked(
    journal: &Path,
    unit: &Unit,
    ended: EndedDeferral,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Option<String>, String> {
    observe_using_checked(journal, unit, || evidence(journal, unit), ended, checkpoint)
}

/// Observe the same durable retry contract using the embedded host's packaged resources.
pub fn observe_with_roots_checked(
    journal: &Path,
    unit: &Unit,
    talents: &Path,
    apps: &Path,
    ended: EndedDeferral,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Option<String>, String> {
    observe_using_checked(
        journal,
        unit,
        || evidence_with_roots(journal, unit, talents, apps),
        ended,
        checkpoint,
    )
}

/// Ends the hold of a review whose deferral has ended, for a caller about to
/// stop at that hold. Whether it did.
///
/// A unit another process is running keeps its hold, and so does one with a
/// grant waiting for `input`: the retry runs that. The claim is dropped before
/// this returns, so the caller can reserve the unit.
pub fn release_ended_deferral_checked(
    journal: &Path,
    unit: &Unit,
    input: &str,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, String> {
    let id = identity(unit)?;
    let _claim = match solstone_core_journal_io::claim_daily_execution(journal, &id) {
        Ok(claim) => claim,
        Err(solstone_core_journal_io::DailyUnitError::Lock(_)) => return Ok(false),
        Err(error) => return Err(error.to_string()),
    };
    let record = solstone_core_journal_io::load_daily_unit_record(journal, &id)
        .map_err(|e| e.to_string())?;
    let held = super::read(journal, &unit.id()?)?.filter(|r| r.held);
    match (record, held) {
        (Some(record), Some(held)) => {
            end_deferral(journal, unit, &record, &held, input, checkpoint)
        }
        _ => Ok(false),
    }
}

/// The caller holds the unit's execution claim and read both records under it.
fn end_deferral(
    journal: &Path,
    unit: &Unit,
    record: &solstone_core_journal_io::DailyUnitRecord,
    held: &super::Record,
    input: &str,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<bool, String> {
    let today = crate::daily_coverage::local_day(journal, jiff::Timestamp::now());
    if !crate::daily_coverage::review_deferral_ended(record, &today, journal)
        || held.permission(input, super::DECLARED_FIXES).is_some()
    {
        return Ok(false);
    }
    super::reconcile_accepted_checked(journal, unit, checkpoint)?;
    Ok(true)
}

#[cfg(test)]
fn observe_using(
    journal: &Path,
    unit: &Unit,
    read_evidence: impl FnOnce() -> Result<crate::daily_evidence::DailyEvidence, String>,
) -> Result<Option<String>, String> {
    observe_using_checked(
        journal,
        unit,
        read_evidence,
        EndedDeferral::Keep,
        &|| Ok(()),
    )
}

fn observe_using_checked(
    journal: &Path,
    unit: &Unit,
    read_evidence: impl FnOnce() -> Result<crate::daily_evidence::DailyEvidence, String>,
    ended: EndedDeferral,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<Option<String>, String> {
    checkpoint()?;
    let id = identity(unit)?;
    let Some(observed) = solstone_core_journal_io::load_daily_unit_record(journal, &id)
        .map_err(|e| e.to_string())?
    else {
        return Ok(None);
    };
    if observed.status != DailyUnitStatus::Capped
        && !crate::daily_coverage::review_conflict_reprepares(&observed)
        && super::read(journal, &unit.id()?)?.is_none_or(|record| !record.held)
    {
        return Ok(None);
    }
    let _claim =
        solstone_core_journal_io::claim_daily_execution(journal, &id).map_err(|e| e.to_string())?;
    checkpoint()?;
    let Some(record) = solstone_core_journal_io::load_daily_unit_record(journal, &identity(unit)?)
        .map_err(|e| e.to_string())?
    else {
        return Ok(None);
    };
    let held = super::read(journal, &unit.id()?)?.filter(|r| r.held);
    let evidence = read_evidence()?;
    if record.status.is_terminal_success()
        || crate::daily_coverage::accepted_reuse(
            journal,
            &record,
            &evidence,
            crate::daily_coverage::local_now(journal, jiff::Timestamp::now()),
        )
        .is_some()
    {
        if held.is_some() {
            super::reconcile_accepted_checked(journal, unit, checkpoint)?;
        }
        return Ok(None);
    }
    let current = evidence.retry_revision_under(INPUT_CONTRACT);
    if ended == EndedDeferral::Release
        && let Some(held) = &held
        && end_deferral(journal, unit, &record, held, &current, checkpoint)?
    {
        return Ok(None);
    }
    // An entity review whose conflict its own run declines, and which a fresh
    // preparation can clear, waits on the owner the way a capped unit does, so
    // it is held for the same per-unit retry.
    let declined = || {
        crate::daily_coverage::review_conflict_reprepares(&record)
            && crate::daily_coverage::conflict_declined(
                &record,
                &evidence.revision,
                &evidence.contract,
                &crate::daily_coverage::local_day(journal, jiff::Timestamp::now()),
                journal,
            )
    };
    if record.has_uncommitted_started_receipt()
        || record.resuming_publication()
        || crate::daily_coverage::observation_inputs_changed(
            &record,
            &evidence.revision,
            &evidence.contract,
        )
        || (record.status != DailyUnitStatus::Capped && held.is_none() && !declined())
    {
        return Ok(None);
    }
    let baseline = if record.identity.name == "daily_schedule"
        || evidence.revision_under(&record.contract_digest) == record.evidence_revision
    {
        current.clone()
    } else {
        record.evidence_revision.clone()
    };
    let reason = held
        .as_ref()
        .map(|r| r.reason.as_str())
        .or(record.reason_code.as_deref())
        .unwrap_or("daily_failed");
    super::observe_held_checked(journal, unit, reason, &baseline, checkpoint)?;
    Ok(Some(current))
}

/// Check before either retry entry point observes or changes a hold.
pub fn check_activity(journal: &Path, unit: &Unit, locale: &str) -> Result<(), String> {
    let Unit::Daily { day, talent, facet } = unit else {
        return Ok(());
    };
    if let Some(facet) = facet {
        if crate::activity_state::muted_facets(journal).contains(facet) {
            return Err(solstone_core_window_catalog::strings(
                locale,
                "journal.window.health.retry.muted",
                [("facet", facet)],
            ));
        }
    } else if crate::daily_coverage::needs_active_facets(talent)
        && crate::activity_state::active_facets(journal, day)?.is_empty()
    {
        return Err(solstone_core_window_catalog::text(
            locale,
            "journal.window.health.retry.no.activity",
        ));
    }
    Ok(())
}

/// An explicit unit request also covers a failed unit before its ordinary cap,
/// and an entity review whose conflict a fresh preparation can clear. Other
/// conflicts, accepted output and uncertain owner actions retain their guards.
pub fn request(journal: &Path, unit: &Unit) -> Result<String, String> {
    request_in(journal, unit, solstone_core_cli_copy::ENGLISH)
}

pub fn request_in(journal: &Path, unit: &Unit, locale: &str) -> Result<String, String> {
    request_using(journal, unit, locale, || evidence_in(journal, unit, locale))
}

fn request_using(
    journal: &Path,
    unit: &Unit,
    locale: &str,
    read_evidence: impl FnOnce() -> Result<crate::daily_evidence::DailyEvidence, String>,
) -> Result<String, String> {
    use solstone_core_journal_io::DailyUnitReadError;
    let identity = identity_in(unit, locale)?;
    check_activity(journal, unit, locale)?;
    let record = solstone_core_journal_io::load_daily_unit_record_detailed(journal, &identity)
        .map_err(|error| match error {
            DailyUnitReadError::InvalidIdentity => solstone_core_cli_copy::render_for(
                locale,
                "journal.cli.reprocess.record.invalid",
                &[],
            ),
            DailyUnitReadError::Mismatch { path, found } => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.reprocess.record.mismatch",
                [
                    ("path", &path.display()),
                    ("expected", &format_args!("{identity:?}")),
                    ("found", &format_args!("{found:?}")),
                ],
            ),
            DailyUnitReadError::Io(cause) => solstone_core_cli_copy::display_for(
                locale,
                "journal.cli.reprocess.record.io",
                [("cause", &cause)],
            ),
        })?
        .ok_or_else(|| {
            solstone_core_cli_copy::render_for(locale, "journal.cli.reprocess.retry.missing", &[])
        })?;
    let retryable = matches!(
        record.status,
        DailyUnitStatus::Failed | DailyUnitStatus::Capped
    ) || crate::daily_coverage::review_conflict_reprepares(&record);
    if !retryable || record.has_uncommitted_started_receipt() || record.resuming_publication() {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.reprocess.retry.state",
            &[],
        ));
    }
    let evidence = read_evidence()?;
    if crate::daily_coverage::observation_inputs_changed(
        &record,
        &evidence.revision,
        &evidence.contract,
    ) {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.reprocess.retry.state",
            &[],
        ));
    }
    if crate::daily_coverage::accepted_reuse(
        journal,
        &record,
        &evidence,
        crate::daily_coverage::local_now(journal, jiff::Timestamp::now()),
    )
    .is_some()
    {
        return Err(solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.reprocess.retry.accepted",
            &[],
        ));
    }
    super::observe_held_checked_in(
        journal,
        unit,
        record.reason_code.as_deref().unwrap_or("daily_failed"),
        &evidence.retry_revision_under(INPUT_CONTRACT),
        &|| Ok(()),
        locale,
    )?;
    super::request_in(journal, unit, locale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use solstone_core_journal_io::{AcceptedDailyResult, DailyUnitRecord, save_daily_unit_record};

    #[test]
    fn accepted_frozen_briefing_reconciles_hold_without_permission() {
        let root = tempfile::tempdir().unwrap();
        let talents = root.path().join("talents");
        let apps = root.path().join("apps");
        std::fs::create_dir_all(&talents).unwrap();
        std::fs::create_dir_all(&apps).unwrap();
        std::fs::write(talents.join("morning_briefing.md"), "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"daily\",\"priority\":1,\"output\":\"md\",\"hook\":{\"pre\":\"morning_briefing\"}\n}\nA morning briefing.").unwrap();
        let unit = Unit::Daily {
            day: "19990101".into(),
            talent: "morning_briefing".into(),
            facet: None,
        };
        let evidence = evidence_with_roots(root.path(), &unit, &talents, &apps).unwrap();
        let mut record = DailyUnitRecord::new(
            identity(&unit).unwrap(),
            &evidence.revision,
            &evidence.contract,
        );
        record.status = DailyUnitStatus::Capped;
        record.accepted = Some(AcceptedDailyResult {
            evidence_revision: "earlier input".into(),
            contract_digest: "earlier contract".into(),
            status: DailyUnitStatus::CommittedNoOutput,
            packet_digest: Some("a".repeat(64)),
            generated_result: Some(serde_json::json!({"response":"done","output":"done"})),
            receipts: vec![],
            committed_at_ms: 1,
        });
        save_daily_unit_record(root.path(), &record).unwrap();
        super::super::observe_held(root.path(), &unit, "schema_invalid", "old").unwrap();
        super::super::request(root.path(), &unit).unwrap();
        assert!(
            observe_using(root.path(), &unit, || Ok(evidence))
                .unwrap()
                .is_none()
        );
        let ledger = super::super::read(root.path(), &unit.id().unwrap())
            .unwrap()
            .unwrap();
        assert!(!ledger.held);
        assert!(
            ledger.owner.is_some(),
            "reconciliation cannot erase a newer unconsumed request"
        );
        assert!(
            ledger.permission("changed", &[]).is_none(),
            "accepted output is not eligible work"
        );
    }

    /// An entity review that stopped on a conflict after committing some of its
    /// changes, as its record reads once the automatic retry is spent.
    fn stopped_review(
        root: &Path,
        kind: Option<&str>,
        receipts: &[(&str, &str)],
    ) -> (Unit, crate::daily_evidence::DailyEvidence) {
        let talents = root.join("talents");
        let apps = root.join("apps");
        std::fs::create_dir_all(&talents).unwrap();
        std::fs::create_dir_all(apps.join("entities/talent")).unwrap();
        std::fs::write(apps.join("entities/talent/entities_review.md"), "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"daily\",\"priority\":56,\"output\":\"json\",\"multi_facet\":true,\"hook\":{\"pre\":\"entities:entities_review\",\"post\":\"entities:entities_review\"}\n}\nReview entities.").unwrap();
        let unit = Unit::Daily {
            day: "19990101".into(),
            talent: "entities:entities_review".into(),
            facet: Some("work".into()),
        };
        let evidence = evidence_with_roots(root, &unit, &talents, &apps).unwrap();
        let mut record = DailyUnitRecord::new(
            identity(&unit).unwrap(),
            &evidence.revision,
            &evidence.contract,
        );
        record.status = DailyUnitStatus::Conflicting;
        record.reason_code = Some("daily_owner_conflict".into());
        record.owner_conflict_kind = kind.map(str::to_owned);
        record.failure_count = 2;
        record.receipts = receipts
            .iter()
            .map(|(action, state)| {
                serde_json::json!({"kind":"owner_action","action_id":action,"token":"t","state":state})
            })
            .collect();
        save_daily_unit_record(root, &record).unwrap();
        (unit, evidence)
    }

    /// The day before the owner's today.
    fn yesterday(root: &Path) -> String {
        let today = crate::daily_coverage::local_day(root, jiff::Timestamp::now());
        let today = solstone_core_time::parse_day(&today).unwrap();
        solstone_core_time::day_key(today.yesterday().unwrap())
    }

    /// A review whose conflict put it off yesterday, held as work discovery
    /// left it that day. `change` edits its record first. Returns the input its
    /// hold was made for.
    fn put_off_review(
        root: &Path,
        change: impl FnOnce(&mut DailyUnitRecord),
    ) -> (Unit, crate::daily_evidence::DailyEvidence, String) {
        let (unit, evidence) = stopped_review(root, Some("merge_proposals_changed"), &[]);
        let id = identity(&unit).unwrap();
        let mut record = solstone_core_journal_io::load_daily_unit_record(root, &id)
            .unwrap()
            .unwrap();
        record.attempt_day = Some(yesterday(root));
        change(&mut record);
        save_daily_unit_record(root, &record).unwrap();
        let input = evidence.retry_revision_under(INPUT_CONTRACT);
        super::super::observe_held(root, &unit, "daily_owner_conflict", &input).unwrap();
        (unit, evidence, input)
    }

    fn held(root: &Path, unit: &Unit) -> bool {
        super::super::read(root, &unit.id().unwrap())
            .unwrap()
            .unwrap()
            .held
    }

    fn discover(
        root: &Path,
        unit: &Unit,
        evidence: &crate::daily_evidence::DailyEvidence,
    ) -> Option<String> {
        let read = || Ok(evidence.clone());
        observe_using_checked(root, unit, read, EndedDeferral::Release, &|| Ok(())).unwrap()
    }

    fn run_reaches_hold(root: &Path, unit: &Unit, input: &str) -> bool {
        release_ended_deferral_checked(root, unit, input, &|| Ok(())).unwrap()
    }

    /// Discovery and the day's own run end the hold of a review put off until
    /// today, and of nothing else.
    #[test]
    fn only_a_review_put_off_until_today_loses_its_hold() {
        type Change =
            Box<dyn Fn(&mut DailyUnitRecord, &str, &crate::daily_evidence::DailyEvidence)>;
        let cases: [(&str, bool, Change); 11] = [
            ("put off yesterday", true, Box::new(|_, _, _| {})),
            (
                "put off yesterday by an owner's retry",
                true,
                Box::new(|record, _, _| record.failure_count = 1),
            ),
            (
                "an earlier version's record, last written long ago",
                true,
                Box::new(|record, _, _| {
                    record.attempt_day = None;
                    record.updated_at_ms = 1_000;
                }),
            ),
            (
                "an earlier version's record, written today",
                false,
                Box::new(|record, _, _| {
                    record.attempt_day = None;
                    record.updated_at_ms = jiff::Timestamp::now().as_millisecond();
                }),
            ),
            (
                "put off today",
                false,
                Box::new(|record, today, _| record.attempt_day = Some(today.into())),
            ),
            (
                "put off today, under an earlier prompt",
                false,
                Box::new(|record, today, evidence| {
                    record.attempt_day = Some(today.into());
                    record.contract_digest = "earlier contract".into();
                    record.evidence_revision = evidence.revision_under("earlier contract");
                }),
            ),
            (
                "a day that can't be read",
                false,
                Box::new(|record, _, _| record.attempt_day = Some("some day".into())),
            ),
            (
                "a conflict that waits for the owner",
                false,
                Box::new(|record, _, _| record.owner_conflict_kind = Some("alias_claimed".into())),
            ),
            (
                "a write that may have landed",
                false,
                Box::new(|record, _, _| {
                    record.receipts = vec![
                        serde_json::json!({"kind":"owner_action","action_id":"0:a","token":"t","state":"started"}),
                    ];
                }),
            ),
            (
                "a capped unit",
                false,
                Box::new(|record, _, _| record.status = DailyUnitStatus::Capped),
            ),
            (
                "a capped unit, under an earlier prompt",
                false,
                Box::new(|record, _, evidence| {
                    record.status = DailyUnitStatus::Capped;
                    record.contract_digest = "earlier contract".into();
                    record.evidence_revision = evidence.revision_under("earlier contract");
                }),
            ),
        ];
        for (case, ends, change) in cases {
            for by_discovery in [true, false] {
                let dir = tempfile::tempdir().unwrap();
                let root = dir.path();
                let today = crate::daily_coverage::local_day(root, jiff::Timestamp::now());
                let mut before = None;
                let (unit, evidence, input) = {
                    let (_, evidence) = stopped_review(root, Some("merge_proposals_changed"), &[]);
                    put_off_review(root, |record| {
                        change(record, &today, &evidence);
                        before = Some(record.clone());
                    })
                };
                if by_discovery {
                    let owed = discover(root, &unit, &evidence);
                    assert!(!ends || owed.is_none(), "{case}");
                } else {
                    assert_eq!(run_reaches_hold(root, &unit, &input), ends, "{case}");
                }
                assert_eq!(
                    held(root, &unit),
                    !ends,
                    "{case}, discovery: {by_discovery}"
                );
                let record = solstone_core_journal_io::load_daily_unit_record(
                    root,
                    &identity(&unit).unwrap(),
                )
                .unwrap();
                assert_eq!(
                    record, before,
                    "{case}: the review's own record is untouched"
                );
            }
        }
    }

    #[test]
    fn a_waiting_grant_keeps_the_hold_and_a_used_one_is_not_granted_again() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let (unit, evidence, input) = put_off_review(root, |_| {});
        // The owner presses retry the next morning, before discovery has run.
        let seen = observe_using(root, &unit, || Ok(evidence.clone())).unwrap();
        assert_eq!(seen.as_ref(), Some(&input));
        request_using(root, &unit, solstone_core_cli_copy::ENGLISH, || {
            Ok(evidence.clone())
        })
        .unwrap();
        let ledger = || {
            super::super::read(root, &unit.id().unwrap())
                .unwrap()
                .unwrap()
        };
        let grant = ledger()
            .permission(&input, super::super::DECLARED_FIXES)
            .unwrap();
        assert!(grant.cause.starts_with("owner:"));
        assert_eq!(discover(root, &unit, &evidence).as_ref(), Some(&input));
        assert!(!run_reaches_hold(root, &unit, &input));
        assert!(held(root, &unit));

        // That retry ran and conflicted, and the day it was put off to is here.
        super::super::consume(
            root,
            &unit,
            &grant,
            "daily_owner_conflict",
            &input,
            super::super::DECLARED_FIXES,
        )
        .unwrap();
        assert!(run_reaches_hold(root, &unit, &input));
        let released = ledger();
        assert_eq!((released.held, &released.attempt), (false, &None));
        super::super::observe_held(root, &unit, "daily_owner_conflict", &input).unwrap();
        assert!(
            ledger()
                .permission(&input, super::super::DECLARED_FIXES)
                .is_none()
        );
    }

    #[test]
    fn a_hold_is_judged_by_the_record_read_under_the_execution_claim() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let (unit, evidence, input) = put_off_review(root, |_| {});
        let id = identity(&unit).unwrap();
        let running = solstone_core_journal_io::claim_daily_execution(root, &id).unwrap();
        assert!(!run_reaches_hold(root, &unit, &input));
        assert!(held(root, &unit));
        drop(running);

        // It ran again today between the first look and the claim.
        let looks = std::cell::Cell::new(0);
        let read = || Ok(evidence.clone());
        observe_using_checked(root, &unit, read, EndedDeferral::Release, &|| {
            looks.set(looks.get() + 1);
            if looks.get() == 2 {
                let mut record = solstone_core_journal_io::load_daily_unit_record(root, &id)
                    .unwrap()
                    .unwrap();
                record.attempt_day = Some(crate::daily_coverage::local_day(
                    root,
                    jiff::Timestamp::now(),
                ));
                save_daily_unit_record(root, &record).unwrap();
            }
            Ok(())
        })
        .unwrap();
        assert!(looks.get() >= 2);
        assert!(held(root, &unit));
    }

    #[test]
    fn muted_review_refuses_retry_without_a_grant() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let (unit, evidence) = stopped_review(root, Some("alias_claimed"), &[]);
        std::fs::create_dir_all(root.join("facets/work")).unwrap();
        let facet = root.join("facets/work/facet.json");
        let retry = || {
            request_using(root, &unit, solstone_core_cli_copy::ENGLISH, || {
                Ok(evidence.clone())
            })
        };
        std::fs::write(&facet, r#"{"name":"work","muted":true}"#).unwrap();
        assert!(retry().is_err());
        assert!(
            super::super::read(root, &unit.id().unwrap())
                .unwrap()
                .is_none()
        );
        std::fs::write(&facet, r#"{"name":"work"}"#).unwrap();
        retry().unwrap();
        assert!(
            super::super::read(root, &unit.id().unwrap())
                .unwrap()
                .is_some()
        );
    }

    #[test]
    fn an_owner_request_retries_a_review_stopped_before_its_conflicting_write() {
        let root = tempfile::tempdir().unwrap();
        let (unit, evidence) = stopped_review(
            root.path(),
            Some("alias_claimed"),
            &[("0:a", "committed"), ("1:b", "committed")],
        );
        let input = evidence.retry_revision_under(INPUT_CONTRACT);
        request_using(root.path(), &unit, solstone_core_cli_copy::ENGLISH, || {
            Ok(evidence.clone())
        })
        .unwrap();
        let ledger = super::super::read(root.path(), &unit.id().unwrap())
            .unwrap()
            .unwrap();
        assert!(ledger.held);
        assert_eq!(ledger.reason, "daily_owner_conflict");
        let grant = ledger.permission(&input, &[]).unwrap();
        assert!(grant.cause.starts_with("owner:"), "{grant:?}");
    }

    #[test]
    fn a_review_conflict_that_may_have_started_a_write_still_refuses() {
        for (kind, receipts) in [
            // A change that started and never confirmed may be half applied.
            (
                Some("alias_claimed"),
                &[("0:a", "committed"), ("1:b", "started")][..],
            ),
            // A conflict outside the known pre-write kinds keeps its guard.
            (None, &[("0:a", "committed")][..]),
        ] {
            let root = tempfile::tempdir().unwrap();
            let (unit, evidence) = stopped_review(root.path(), kind, receipts);
            let error = request_using(root.path(), &unit, solstone_core_cli_copy::ENGLISH, || {
                Ok(evidence)
            })
            .unwrap_err();
            assert_eq!(
                error,
                "this daily unit cannot be retried without resolving its current state"
            );
            assert!(
                super::super::read(root.path(), &unit.id().unwrap())
                    .unwrap()
                    .is_none()
            );
        }
    }
}
