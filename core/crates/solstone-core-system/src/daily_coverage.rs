// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError, TryLockError};

use crate::daily_evidence::{DailyEvidence, DailyEvidencePass, DayProjectionCache};
use jiff::Timestamp;
use jiff::civil::{DateTime, Time};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use solstone_core_journal_io::{DailyUnitIdentity, DailyUnitStatus, observe_daily_unit_record};
use solstone_core_talent_config::{
    TalentConfig, TalentFilter, load_talent_configs_in, read_talent_overrides_checked,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverageState {
    Current,
    CurrentDegraded,
    Outstanding,
    HistoricalUnverified,
    Unreadable,
}
impl CoverageState {
    /// An accepted result exists for the evidence that was observed.
    ///
    /// This is the publication question: may this unit's day certify, and did
    /// an attempt actually finish.  ⛔ It is not the question a backlog, a
    /// pending count or a reconciler is asking — those want [`Self::is_owed`].
    pub fn is_current(self) -> bool {
        matches!(self, Self::Current | Self::CurrentDegraded)
    }

    /// The owner is missing an output they should have.
    ///
    /// Unsupported evidence contracts stay unverified; an absent accepted
    /// record is outstanding regardless of reconciliation bookkeeping.
    pub fn is_owed(self) -> bool {
        matches!(self, Self::Outstanding | Self::Unreadable)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UnitCoverage {
    pub identity: DailyUnitIdentity,
    pub evidence_revision: String,
    pub contract_digest: String,
    pub state: CoverageState,
    pub reason_code: Option<String>,
    /// Set when the unit is current by an accepted result made under an earlier
    /// revision that it deliberately keeps ([`AcceptedReuse`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub earlier_version: Option<AcceptedReuse>,
    /// Why an owed unit is owed: `never_made`, `evidence_changed`,
    /// `contract_changed`, `retry`, `unconfirmed_write` or `conflict`.  Lets a release state what it would
    /// regenerate before it is installed (`journal reprocess --owed`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owed_by: Option<String>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DailyCoverage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maintenance: Option<UnitCoverage>,
    pub day: String,
    pub as_of_ms: i64,
    pub state: CoverageState,
    pub units: Vec<UnitCoverage>,
}

pub fn package_roots() -> Result<(PathBuf, PathBuf), String> {
    package_roots_in(solstone_core_cli_copy::ENGLISH)
}

pub fn package_roots_in(locale: &str) -> Result<(PathBuf, PathBuf), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let directory = exe.parent().ok_or_else(|| {
        solstone_core_cli_copy::render_for(
            locale,
            "journal.cli.doctor.package.executable.parent",
            &[],
        )
    })?;
    let root = solstone_core_journal::resolve_installation_root_from_executable_dir(directory)
        .ok_or_else(|| solstone_core_journal::describe_package_roots_miss_in(directory, locale))?;
    Ok((root.join("solstone/talent"), root.join("solstone/apps")))
}

/// The owner's day (`YYYYMMDD`) at `now`, in the journal's owner zone.
pub fn local_day(journal: &Path, now: Timestamp) -> String {
    solstone_core_time::day_key(local_now(journal, now).date())
}

/// Whether `day` (`YYYYMMDD`) is over for the owner at `now`. Today and any
/// later date are not.
pub fn is_past_day(journal: &Path, day: &str, now: Timestamp) -> bool {
    day < local_day(journal, now).as_str()
}

/// The first owner-local day admitted by a registered input policy.
///
/// That day is the owner's calendar date at `now`, minus
/// the policy lookback. The chronicle is not scanned.
pub fn daily_input_since_day(
    now: Timestamp,
    zone: &solstone_core_journal_config::TimeZone,
    lookback_closed_days: i64,
) -> String {
    let since = now
        .to_zoned_datetime(zone.clone())
        .date()
        .checked_sub(jiff::Span::new().days(lookback_closed_days))
        .expect("a calendar date minus the registered lookback");
    solstone_core_time::day_key(since)
}

/// Initialize registered input cutoffs before automatic or explicit coverage.
/// Reads remain pure; this coordinator delegates persistence to the config owner.
pub fn activate_daily_inputs(journal: &Path, now: Timestamp) -> Result<(), String> {
    activate_daily_inputs_checked(journal, now, &|| Ok(()))
}

pub fn activate_daily_inputs_checked(
    journal: &Path,
    now: Timestamp,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<(), String> {
    checkpoint()?;
    let zone = solstone_core_journal_config::owner_zone(journal);
    for input in crate::daily_evidence::DAILY_INPUTS {
        let day = daily_input_since_day(now, &zone, input.lookback_closed_days);
        solstone_core_journal_config_write::insert_daily_input_since_checked(
            journal,
            input.id,
            input.version,
            &day,
            checkpoint,
        )
        .map_err(|error| error.to_string())?;
    }
    Ok(())
}

/// The owner's wall-clock time at `now`, in the journal's owner zone.
pub fn local_now(journal: &Path, now: Timestamp) -> DateTime {
    now.to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
        .datetime()
}

/// The hour of the owner's day at which a morning briefing's morning is over.
pub const BRIEFING_MORNING_ENDS_HOUR: u32 = 12;

/// Daily talents that no longer ship. Their old unit records and held retries
/// stay on disk, but nothing owes, shows or reruns them.
pub const RETIRED_DAILY_TALENTS: &[&str] = &["schedule", "daily_schedule"];

pub fn daily_configs(
    journal: &Path,
    talent: &Path,
    apps: &Path,
) -> Result<Vec<TalentConfig>, String> {
    daily_configs_in(journal, talent, apps, solstone_core_cli_copy::ENGLISH)
}
pub(crate) fn daily_configs_in(
    journal: &Path,
    talent: &Path,
    apps: &Path,
    locale: &str,
) -> Result<Vec<TalentConfig>, String> {
    let overrides = read_talent_overrides_checked(journal).map_err(|path| {
        solstone_core_cli_copy::display_for(
            locale,
            "journal.cli.reprocess.talent.overrides",
            [("path", &path.display())],
        )
    })?;
    load_talent_configs_in(
        locale,
        talent,
        apps,
        overrides.as_ref(),
        TalentFilter {
            r#type: None,
            schedule: Some("daily"),
            include_disabled: false,
        },
    )
}

/// Orders whole-day coverage reads within this process: at most one runs at a time.
///
/// A coverage read is the heaviest allocation and free churn the supervisor does, and
/// each of the three known allocator aborts had two of them overlapping (the tick
/// thread's catch-up drain and a queue worker's completion check). The lock guards no
/// data; it only orders reads, so a poisoned lock is recovered.
///
/// It is a leaf lock. Nothing is acquired while it is held, so a holder never waits for
/// another lock. It is taken while holding the catch-up ledger lock (startup
/// reconciliation), and it must never be held while taking the ledger or
/// queue-state locks. The acquire blocks with no timeout: callers read an `Err` from a
/// coverage read as "not complete", so a timeout would record a finished catch-up as a
/// failed one.
static COVERAGE_READ: Mutex<()> = Mutex::new(());

/// Takes `lock` for one coverage read of `day`. A read that finds another in flight says
/// so before it waits, outside the lock, so a holder that never lets go shows as waiters'
/// lines. A poisoned lock is taken over: it guards nothing.
fn acquire_coverage_read<'a>(lock: &'a Mutex<()>, day: &str) -> MutexGuard<'a, ()> {
    match lock.try_lock() {
        Ok(guard) => guard,
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Err(TryLockError::WouldBlock) => {
            eprintln!("coverage read of {day} is waiting behind another coverage read");
            lock.lock().unwrap_or_else(PoisonError::into_inner)
        }
    }
}

/// How many of the most recent closed days a contract change re-owes.
///
/// A contract is a talent's prompt, schema and templates, every facet
/// declaration and the active model.  By operator approval (2026-09-30), a change to it
/// re-derives the open day and the last seven closed days; older closed days
/// keep what they have, marked as made with an earlier version, and are
/// re-derived only when their own evidence changes or the owner asks
/// (`--from-scratch`).
pub const CONTRACT_REOWE_CLOSED_DAYS: i64 = 7;

/// An automatic Experience over this many activities, or spanning more than
/// [`OVERSIZED_EXPERIENCE_HOURS`], is larger than detection makes one, and its
/// day is detected again rather than keeping an earlier-contract result.
pub const OVERSIZED_EXPERIENCE_ACTIVITIES: usize = 15;
/// See [`OVERSIZED_EXPERIENCE_ACTIVITIES`].
pub const OVERSIZED_EXPERIENCE_HOURS: i64 = 12;

/// Why an accepted result that does not match the current revision still counts.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AcceptedReuse {
    /// A morning briefing whose morning has passed.  By operator approval (2026-09-30), it is
    /// a record of what the owner was told that morning and is never
    /// regenerated on its own, whatever changes later.
    FrozenBriefing,
    /// The same evidence under an older contract, on a closed day older than
    /// [`CONTRACT_REOWE_CLOSED_DAYS`].
    EarlierContract,
    /// Historical backfill arrived on a closed day older than
    /// [`CONTRACT_REOWE_CLOSED_DAYS`] (or in its lookback window) that already
    /// held an accepted output; historical span consolidation handles entities
    /// without re-running daily models over already-closed history.
    HistoricalBackfill,
}

/// Whether `record` answers for this unit at `now`, the owner's wall-clock
/// time.  `None` means it is owed.
///
/// `Some(None)` is an exact match on evidence and contract; `Some(Some(_))` is
/// an accepted result kept on purpose.  Either stands whatever became of its
/// files.  ⛔ Every reader that decides reuse goes through this --
/// the coverage reader and the run's own skip must never disagree, or a day
/// reads current while its run regenerates it.
///
/// A past briefing is not frozen while an owner ask on its day thaws it
/// ([`crate::owner_ask::thawed`]). [`unrecorded_briefing_kept`] asks the same
/// for a past briefing with no accepted result.
pub fn accepted_reuse(
    journal: &Path,
    record: &solstone_core_journal_io::DailyUnitRecord,
    evidence: &DailyEvidence,
    now: DateTime,
) -> Option<Option<AcceptedReuse>> {
    if record.evidence_revision == solstone_core_journal_io::OWNER_REPROCESS_SENTINEL
        && record.contract_digest == solstone_core_journal_io::OWNER_REPROCESS_SENTINEL
    {
        return None;
    }
    if record.status.is_terminal_success()
        && record.is_reusable_for(&evidence.revision, &evidence.contract)
    {
        return Some(None);
    }
    // The global maintenance unit is keyed on today's window, never a closed day.
    if record.identity.name == "daily_schedule" {
        return None;
    }
    // What is kept is the accepted result, whatever a later attempt did: a
    // failed or interrupted re-run of a past briefing must not unfreeze it.
    // ⛔ But a conflict with the owner, or a write that may have landed, is
    // never kept -- it surfaces as owed.
    if record.status == DailyUnitStatus::Conflicting
        || record.has_uncommitted_started_receipt()
        || record.resuming_publication()
    {
        return None;
    }
    let accepted = record.accepted.as_ref()?;
    if !accepted.status.is_terminal_success() || !accepted.has_valid_proof() {
        return None;
    }
    // A newer attempt that already committed some of its owner writes must
    // resume; keeping the older result would strand what it published.
    let landed = |receipt: &Value| {
        receipt.get("kind").and_then(Value::as_str) == Some("owner_action")
            && !accepted.receipts.contains(receipt)
    };
    if !record.status.is_terminal_success() && record.receipts.iter().any(landed) {
        return None;
    }
    // Nothing has changed since the accepted result: a newer attempt for this
    // same revision (pending, capped, retried) governs, as it always has.
    if accepted.evidence_revision == evidence.revision
        && accepted.contract_digest == evidence.contract
    {
        return None;
    }
    let day = solstone_core_time::parse_day(&record.identity.day)?;
    let today = now.date();
    if record.identity.name == "morning_briefing"
        && briefing_morning_is_over(&record.identity.day, now)
    {
        if crate::owner_ask::thawed(journal, &record.identity.day) {
            return None;
        }
        return Some(Some(AcceptedReuse::FrozenBriefing));
    }
    // Experience detection made under an earlier contract is not kept on a day
    // still holding an untouched automatic Experience larger than detection now
    // makes one: that day is detected once more, which replaces it.
    if HISTORICAL_EXPERIENCE_DAILY_TALENTS.contains(&record.identity.name.as_str())
        && solstone_core_facets::day_holds_oversized_auto_experience(
            journal,
            &record.identity.day,
            OVERSIZED_EXPERIENCE_ACTIVITIES,
            OVERSIZED_EXPERIENCE_HOURS,
        )
    {
        return None;
    }
    if day < today - jiff::Span::new().days(CONTRACT_REOWE_CLOSED_DAYS)
        && evidence.revision_under(&accepted.contract_digest) == accepted.evidence_revision
    {
        return Some(Some(AcceptedReuse::EarlierContract));
    }
    if day < today - jiff::Span::new().days(CONTRACT_REOWE_CLOSED_DAYS)
        && is_historical_backfill_skipped_daily(&record.identity.name)
        && !crate::owner_ask::thawed(journal, &record.identity.day)
        && crate::daily_evidence::evidence_day_offsets(&record.identity.name)
            .into_iter()
            .filter_map(|offset| day.checked_add(jiff::Span::new().days(offset)).ok())
            .any(|d| {
                let d_key = solstone_core_time::day_key(d);
                solstone_core_segment::day_holds_historical_backfill(journal, &d_key)
            })
    {
        return Some(Some(AcceptedReuse::HistoricalBackfill));
    }
    None
}

/// The briefing for day D is presented on the morning of D+1, and its morning
/// is over at noon.
fn briefing_morning_is_over(day: &str, now: DateTime) -> bool {
    solstone_core_time::parse_day(day)
        .and_then(|day| day.tomorrow().ok())
        .zip(
            i8::try_from(BRIEFING_MORNING_ENDS_HOUR)
                .ok()
                .and_then(|hour| Time::new(hour, 0, 0, 0).ok()),
        )
        .is_some_and(|(next, noon)| now >= next.to_datetime(noon))
}

/// Whether the day's briefing is there as a file. Only a file that isn't there
/// is absent: one that can't be looked at must not be taken for none.
fn briefing_file(journal: &Path, day: &str) -> Result<bool, String> {
    let path = journal
        .join("chronicle")
        .join(day)
        .join("talents/morning_briefing.json");
    match std::fs::metadata(&path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

/// Whether `day` has a past briefing that no accepted result stands for, and
/// that is kept as it is at `now`, the owner's wall-clock time: one written
/// before results were recorded, also when a later run failed or stopped
/// without writing anything. [`accepted_reuse`] answers for the others.
///
/// ⛔ The coverage reader and the day's own run both ask here, so a briefing
/// that reads current is never written over. An owner's thaw still writes it
/// again. So does an open request for the day after a run that failed here:
/// that may be the owner's rebuild, still to finish. With no record nothing
/// was tried here, and a request to finish the day keeps the briefing, as it
/// keeps one with an accepted result.
///
/// # Errors
///
/// When it can't be told whether the briefing is there.
pub fn unrecorded_briefing_kept(
    journal: &Path,
    identity: &DailyUnitIdentity,
    record: Option<&solstone_core_journal_io::DailyUnitRecord>,
    now: DateTime,
) -> Result<bool, String> {
    if identity.name != "morning_briefing" || !briefing_morning_is_over(&identity.day, now) {
        return Ok(false);
    }
    let left_nothing = |record: &solstone_core_journal_io::DailyUnitRecord| {
        record.accepted.is_none()
            && !record.status.is_terminal_success()
            && !matches!(
                record.status,
                DailyUnitStatus::Conflicting | DailyUnitStatus::Capped
            )
            && record.evidence_revision != solstone_core_journal_io::OWNER_REPROCESS_SENTINEL
            && !record.resuming_publication()
            && !record
                .receipts
                .iter()
                .any(|receipt| receipt["kind"] == "owner_action")
            // A rebuild the owner asked for that failed here is still to run.
            && !crate::work_intent::read(journal)
                .is_ok_and(|asked| asked.contains_key(&identity.day))
    };
    if !record.is_none_or(left_nothing) || !briefing_file(journal, &identity.day)? {
        return Ok(false);
    }
    Ok(!crate::owner_ask::thawed(journal, &identity.day))
}

pub fn read_daily_coverage(journal: &Path, day: &str) -> Result<DailyCoverage, String> {
    read_daily_coverage_in(journal, day, solstone_core_cli_copy::ENGLISH)
}

pub fn read_daily_coverage_in(
    journal: &Path,
    day: &str,
    locale: &str,
) -> Result<DailyCoverage, String> {
    let (talent, apps) = package_roots_in(locale)?;
    read_daily_coverage_with_cache(
        journal,
        day,
        &talent,
        &apps,
        &mut DayProjectionCache::new_in(journal, day, locale),
        locale,
    )
}

pub fn read_daily_coverage_with_roots(
    journal: &Path,
    day: &str,
    talent: &Path,
    apps: &Path,
) -> Result<DailyCoverage, String> {
    read_daily_coverage_with_roots_in(journal, day, talent, apps, solstone_core_cli_copy::ENGLISH)
}

pub fn read_daily_coverage_with_roots_in(
    journal: &Path,
    day: &str,
    talent: &Path,
    apps: &Path,
    locale: &str,
) -> Result<DailyCoverage, String> {
    read_daily_coverage_with_cache(
        journal,
        day,
        talent,
        apps,
        &mut DayProjectionCache::new_in(journal, day, locale),
        locale,
    )
}

/// Pass-scoped coverage context reused across all days of one discovery pass.
pub struct DailyCoveragePass {
    configs: Vec<TalentConfig>,
    facets: Vec<String>,
    locale: String,
    zone: solstone_core_journal_config::TimeZone,
    evidence: DailyEvidencePass,
}

impl DailyCoveragePass {
    pub fn load(journal: &Path) -> Result<Self, String> {
        Self::load_in(journal, solstone_core_cli_copy::ENGLISH)
    }

    pub fn load_in(journal: &Path, locale: &str) -> Result<Self, String> {
        let (talent, apps) = package_roots_in(locale)?;
        Self::load_with_roots_in(journal, &talent, &apps, locale)
    }

    pub fn load_with_roots(journal: &Path, talent: &Path, apps: &Path) -> Result<Self, String> {
        Self::load_with_roots_in(journal, talent, apps, solstone_core_cli_copy::ENGLISH)
    }

    pub fn load_with_roots_in(
        journal: &Path,
        talent: &Path,
        apps: &Path,
        locale: &str,
    ) -> Result<Self, String> {
        let configs = daily_configs_in(journal, talent, apps, locale)?;
        let facets =
            solstone_core_facets::list_declared_facet_names(journal).map_err(|e| e.to_string())?;
        let zone = solstone_core_journal_config::owner_zone(journal);
        let evidence = DailyEvidencePass::load_in(journal, locale);
        Ok(Self {
            configs,
            facets,
            locale: locale.to_owned(),
            zone,
            evidence,
        })
    }

    /// The shared inputs to a day's coverage. Use the same effective contract
    /// (including packaged schemas, templates, model and facet declarations)
    /// as a unit read. A malformed unit remains a day-scoped diagnostic.
    pub fn configuration_revision(&self, journal: &Path) -> Result<u64, String> {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let mut digest = DefaultHasher::new();
        let settings = solstone_core_journal_config::read_journal_config(journal)
            .map_err(|error| error.to_string())?
            .config
            .unwrap_or_default();
        settings.get("daily_inputs").hash(&mut digest);
        settings
            .get("identity")
            .and_then(|identity| identity.get("timezone"))
            .hash(&mut digest);
        for config in &self.configs {
            config.key.hash(&mut digest);
            crate::daily_evidence::compute_contract_digest(
                journal,
                &config.key,
                &config.metadata,
                &config.body,
                None,
                None,
            )
            .hash(&mut digest);
        }
        Ok(digest.finish())
    }

    pub fn read_day(&self, journal: &Path, day: &str) -> Result<DailyCoverage, String> {
        self.read_day_for_discovery(journal, day)?
            .require_readable()
    }

    /// Keep the valid units available to finish an interrupted publication.
    /// The ordinary readers still reject the whole day on a unit read error.
    pub fn read_day_for_discovery(
        &self,
        journal: &Path,
        day: &str,
    ) -> Result<DailyCoverage, String> {
        read_daily_coverage_core(
            journal,
            day,
            &self.configs,
            &self.facets,
            &mut DayProjectionCache::new_in(journal, day, &self.locale),
            &self.locale,
            Some(&self.zone),
            Some(&self.evidence),
        )
    }
}

/// One coverage read of `day`, sharing one whole-day source projection across its units.
fn read_daily_coverage_with_cache(
    journal: &Path,
    day: &str,
    talent: &Path,
    apps: &Path,
    cache: &mut DayProjectionCache,
    locale: &str,
) -> Result<DailyCoverage, String> {
    // Held for the whole read, and taken before any of its work. The lock is not
    // reentrant, so nothing called from here may take it. `read_unit_coverage` reads one
    // unit and doesn't take it.
    let _one_read_at_a_time = acquire_coverage_read(&COVERAGE_READ, day);
    let configs = daily_configs_in(journal, talent, apps, locale)?;
    let facets =
        solstone_core_facets::list_declared_facet_names(journal).map_err(|e| e.to_string())?;
    read_daily_coverage_unlocked(journal, day, &configs, &facets, cache, locale, None, None)?
        .require_readable()
}

impl DailyCoverage {
    fn require_readable(self) -> Result<Self, String> {
        if let Some(unit) = self
            .units
            .iter()
            .find(|u| u.state == CoverageState::Unreadable)
        {
            return Err(unit
                .reason_code
                .clone()
                .unwrap_or_else(|| "daily coverage is unreadable".into()));
        }
        Ok(self)
    }
}

#[allow(clippy::too_many_arguments)]
fn read_daily_coverage_core(
    journal: &Path,
    day: &str,
    configs: &[TalentConfig],
    facets: &[String],
    cache: &mut DayProjectionCache,
    locale: &str,
    zone: Option<&solstone_core_journal_config::TimeZone>,
    evidence_pass: Option<&DailyEvidencePass>,
) -> Result<DailyCoverage, String> {
    let _one_read_at_a_time = acquire_coverage_read(&COVERAGE_READ, day);
    read_daily_coverage_unlocked(
        journal,
        day,
        configs,
        facets,
        cache,
        locale,
        zone,
        evidence_pass,
    )
}

/// The day-wide experience pass needs at least one active facet.
pub fn needs_active_facets(talent: &str) -> bool {
    talent == "experiences_detect"
}

#[allow(clippy::too_many_arguments)]
fn read_daily_coverage_unlocked(
    journal: &Path,
    day: &str,
    configs: &[TalentConfig],
    facets: &[String],
    cache: &mut DayProjectionCache,
    locale: &str,
    zone: Option<&solstone_core_journal_config::TimeZone>,
    evidence_pass: Option<&DailyEvidencePass>,
) -> Result<DailyCoverage, String> {
    let (active, non_historical_active) =
        crate::activity_state::active_facets_with_non_historical_checked_in(journal, day, locale)?;
    let now_ts = Timestamp::now();
    let now_dt = match zone {
        Some(zone) => now_ts.to_zoned_datetime(zone.clone()).datetime(),
        None => local_now(journal, now_ts),
    };
    let today = solstone_core_time::day_key(now_dt.date());
    let mut backfill_only: Option<bool> = None;
    let mut is_backfill_only = || -> bool {
        *backfill_only.get_or_insert_with(|| {
            solstone_core_segment::day_holds_only_backfill_streams(journal, day)
        })
    };
    let unreadable = |name: &str, facet: Option<&str>, reason: String| UnitCoverage {
        identity: DailyUnitIdentity::new(day, name, facet.map(str::to_owned)),
        evidence_revision: String::new(),
        contract_digest: String::new(),
        state: CoverageState::Unreadable,
        reason_code: Some(reason),
        earlier_version: None,
        owed_by: None,
    };
    let mut units = Vec::new();
    for config in configs {
        if config.metadata.get("multi_facet") == Some(&Value::Bool(true)) {
            for facet in facets {
                if config.metadata.get("always") != Some(&Value::Bool(true))
                    && !active.contains(facet)
                {
                    continue;
                }
                let facet_historical_only =
                    active.contains(facet) && !non_historical_active.contains(facet);
                units.push(
                    read_unit_coverage_cached_with_backfill(
                        journal,
                        day,
                        &today,
                        now_dt,
                        config,
                        Some(facet),
                        cache,
                        evidence_pass,
                        &mut is_backfill_only,
                        &mut || facet_historical_only,
                    )
                    .unwrap_or_else(|e| unreadable(&config.key, Some(facet), e)),
                );
            }
        } else {
            if config.key == "morning_briefing"
                && !morning_briefing_applies_with_backfill(
                    journal,
                    day,
                    &today,
                    &mut is_backfill_only,
                )
            {
                continue;
            }
            if needs_active_facets(&config.key) && active.is_empty() {
                continue;
            }
            let day_facets_historical_only = !active.is_empty() && non_historical_active.is_empty();
            units.push(
                read_unit_coverage_cached_with_backfill(
                    journal,
                    day,
                    &today,
                    now_dt,
                    config,
                    None,
                    cache,
                    evidence_pass,
                    &mut is_backfill_only,
                    &mut || day_facets_historical_only,
                )
                .unwrap_or_else(|e| unreadable(&config.key, None, e)),
            );
        }
    }
    let state = if units.iter().any(|u| u.state == CoverageState::Unreadable) {
        CoverageState::Unreadable
    } else if units.iter().any(|u| u.state == CoverageState::Outstanding) {
        CoverageState::Outstanding
    } else if units
        .iter()
        .any(|u| u.state == CoverageState::HistoricalUnverified)
    {
        CoverageState::HistoricalUnverified
    } else if units
        .iter()
        .any(|u| u.state == CoverageState::CurrentDegraded)
    {
        CoverageState::CurrentDegraded
    } else {
        CoverageState::Current
    };
    Ok(DailyCoverage {
        maintenance: None,
        day: day.to_owned(),
        as_of_ms: Timestamp::now().as_millisecond(),
        state,
        units,
    })
}

/// Whether `morning_briefing` applies to `day` during automatic discovery and
/// coverage checks.
///
/// Today (`age == 0`), yesterday (`age == 1`), and days holding live capture
/// apply. So does a day held only by import or syncing streams that arrived
/// as it happened, through [`CONTRACT_REOWE_CLOSED_DAYS`]. Any other day held
/// only by those streams (`age > 1`) skips automatic morning-briefing
/// generation unless an accepted or on-disk
/// briefing already exists (preserving frozen reuse and delete-rebuild
/// scrubbing), the owner explicitly thawed the day, or a recovery-pinned unit
/// record is open.
pub fn morning_briefing_applies(journal: &Path, day: &str) -> bool {
    let today = local_day(journal, Timestamp::now());
    morning_briefing_applies_at(journal, day, &today)
}

pub fn morning_briefing_applies_at(journal: &Path, day: &str, today: &str) -> bool {
    morning_briefing_applies_with_backfill(journal, day, today, &mut || {
        solstone_core_segment::day_holds_only_backfill_streams(journal, day)
    })
}

fn morning_briefing_applies_with_backfill(
    journal: &Path,
    day: &str,
    today: &str,
    is_backfill_only: &mut dyn FnMut() -> bool,
) -> bool {
    let Some(day_date) = solstone_core_time::parse_day(day) else {
        return true;
    };
    let Some(today_date) = solstone_core_time::parse_day(today) else {
        return true;
    };
    let age = today_date.duration_since(day_date).as_hours() / 24;
    if age <= 1 || !is_backfill_only() {
        return true;
    }
    // A day the owner captured only through a synced source, as it happened,
    // is owed its briefing like any other day while it is recent. Past that
    // it is never newly owed, so no older day becomes work.
    if age <= CONTRACT_REOWE_CLOSED_DAYS
        && !solstone_core_segment::day_is_backfill_only(journal, day)
    {
        return true;
    }
    if crate::owner_ask::thawed(journal, day) {
        return true;
    }
    // One that can't be looked at applies too, so that its reader says so.
    if briefing_file(journal, day).unwrap_or(true) {
        return true;
    }
    let identity = DailyUnitIdentity::new(day, "morning_briefing", None);
    matches!(
        observe_daily_unit_record(journal, &identity),
        Ok(Some(record))
            if record.accepted.is_some()
                || record.status == DailyUnitStatus::Conflicting
                || record.has_uncommitted_started_receipt() || record.resuming_publication()
    )
}

pub const HISTORICAL_ENTITY_DAILY_TALENTS: [&str; 3] = [
    "entities:entities_review",
    "entities:entity_suggest",
    "entities:entity_observer",
];

pub const HISTORICAL_EXPERIENCE_DAILY_TALENTS: [&str; 2] =
    ["experiences_detect_facet", "experiences_detect"];

#[must_use]
pub fn is_historical_backfill_skipped_daily(talent: &str) -> bool {
    HISTORICAL_ENTITY_DAILY_TALENTS.contains(&talent)
        || HISTORICAL_EXPERIENCE_DAILY_TALENTS.contains(&talent)
}

#[must_use]
pub fn historical_entity_daily_applies(
    journal: &Path,
    day: &str,
    talent: &str,
    facet: Option<&str>,
) -> bool {
    historical_backfill_daily_applies_at(journal, day, talent, facet, Timestamp::now())
}

#[must_use]
pub fn historical_entity_daily_applies_at(
    journal: &Path,
    day: &str,
    talent: &str,
    facet: Option<&str>,
    now: Timestamp,
) -> bool {
    historical_backfill_daily_applies_at(journal, day, talent, facet, now)
}

#[must_use]
pub fn historical_backfill_daily_applies(
    journal: &Path,
    day: &str,
    talent: &str,
    facet: Option<&str>,
) -> bool {
    historical_backfill_daily_applies_at(journal, day, talent, facet, Timestamp::now())
}

#[must_use]
pub fn historical_backfill_daily_applies_at(
    journal: &Path,
    day: &str,
    talent: &str,
    facet: Option<&str>,
    now: Timestamp,
) -> bool {
    let today_str = local_day(journal, now);
    historical_backfill_daily_applies_with_context(
        journal,
        day,
        &today_str,
        talent,
        facet,
        &mut || solstone_core_segment::day_holds_only_backfill_streams(journal, day),
        &mut || crate::activity_state::facet_is_historical_backfill_only(journal, day, facet),
    )
}

fn historical_backfill_daily_applies_with_context(
    journal: &Path,
    day: &str,
    today_str: &str,
    talent: &str,
    facet: Option<&str>,
    is_backfill_only: &mut dyn FnMut() -> bool,
    is_facet_historical_only: &mut dyn FnMut() -> bool,
) -> bool {
    if !is_historical_backfill_skipped_daily(talent) {
        return true;
    }
    let Some(day_date) = solstone_core_time::parse_day(day) else {
        return true;
    };
    let Some(today_date) = solstone_core_time::parse_day(today_str) else {
        return true;
    };
    let age = today_date.duration_since(day_date).as_hours() / 24;
    if age <= CONTRACT_REOWE_CLOSED_DAYS {
        return true;
    }
    let backfill_only_day = is_backfill_only();
    let facet_historical_only = !backfill_only_day && is_facet_historical_only();
    if !backfill_only_day && !facet_historical_only {
        return true;
    }
    if crate::owner_ask::thawed(journal, day) {
        return true;
    }
    let identity = DailyUnitIdentity::new(day, talent, facet.map(str::to_owned));
    matches!(
        observe_daily_unit_record(journal, &identity),
        Ok(Some(record))
            if record.status == DailyUnitStatus::Conflicting
                || record.has_uncommitted_started_receipt() || record.resuming_publication()
                || partial_observations(&record)
                || (facet_historical_only && record.accepted.is_some())
    )
}

// A partial observation plan must remain visible on historical days too.
// Reservation can resume its committed prefix only under the original inputs.
pub fn partial_observations(record: &solstone_core_journal_io::DailyUnitRecord) -> bool {
    record.identity.name == "entities:entity_observer"
        && !record.status.is_terminal_success()
        && record
            .receipts
            .iter()
            .any(|receipt| receipt["kind"] == "owner_action")
}

pub fn observation_inputs_changed(
    record: &solstone_core_journal_io::DailyUnitRecord,
    evidence_revision: &str,
    contract_digest: &str,
) -> bool {
    (record.evidence_revision != evidence_revision || record.contract_digest != contract_digest)
        && partial_observations(record)
}

pub fn read_unit_coverage(
    journal: &Path,
    day: &str,
    config: &TalentConfig,
    facet: Option<&str>,
) -> Result<UnitCoverage, String> {
    let now_dt = local_now(journal, Timestamp::now());
    let today = solstone_core_time::day_key(now_dt.date());
    read_unit_coverage_cached_with_backfill(
        journal,
        day,
        &today,
        now_dt,
        config,
        facet,
        &mut DayProjectionCache::new(journal, day),
        None,
        &mut || solstone_core_segment::day_holds_only_backfill_streams(journal, day),
        &mut || crate::activity_state::facet_is_historical_backfill_only(journal, day, facet),
    )
}

#[allow(clippy::too_many_arguments)]
fn read_unit_coverage_cached_with_backfill(
    journal: &Path,
    day: &str,
    today: &str,
    now: DateTime,
    config: &TalentConfig,
    facet: Option<&str>,
    cache: &mut DayProjectionCache,
    evidence_pass: Option<&DailyEvidencePass>,
    is_backfill_only: &mut dyn FnMut() -> bool,
    is_facet_historical_only: &mut dyn FnMut() -> bool,
) -> Result<UnitCoverage, String> {
    let identity = DailyUnitIdentity::new(day, &config.key, facet.map(str::to_owned));
    if config.key == "morning_briefing"
        && !morning_briefing_applies_with_backfill(journal, day, today, is_backfill_only)
    {
        return Ok(UnitCoverage {
            identity,
            evidence_revision: String::new(),
            contract_digest: String::new(),
            state: CoverageState::Current,
            reason_code: None,
            earlier_version: None,
            owed_by: None,
        });
    }
    if is_historical_backfill_skipped_daily(&config.key)
        && !historical_backfill_daily_applies_with_context(
            journal,
            day,
            today,
            &config.key,
            facet,
            is_backfill_only,
            is_facet_historical_only,
        )
    {
        return Ok(UnitCoverage {
            identity,
            evidence_revision: "historical_backfill".to_owned(),
            contract_digest: "historical_backfill".to_owned(),
            state: CoverageState::Current,
            reason_code: None,
            earlier_version: None,
            owed_by: None,
        });
    }
    let evidence = crate::daily_evidence::compute_daily_evidence_in_pass(
        journal,
        day,
        &config.key,
        &config.metadata,
        &config.body,
        facet,
        None,
        cache,
        evidence_pass,
    );
    let evidence = match evidence {
        Ok(evidence) => evidence,
        Err(error) if error.starts_with("unsupported") => {
            return Ok(UnitCoverage {
                identity,
                evidence_revision: String::new(),
                contract_digest: String::new(),
                state: CoverageState::HistoricalUnverified,
                reason_code: Some(error),
                earlier_version: None,
                owed_by: None,
            });
        }
        Err(error) => return Err(error),
    };
    let (e, contract) = (evidence.revision.clone(), evidence.contract.clone());
    let record = observe_daily_unit_record(journal, &identity).map_err(|e| e.to_string())?;
    let mut reason = None;
    let mut earlier_version = None;
    let kept = unrecorded_briefing_kept(journal, &identity, record.as_ref(), now)?;
    let state = match &record {
        _ if kept => {
            earlier_version = Some(AcceptedReuse::FrozenBriefing);
            CoverageState::Current
        }
        None => CoverageState::Outstanding,
        Some(record) => {
            if record.evidence_revision == e && record.contract_digest == contract {
                reason = record.reason_code.clone();
            }
            if record.status == DailyUnitStatus::Conflicting
                || record.has_uncommitted_started_receipt()
                || record.resuming_publication()
            {
                CoverageState::Outstanding
            } else if let Some(reuse) = accepted_reuse(journal, record, &evidence, now) {
                // An accepted result stands whatever became of its files, so
                // it is never work to redo. The run's own skip reads the same,
                // so the two never disagree.
                earlier_version = reuse;
                if record
                    .accepted
                    .as_ref()
                    .and_then(|a| a.generated_result.as_ref())
                    .and_then(|r| r.get("degraded"))
                    .is_some_and(|value| !value.is_null())
                {
                    CoverageState::CurrentDegraded
                } else {
                    CoverageState::Current
                }
            } else if record.evidence_revision == e
                && record.contract_digest == contract
                && record.status == DailyUnitStatus::Capped
                && record
                    .reason_code
                    .as_deref()
                    .is_some_and(|reason| daily_failure_capped(reason, record.failure_count))
            {
                CoverageState::CurrentDegraded
            } else {
                CoverageState::Outstanding
            }
        }
    };
    // The day's own run leaves a unit that waits for its retry, so the day says
    // why, also when the reason is from other inputs or an earlier version.
    // Work discovery reports a hold that can't be read.
    if state.is_owed()
        && reason.is_none()
        && let Some(record) = &record
        && matches!(retry_hold(journal, record, today), Ok(RetryHold::Waits))
    {
        reason = Some(
            record
                .reason_code
                .clone()
                .unwrap_or_else(|| "daily_failed".to_owned()),
        );
    }
    Ok(UnitCoverage {
        identity,
        evidence_revision: e,
        contract_digest: contract,
        state,
        reason_code: reason,
        earlier_version,
        owed_by: if state.is_owed() {
            Some(owed_cause(record.as_ref(), &evidence).to_owned())
        } else {
            None
        },
    })
}

/// Why an owed unit is owed, for `journal reprocess --owed`.
fn owed_cause(
    record: Option<&solstone_core_journal_io::DailyUnitRecord>,
    evidence: &DailyEvidence,
) -> &'static str {
    let Some(record) = record else {
        return "never_made";
    };
    if record.status == DailyUnitStatus::Conflicting {
        return "conflict";
    }
    if record.has_uncommitted_started_receipt() {
        return "unconfirmed_write";
    }
    if record.resuming_publication()
        || observation_inputs_changed(record, &evidence.revision, &evidence.contract)
    {
        return "conflict";
    }
    let Some(accepted) = record.accepted.as_ref() else {
        return "never_made";
    };
    if accepted.evidence_revision == evidence.revision
        && accepted.contract_digest == evidence.contract
    {
        return "retry";
    }
    if evidence.revision_under(&accepted.contract_digest) == accepted.evidence_revision {
        return "contract_changed";
    }
    "evidence_changed"
}

pub fn daily_failure_capped(reason: &str, count: u32) -> bool {
    let cap = match reason {
        "model_not_found" | "provider_request_rejected" => 1,
        "schema_invalid" => 3,
        "agent_stuck"
        | "context_window_exceeded"
        | "max_turns_exhausted"
        | "no_output"
        // No longer emitted; day-unit records already on disk from earlier
        // versions can carry it and must stay capped so coverage and dispatch agree.
        | "non_responsive"
        | "token_budget_exceeded"
        | "wall_clock_exceeded" => 2,
        _ => return false,
    };
    count >= cap
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConflictRecovery {
    Open,
    StaleDeferred,
    Exhausted,
}

pub fn stale_receipt_free_conflict(record: &solstone_core_journal_io::DailyUnitRecord) -> bool {
    if record.status != DailyUnitStatus::Conflicting
        || record.reason_code.as_deref() != Some("daily_owner_conflict")
    {
        return false;
    }
    if record
        .receipts
        .iter()
        .any(|r| r.get("kind").and_then(Value::as_str) == Some("owner_action"))
    {
        return false;
    }
    matches!(
        record.owner_conflict_kind.as_deref(),
        Some("merge_proposal_preparation" | "merge_proposals_changed")
    )
}

/// Entity review conflicts found before the conflicting action writes. Each
/// is raised while preparing the plan, or by a publish check that runs before
/// the action records that it started, so the journal holds every earlier
/// action whole and nothing of this one. A new kind joins only once the same
/// holds for it.
const PRE_WRITE_REVIEW_CONFLICTS: &[&str] = &[
    "alias_claimed",
    "alias_target_detached",
    "promotion_owner_state",
    "identity_moved",
    "identity_changed",
    "identity_disappeared",
    "identity_blocked",
    "promoted_entity_blocked",
    "identity_map_group_lost",
    "name_matches_multiple",
    "no_usable_entity_id",
    "identity_unreadable",
    "relationship_occupied",
    "relationship_changed",
    "merge_proposal_preparation",
    "merge_proposals_changed",
    "output_artifact_changed",
    "owning_facet_changed",
    "artifact_before_changed",
    "identity_merged",
    "identity_deleted",
    "principal_grant_refused",
];

/// An entity review stopped on a conflict that a fresh preparation can clear:
/// every change it started also committed, and the conflict was found before
/// its action wrote. The owner's retry request replaces the attempt; committed
/// changes stay in the journal, and the new preparation reads them as the
/// journal's current state.
pub fn review_conflict_reprepares(record: &solstone_core_journal_io::DailyUnitRecord) -> bool {
    record.identity.name == "entities:entities_review"
        && record.status == DailyUnitStatus::Conflicting
        && !record.has_uncommitted_started_receipt()
        && record
            .owner_conflict_kind
            .as_deref()
            .is_some_and(|kind| PRE_WRITE_REVIEW_CONFLICTS.contains(&kind))
}

/// An entity review put off for the rest of an earlier day, which this day's
/// run may try again: its conflict wrote nothing, and the day it was charged
/// to is over. How often it failed that day doesn't matter.
pub fn review_deferral_ended(
    record: &solstone_core_journal_io::DailyUnitRecord,
    today: &str,
    journal: &Path,
) -> bool {
    review_conflict_reprepares(record)
        && stale_receipt_free_conflict(record)
        && conflict_attempt_day(record, journal).is_some_and(|day| day.as_str() < today)
}

pub fn conflict_recovery(
    record: &solstone_core_journal_io::DailyUnitRecord,
    today: &str,
    journal: &Path,
) -> ConflictRecovery {
    if record.status != DailyUnitStatus::Conflicting || record.failure_count < 2 {
        return ConflictRecovery::Open;
    }
    if stale_receipt_free_conflict(record) {
        let charged_day = conflict_attempt_day(record, journal);
        if charged_day.as_deref() == Some(today) {
            ConflictRecovery::StaleDeferred
        } else if charged_day.as_deref().is_some_and(|day| day < today) {
            ConflictRecovery::Open
        } else {
            ConflictRecovery::Exhausted
        }
    } else {
        ConflictRecovery::Exhausted
    }
}

/// A conflict the day's automatic run declines without asking a model: its
/// retries are spent, or deferred to a later day, under the evidence and
/// contract it conflicted on. New evidence or an owner's retry opens it again.
pub fn conflict_declined(
    record: &solstone_core_journal_io::DailyUnitRecord,
    evidence_revision: &str,
    contract_digest: &str,
    today: &str,
    journal: &Path,
) -> bool {
    record.evidence_revision == evidence_revision
        && record.contract_digest == contract_digest
        && matches!(
            conflict_recovery(record, today, journal),
            ConflictRecovery::Exhausted | ConflictRecovery::StaleDeferred
        )
}

/// An owed unit the day's automatic run leaves as it is, asking no model: a
/// write that may have landed, or a declined conflict. Running the day for it
/// alone does nothing and ends the run incomplete.
pub fn left_by_automatic_run(
    record: &solstone_core_journal_io::DailyUnitRecord,
    evidence_revision: &str,
    contract_digest: &str,
    today: &str,
    journal: &Path,
) -> bool {
    record.has_uncommitted_started_receipt()
        || record.resuming_publication()
        || observation_inputs_changed(record, evidence_revision, contract_digest)
        || conflict_declined(record, evidence_revision, contract_digest, today, journal)
}

/// What a unit's hold, or its spent retries, mean for the day's own run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RetryHold {
    /// Nothing holds the unit.
    None,
    /// An entity review put off until today. The run ends its hold and takes
    /// it up.
    DeferralEnded,
    /// It waits for its own retry, which the owner or new recordings bring.
    Waits,
}

/// Whether the day's own run may take this unit up again. A caller with a
/// retry granted for it doesn't ask.
pub fn retry_hold(
    journal: &Path,
    record: &solstone_core_journal_io::DailyUnitRecord,
    today: &str,
) -> Result<RetryHold, String> {
    if record.status == DailyUnitStatus::Capped {
        return Ok(RetryHold::Waits);
    }
    let unit = crate::work_retry::Unit::Daily {
        day: record.identity.day.clone(),
        talent: record.identity.name.clone(),
        facet: record.identity.facet.clone(),
    };
    let held = crate::work_retry::read(journal, &unit.id()?)?.filter(|held| held.held);
    Ok(match held {
        None => RetryHold::None,
        // The owner's own ask for it is a retry, and that takes it up.
        Some(held) if held.owner.is_none() && review_deferral_ended(record, today, journal) => {
            RetryHold::DeferralEnded
        }
        Some(_) => RetryHold::Waits,
    })
}

/// Whether the day's automatic run leaves this owed unit as it is. One with
/// no record is the run's to make.
pub fn automatic_run_leaves(
    journal: &Path,
    unit: &UnitCoverage,
    today: &str,
) -> Result<bool, String> {
    if !unit.state.is_owed() {
        return Ok(false);
    }
    let Some(record) = solstone_core_journal_io::load_daily_unit_record(journal, &unit.identity)
        .map_err(|error| error.to_string())?
    else {
        return Ok(false);
    };
    Ok(left_by_automatic_run(
        &record,
        &unit.evidence_revision,
        &unit.contract_digest,
        today,
        journal,
    ) || retry_hold(journal, &record, today)? == RetryHold::Waits)
}

/// Whether the day's automatic run has owed daily work it can take on: an
/// owed unit it would not leave as it is. Only then does the planner queue
/// the day's catch-up.
pub fn automatic_run_owes(
    journal: &Path,
    coverage: &DailyCoverage,
    today: &str,
) -> Result<bool, String> {
    for unit in coverage.units.iter().filter(|unit| unit.state.is_owed()) {
        if !automatic_run_leaves(journal, unit, today)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The local day charged by this attempt, including version-one legacy records.
pub fn conflict_attempt_day(
    record: &solstone_core_journal_io::DailyUnitRecord,
    journal: &Path,
) -> Option<String> {
    match record.attempt_day.as_deref() {
        Some(day) => solstone_core_time::parse_day(day).map(|_| day.to_owned()),
        None => Timestamp::from_millisecond(record.updated_at_ms)
            .ok()
            .map(|instant| local_day(journal, instant)),
    }
}

/// Marker/queue tests explicitly configure no daily workloads so they isolate raw-input guards.
#[cfg(test)]
pub(crate) fn configure_no_daily_work(journal: &Path) {
    let (talent, apps) = package_roots().unwrap();
    let overrides = daily_configs(journal, &talent, &apps)
        .unwrap()
        .into_iter()
        .map(|config| {
            (
                solstone_core_talent_config::context_key(&config.key),
                serde_json::json!({"disabled": true}),
            )
        })
        .collect::<serde_json::Map<String, Value>>();
    std::fs::create_dir_all(journal.join("config")).unwrap();
    std::fs::write(
        journal.join("config/journal.json"),
        serde_json::to_vec(
            &serde_json::json!({"identity":{"timezone":"UTC"},"talent_overrides":overrides}),
        )
        .unwrap(),
    )
    .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::daily_evidence::compute_daily_evidence;
    use solstone_core_journal_io::{
        AcceptedDailyResult, DailyUnitRecord, load_daily_unit_record, save_daily_unit_record,
    };
    use std::fs;
    use std::sync::mpsc;
    #[cfg(feature = "full-tests")]
    use std::sync::mpsc::RecvTimeoutError;
    use std::thread;
    use std::time::Duration;
    #[cfg(feature = "full-tests")]
    use std::time::Instant;

    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let talent = dir.path().join("payload/talent");
        let apps = dir.path().join("payload/apps");
        fs::create_dir_all(&talent).unwrap();
        fs::create_dir_all(&apps).unwrap();
        fs::create_dir_all(apps.join("entities/talent")).unwrap();
        fs::write(
            suggest_path(&apps),
            suggest_talent("Propose durable facts."),
        )
        .unwrap();
        // The daily unit is facet-scoped: one declared facet, active on every
        // day a fixture gives material (`source`).
        let work = dir.path().join("facets/work");
        fs::create_dir_all(&work).unwrap();
        fs::write(work.join("facet.json"), r#"{"title":"Work"}"#).unwrap();
        (dir, talent, apps)
    }
    const SUGGEST: &str = "entities:entity_suggest";
    fn suggest_path(apps: &Path) -> PathBuf {
        apps.join("entities/talent/entity_suggest.md")
    }
    fn suggest_talent(body: &str) -> String {
        format!(
            "{{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":57,\"multi_facet\":true,\"hook\":{{\"pre\":\"{SUGGEST}\",\"post\":\"{SUGGEST}\"}}\n}}\n{body}"
        )
    }
    fn suggest(day: &str) -> DailyUnitIdentity {
        DailyUnitIdentity::new(day, SUGGEST, Some("work".to_owned()))
    }
    fn source(journal: &Path, day: &str, text: &str) {
        let path = journal.join("chronicle").join(day).join("talents/flow.md");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
        let segment = journal
            .join("chronicle")
            .join(day)
            .join("120000_60/talents");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join("facets.json"), r#"[{"facet":"work"}]"#).unwrap();
    }
    fn accept(journal: &Path, day: &str, talent: &Path, apps: &Path) -> DailyUnitRecord {
        let before = read_daily_coverage_with_roots(journal, day, talent, apps).unwrap();
        accept_unit(journal, &before.units[0])
    }
    fn accept_named(
        journal: &Path,
        day: &str,
        name: &str,
        talent: &Path,
        apps: &Path,
    ) -> DailyUnitRecord {
        let before = read_daily_coverage_with_roots(journal, day, talent, apps).unwrap();
        let unit = before
            .units
            .iter()
            .find(|unit| unit.identity.name == name)
            .unwrap_or_else(|| panic!("{name} missing from {day}"));
        accept_unit(journal, unit)
    }
    fn accept_unit(journal: &Path, unit: &UnitCoverage) -> DailyUnitRecord {
        let mut record = DailyUnitRecord::new(
            unit.identity.clone(),
            &unit.evidence_revision,
            &unit.contract_digest,
        );
        record.status = DailyUnitStatus::CommittedNoOutput;
        record.accepted = Some(AcceptedDailyResult {
            evidence_revision: unit.evidence_revision.clone(),
            contract_digest: unit.contract_digest.clone(),
            status: DailyUnitStatus::CommittedNoOutput,
            packet_digest: Some("a".repeat(64)),
            generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
            receipts: Vec::new(),
            committed_at_ms: 1,
        });
        save_daily_unit_record(journal, &record).unwrap();
        record
    }

    #[test]
    fn a_day_is_past_only_once_it_is_over_for_the_owner() {
        let journal = tempfile::tempdir().unwrap();
        fs::create_dir_all(journal.path().join("config")).unwrap();
        fs::write(
            journal.path().join("config/journal.json"),
            r#"{"identity":{"timezone":"America/Denver"}}"#,
        )
        .unwrap();
        for (now, yesterday, today, tomorrow) in [
            // A Denver evening, when UTC is already on the next date.
            ("2026-12-24T02:00:00Z", "20261222", "20261223", "20261224"),
            // Either side of the owner's midnight.
            ("2026-12-24T06:59:59Z", "20261222", "20261223", "20261224"),
            ("2026-12-24T07:00:00Z", "20261223", "20261224", "20261225"),
            // The last second of the 23 and 25 hour days, then the next day.
            ("2026-03-09T05:59:59Z", "20260307", "20260308", "20260309"),
            ("2026-03-09T06:00:00Z", "20260308", "20260309", "20260310"),
            ("2026-11-02T06:59:59Z", "20261031", "20261101", "20261102"),
            ("2026-11-02T07:00:00Z", "20261101", "20261102", "20261103"),
        ] {
            let at = now.parse().unwrap();
            assert!(is_past_day(journal.path(), yesterday, at), "{now}");
            assert!(!is_past_day(journal.path(), today, at), "{now}");
            assert!(!is_past_day(journal.path(), tomorrow, at), "{now}");
        }
    }

    /// The owed question, per state.  ⚠ Total classification is the point: if a
    /// state is ever added and not classified here, this reds rather than
    /// silently defaulting it to not-owed.
    #[test]
    fn owed_is_outstanding_or_unreadable_and_never_unverified_history() {
        for (state, owed, current) in [
            (CoverageState::Current, false, true),
            (CoverageState::CurrentDegraded, false, true),
            (CoverageState::Outstanding, true, false),
            (CoverageState::HistoricalUnverified, false, false),
            (CoverageState::Unreadable, true, false),
        ] {
            assert_eq!(state.is_owed(), owed, "is_owed({state:?})");
            assert_eq!(state.is_current(), current, "is_current({state:?})");
        }
    }

    #[test]
    fn current_requires_matching_evidence_and_contract_not_legacy_logs_or_terminal_failure() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        let day = "20260910";
        source(root, day, "# Flow\nMeeting at ten.");
        let health = root.join(format!("chronicle/{day}/health"));
        fs::create_dir_all(&health).unwrap();
        fs::write(
            health.join("old.jsonl"),
            "{\"event\":\"talent.complete\",\"mode\":\"daily\",\"name\":\"entities:entity_suggest\",\"facet\":\"work\"}\n",
        )
        .unwrap();
        assert!(
            !read_daily_coverage_with_roots(root, day, &talent, &apps)
                .unwrap()
                .state
                .is_current()
        );
        let first = accept(root, day, &talent, &apps);
        assert_eq!(
            read_daily_coverage_with_roots(root, day, &talent, &apps)
                .unwrap()
                .state,
            CoverageState::Current
        );
        source(root, day, "# Flow\nMeeting moved to eleven.");
        assert_eq!(
            read_daily_coverage_with_roots(root, day, &talent, &apps)
                .unwrap()
                .state,
            CoverageState::Outstanding
        );
        let mut old_failure = first;
        old_failure.status = DailyUnitStatus::Failed;
        save_daily_unit_record(root, &old_failure).unwrap();
        assert!(
            !read_daily_coverage_with_roots(root, day, &talent, &apps)
                .unwrap()
                .state
                .is_current()
        );
        accept(root, day, &talent, &apps);
        assert!(
            read_daily_coverage_with_roots(root, day, &talent, &apps)
                .unwrap()
                .state
                .is_current()
        );
        fs::remove_file(root.join(format!("chronicle/{day}/talents/flow.md"))).unwrap();
        assert_eq!(
            read_daily_coverage_with_roots(root, day, &talent, &apps)
                .unwrap()
                .state,
            CoverageState::Outstanding
        );
    }
    /// A made output the owner deleted or edited is theirs.  The unit stays
    /// current, so catch-up neither remakes it nor resubmits its day forever.
    #[test]
    fn a_deleted_or_edited_output_is_the_owners_and_is_not_owed() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        let day = "20260910";
        source(root, day, "# Flow\nMeeting at ten.");
        let mut record = accept(root, day, &talent, &apps);
        let accepted = record.accepted.as_mut().unwrap();
        accepted.status = DailyUnitStatus::Committed;
        accepted.receipts = vec![
            serde_json::json!({"kind":"owner_action","state":"committed","action_id":"a","token":"t"}),
            // Its file is gone, or no longer the bytes that were made.
            serde_json::json!({"kind":"required_artifact","path":"out/made.md","sha256":"0".repeat(64)}),
        ];
        record.status = DailyUnitStatus::Committed;
        save_daily_unit_record(root, &record).unwrap();
        assert!(!solstone_core_journal_io::accepted_daily_artifacts_valid(root, &record).unwrap());
        let coverage = read_daily_coverage_with_roots(root, day, &talent, &apps).unwrap();
        assert_eq!(coverage.state, CoverageState::Current);
        assert_eq!(coverage.units[0].owed_by, None);
    }
    #[test]
    fn matching_accepted_proof_cannot_hide_a_conflicting_or_pending_replacement() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        let day = "20260910";
        source(root, day, "# Flow\nMeeting at ten.");
        let mut record = accept(root, day, &talent, &apps);
        for status in [DailyUnitStatus::Conflicting, DailyUnitStatus::Unfinished] {
            record.status = status;
            save_daily_unit_record(root, &record).unwrap();
            assert_eq!(
                read_daily_coverage_with_roots(root, day, &talent, &apps)
                    .unwrap()
                    .state,
                CoverageState::Outstanding
            );
        }
        record.status = DailyUnitStatus::Capped;
        record.reason_code = Some("daily_owner_conflict".into());
        record.failure_count = 100;
        save_daily_unit_record(root, &record).unwrap();
        assert_eq!(
            read_daily_coverage_with_roots(root, day, &talent, &apps)
                .unwrap()
                .state,
            CoverageState::Outstanding
        );
    }

    #[test]
    fn review_uncommitted_started_receipt_is_outstanding_when_committed_or_capped() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let (talent, apps) = package_roots().unwrap();
        let overrides = daily_configs(root, &talent, &apps)
            .unwrap()
            .into_iter()
            .map(|config| {
                let key = match config.key.split_once(':') {
                    Some((app, name)) => format!("talent.{app}.{name}"),
                    None => format!("talent.system.{}", config.key),
                };
                (
                    key,
                    serde_json::json!({"disabled": config.key != "entities:entities_review"}),
                )
            })
            .collect::<serde_json::Map<String, Value>>();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            serde_json::to_vec(&serde_json::json!({
                "identity":{"timezone":"UTC"}, "talent_overrides": overrides
            }))
            .unwrap(),
        )
        .unwrap();
        fs::create_dir_all(root.join("facets/work")).unwrap();
        fs::write(root.join("facets/work/facet.json"), r#"{"name":"work"}"#).unwrap();
        let day = "20260910";
        let seg = root.join("chronicle").join(day).join("120000_60");
        fs::create_dir_all(seg.join("talents")).unwrap();
        fs::write(seg.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
        let coverage = read_daily_coverage_with_roots(root, day, &talent, &apps).unwrap();
        let unit = coverage
            .units
            .iter()
            .find(|unit| unit.identity.name == "entities:entities_review")
            .expect("review unit");
        let started = serde_json::json!({
            "kind": "owner_action",
            "action_id": "0:test",
            "token": "tok",
            "state": "started"
        });
        let mut committed = DailyUnitRecord::new(
            unit.identity.clone(),
            &unit.evidence_revision,
            &unit.contract_digest,
        );
        committed.status = DailyUnitStatus::CommittedNoOutput;
        committed.accepted = Some(AcceptedDailyResult {
            evidence_revision: unit.evidence_revision.clone(),
            contract_digest: unit.contract_digest.clone(),
            status: DailyUnitStatus::CommittedNoOutput,
            packet_digest: Some("a".repeat(64)),
            generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
            receipts: Vec::new(),
            committed_at_ms: 1,
        });
        committed.receipts.push(started.clone());
        save_daily_unit_record(root, &committed).unwrap();
        let after = read_daily_coverage_with_roots(root, day, &talent, &apps).unwrap();
        let review = after
            .units
            .iter()
            .find(|unit| unit.identity.name == "entities:entities_review")
            .unwrap();
        assert_eq!(review.state, CoverageState::Outstanding);
        assert!(!review.state.is_current());

        let mut capped = committed;
        capped.status = DailyUnitStatus::Capped;
        capped.reason_code = Some("schema_invalid".into());
        capped.failure_count = 3;
        save_daily_unit_record(root, &capped).unwrap();
        let after = read_daily_coverage_with_roots(root, day, &talent, &apps).unwrap();
        let review = after
            .units
            .iter()
            .find(|unit| unit.identity.name == "entities:entities_review")
            .unwrap();
        assert_eq!(review.state, CoverageState::Outstanding);
        assert!(!review.state.is_current());
    }

    #[test]
    fn a_coverage_read_captures_the_day_once_for_all_of_its_units() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        let day = "20260910";
        let frontmatter = |kind: &str, extra: &str| {
            format!(
                "{{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"md\",\"schedule\":\"daily\",\"priority\":20,{extra}\"hook\":{kind}\n}}\nBody."
            )
        };
        fs::write(
            talent.join("morning_briefing.md"),
            frontmatter("{\"pre\":\"morning_briefing\"}", ""),
        )
        .unwrap();
        source(root, day, "# Flow\nMeeting at ten.");
        // Two declared facets, both active on the day.
        for facet in ["work", "home"] {
            let dir = root.join("facets").join(facet);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("facet.json"), "{\"title\":\"Facet\"}").unwrap();
        }
        let segment = root.join(format!("chronicle/{day}/mic/090000_60/talents"));
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("facets.json"),
            "[{\"facet\":\"work\"},{\"facet\":\"home\"}]",
        )
        .unwrap();

        let mut cache = DayProjectionCache::new(root, day);
        let mut shared = read_daily_coverage_with_cache(
            root,
            day,
            &talent,
            &apps,
            &mut cache,
            solstone_core_cli_copy::ENGLISH,
        )
        .unwrap();
        // The suggestion unit for each active facet and the briefing, through both call sites.
        assert_eq!(shared.units.len(), 3, "{:?}", shared.units);
        assert_eq!(
            cache.captures(),
            1,
            "the day is captured once for all units"
        );
        assert_eq!(
            cache.requests() as usize,
            shared.units.len(),
            "no unit bypassed the cache"
        );

        // Same coverage as a plain read (which builds its own cache), apart from the read time.
        let mut plain = read_daily_coverage_with_roots(root, day, &talent, &apps).unwrap();
        shared.as_of_ms = 0;
        plain.as_of_ms = 0;
        assert_eq!(format!("{shared:?}"), format!("{plain:?}"));
    }

    // --- whole-day coverage reads are mutually exclusive within a process ------------
    //
    // The two tests that prove exclusion by waiting out a timeout on the wall clock run
    // under `full-tests`: how long a read takes depends on the host, so they cannot be
    // routine. The rest only bound a hang and stay in the routine set.

    /// Long enough that a read which is merely slow is never mistaken for a hung one.
    const GENEROUS: Duration = Duration::from_secs(60);

    type Read = Result<DailyCoverage, String>;

    fn read_on_a_thread(root: &Path, talent: &Path, apps: &Path) -> mpsc::Receiver<Read> {
        let (sender, receiver) = mpsc::channel();
        let (root, talent, apps) = (root.to_owned(), talent.to_owned(), apps.to_owned());
        thread::spawn(move || {
            let _ = sender.send(read_daily_coverage_with_roots(
                &root, "20260910", &talent, &apps,
            ));
        });
        receiver
    }

    /// The same coverage, apart from when it was read.
    fn assert_same_coverage(mut first: DailyCoverage, mut second: DailyCoverage) {
        first.as_of_ms = 0;
        second.as_of_ms = 0;
        assert_eq!(first, second);
    }

    #[test]
    fn acquiring_a_poisoned_lock_takes_it_over_instead_of_panicking() {
        let lock = Mutex::new(());
        thread::scope(|scope| {
            let poisoner = thread::Builder::new()
                .name("intentional-poison-of-a-private-lock".to_owned())
                .spawn_scoped(scope, || {
                    let _held = lock.lock().unwrap();
                    panic!("intentional: poisoning a private lock for the test");
                })
                .unwrap();
            assert!(poisoner.join().is_err());
        });
        assert!(lock.is_poisoned(), "the fixture must poison the lock");
        drop(acquire_coverage_read(&lock, "20260910"));
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn acquiring_waits_for_a_holder_and_then_takes_the_lock() {
        let lock = Mutex::new(());
        // Control: free, it is taken at once.
        drop(acquire_coverage_read(&lock, "20260910"));
        let held = lock.lock().unwrap();
        let (sender, receiver) = mpsc::channel();
        thread::scope(|scope| {
            scope.spawn(|| {
                drop(acquire_coverage_read(&lock, "20260910"));
                sender.send(()).unwrap();
            });
            let early = receiver.recv_timeout(Duration::from_millis(300));
            drop(held);
            assert!(
                matches!(early, Err(RecvTimeoutError::Timeout)),
                "took the lock while another held it: {early:?}"
            );
            receiver
                .recv_timeout(GENEROUS)
                .expect("taken once the holder let go");
        });
    }

    #[cfg(feature = "full-tests")]
    #[test]
    fn a_coverage_read_waits_while_another_holds_the_lock_and_then_matches_a_plain_read() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        source(root, "20260910", "# Flow\nMeeting at ten.");
        // Control: with nothing holding the lock the same read completes, and how long
        // that took sets how long the held case is given to (wrongly) finish.
        let started = Instant::now();
        let control = read_on_a_thread(root, &talent, &apps)
            .recv_timeout(GENEROUS)
            .expect("an uncontended read completes")
            .expect("the fixture reads");
        let took = started.elapsed();
        let patience = (took * 4).clamp(Duration::from_millis(300), Duration::from_secs(2));
        // The wait below must be long against the read itself, or a lockless build would
        // still be mid-read when it ends and the test would pass on the cap.
        assert!(
            took * 2 <= patience,
            "inconclusive: an uncontended read took {took:?}, too long to prove exclusion"
        );

        let held = COVERAGE_READ.lock().unwrap_or_else(PoisonError::into_inner);
        let blocked = read_on_a_thread(root, &talent, &apps);
        let early = blocked.recv_timeout(patience);
        // Released before any assertion, so a failure is a red test and not a hang.
        drop(held);
        assert!(
            matches!(early, Err(RecvTimeoutError::Timeout)),
            "a coverage read ran while another held the lock: {early:?}"
        );
        let released = blocked
            .recv_timeout(GENEROUS)
            .expect("the read completes once the lock is released")
            .expect("the fixture reads");
        assert_same_coverage(control, released);
    }

    #[test]
    fn a_leftover_schedule_talent_is_not_read_and_the_lock_is_released() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        source(root, "20260910", "# Flow\nMeeting at ten.");
        fs::write(
            talent.join("daily_schedule.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":5,\"hook\":{\"pre\":\"daily_schedule\",\"post\":\"daily_schedule\"}\n}\nMaintain the schedule.",
        )
        .unwrap();
        let first = read_on_a_thread(root, &talent, &apps)
            .recv_timeout(GENEROUS)
            .expect("the first read completes")
            .expect("the fixture reads");
        assert!(!first.units.is_empty());
        assert!(
            first
                .units
                .iter()
                .all(|unit| unit.identity.name != "daily_schedule"),
            "{:?}",
            first.units
        );
        let second = read_on_a_thread(root, &talent, &apps)
            .recv_timeout(GENEROUS)
            .expect("a second read on a new thread completes")
            .expect("the fixture reads");
        assert_same_coverage(first, second);
        // Two reads on one thread, one after the other.
        let one = read_daily_coverage_with_roots(root, "20260910", &talent, &apps).unwrap();
        let two = read_daily_coverage_with_roots(root, "20260910", &talent, &apps).unwrap();
        assert_same_coverage(one, two);
    }

    #[test]
    fn a_panic_while_holding_the_lock_does_not_break_later_coverage_reads() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        source(root, "20260910", "# Flow\nMeeting at ten.");
        let expected = read_daily_coverage_with_roots(root, "20260910", &talent, &apps).unwrap();
        let poisoner = thread::Builder::new()
            .name("intentional-poison-of-the-coverage-lock".to_owned())
            .spawn(|| {
                let _held = COVERAGE_READ.lock().unwrap_or_else(PoisonError::into_inner);
                panic!("intentional: poisoning the coverage lock for the test");
            })
            .unwrap();
        assert!(poisoner.join().is_err());
        assert!(
            COVERAGE_READ.is_poisoned(),
            "the fixture must poison the lock"
        );
        let after = read_on_a_thread(root, &talent, &apps)
            .recv_timeout(GENEROUS)
            .expect("a read after a panic completes")
            .expect("the fixture reads");
        COVERAGE_READ.clear_poison();
        assert_same_coverage(expected, after);
    }

    /// Days before the journal's real today; the coverage reader ages units
    /// against the wall clock, so these fixtures do too.
    fn closed_days(journal: &Path, count: i64) -> Vec<String> {
        let today = solstone_core_time::parse_day(&local_day(journal, Timestamp::now())).unwrap();
        (1..=count)
            .rev()
            .map(|back| solstone_core_time::day_key(today - jiff::Span::new().days(back)))
            .collect()
    }

    /// The automatic run leaves a write that may have landed, a spent conflict
    /// and whatever waits for its own retry, puts a review off until the next
    /// day, and makes whatever has no record.
    #[test]
    fn the_automatic_run_leaves_only_what_it_cannot_take_on() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        utc_journal(journal, serde_json::json!({}));
        let unit = |facet: &str, state: CoverageState, owed_by: &str| UnitCoverage {
            identity: DailyUnitIdentity::new(
                "20260101",
                "entities:entities_review",
                Some(facet.into()),
            ),
            evidence_revision: "E".into(),
            contract_digest: "C".into(),
            state,
            reason_code: None,
            earlier_version: None,
            owed_by: Some(owed_by.into()),
        };
        let conflict = |unit: &UnitCoverage, kind: &str| {
            let mut record = DailyUnitRecord::new(unit.identity.clone(), "E", "C");
            record.status = DailyUnitStatus::Conflicting;
            record.reason_code = Some("daily_owner_conflict".into());
            record.owner_conflict_kind = Some(kind.into());
            record.failure_count = 2;
            record.attempt_day = Some("20260105".into());
            save_daily_unit_record(journal, &record).unwrap();
        };
        let leaves = |unit: &UnitCoverage, today: &str| {
            let left = automatic_run_leaves(journal, unit, today).unwrap();
            let only = DailyCoverage {
                maintenance: None,
                day: "20260101".into(),
                as_of_ms: 0,
                state: unit.state,
                units: vec![unit.clone()],
            };
            assert_eq!(
                automatic_run_owes(journal, &only, today).unwrap(),
                unit.state.is_owed() && !left,
                "{unit:?}"
            );
            left
        };

        let unmade = unit("unmade", CoverageState::Outstanding, "conflict");
        assert!(!leaves(&unmade, "20260105"));

        let spent = unit("spent", CoverageState::Outstanding, "conflict");
        conflict(&spent, "promotion_owner_state");
        assert!(leaves(&spent, "20260105"));
        assert!(leaves(&spent, "20260106"));

        let put_off = unit("put-off", CoverageState::Outstanding, "conflict");
        conflict(&put_off, "merge_proposals_changed");
        assert!(leaves(&put_off, "20260105"));
        assert!(!leaves(&put_off, "20260106"));

        let unsure = unit("unsure", CoverageState::Outstanding, "unconfirmed_write");
        let mut record = DailyUnitRecord::new(unsure.identity.clone(), "E", "C");
        record
            .receipts
            .push(serde_json::json!({"kind":"owner_action","state":"started","action_id":"0:abc"}));
        save_daily_unit_record(journal, &record).unwrap();
        assert!(leaves(&unsure, "20260105"));

        // The same spent record, on a unit that isn't owed.
        let made = unit("spent", CoverageState::Current, "conflict");
        assert!(!leaves(&made, "20260105"));

        // Its retries are spent, whichever version and recordings that was on.
        let failed = |unit: &UnitCoverage, status: DailyUnitStatus, contract: &str| {
            let mut record = DailyUnitRecord::new(unit.identity.clone(), "E", contract);
            record.status = status;
            record.reason_code = Some("schema_invalid".into());
            record.failure_count = 3;
            save_daily_unit_record(journal, &record).unwrap();
        };
        let capped = unit("capped", CoverageState::Outstanding, "evidence_changed");
        for contract in ["C", "earlier"] {
            failed(&capped, DailyUnitStatus::Capped, contract);
            assert!(leaves(&capped, "20260105"), "{contract}");
        }

        // It failed, and is left once it is held for its own retry.
        let retried = |unit: &UnitCoverage| crate::work_retry::Unit::Daily {
            day: unit.identity.day.clone(),
            talent: unit.identity.name.clone(),
            facet: unit.identity.facet.clone(),
        };
        let hold = |unit: &UnitCoverage, reason: &str| {
            crate::work_retry::observe_held(journal, &retried(unit), reason, "E").unwrap();
        };
        let held = unit("held", CoverageState::Outstanding, "never_made");
        failed(&held, DailyUnitStatus::Failed, "C");
        assert!(!leaves(&held, "20260105"));
        hold(&held, "schema_invalid");
        assert!(leaves(&held, "20260105"));

        // A review put off until today is the run's, unless the owner asked
        // for it: that retry takes it up.
        hold(&put_off, "daily_owner_conflict");
        assert!(leaves(&put_off, "20260105"));
        assert!(!leaves(&put_off, "20260106"));
        crate::work_retry::request(journal, &retried(&put_off)).unwrap();
        assert!(leaves(&put_off, "20260106"));
    }

    /// A day left waiting for a retry says what failed, also when that was
    /// under an earlier version, when nothing else on the day would.
    #[test]
    fn a_unit_waiting_for_its_retry_keeps_its_reason_across_an_update() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        utc_journal(root, serde_json::json!({}));
        let day = "20260101";
        source(root, day, "# Flow\nMeeting.");
        let read = || unit_state(root, day, &talent, &apps);
        let owed = read();
        assert_eq!(owed.reason_code, None);
        let mut record =
            DailyUnitRecord::new(owed.identity.clone(), &owed.evidence_revision, "earlier");
        record.status = DailyUnitStatus::Failed;
        record.reason_code = Some("schema_invalid".into());
        record.failure_count = 3;
        // The run may still try it with the version there is now.
        save_daily_unit_record(root, &record).unwrap();
        assert_eq!(read().reason_code, None);
        record.status = DailyUnitStatus::Capped;
        save_daily_unit_record(root, &record).unwrap();
        let waiting = read();
        assert_eq!(waiting.state, CoverageState::Outstanding);
        assert_eq!(waiting.reason_code, record.reason_code);
    }

    fn utc_journal(journal: &Path, extra: Value) {
        let mut config = serde_json::json!({"identity":{"timezone":"UTC"}});
        for (key, value) in extra.as_object().into_iter().flatten() {
            config[key] = value.clone();
        }
        fs::create_dir_all(journal.join("config")).unwrap();
        fs::write(journal.join("config/journal.json"), config.to_string()).unwrap();
    }

    fn unit_state(journal: &Path, day: &str, talent: &Path, apps: &Path) -> UnitCoverage {
        read_daily_coverage_with_roots(journal, day, talent, apps)
            .unwrap()
            .units
            .remove(0)
    }

    /// Operator approval, 2026-09-30: a contract change re-derives the last seven closed
    /// days; older closed days keep their output, marked as an earlier version.
    #[test]
    fn a_contract_change_reowes_only_the_last_seven_closed_days() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        utc_journal(
            root,
            serde_json::json!({"providers":{"active":{"provider":"local","model":"a"}}}),
        );
        let days = closed_days(root, 12);
        for day in &days {
            source(root, day, "# Flow\nMeeting.");
            accept(root, day, &talent, &apps);
        }
        for change in ["model", "facet"] {
            if change == "model" {
                utc_journal(
                    root,
                    serde_json::json!({"providers":{"active":{"provider":"local","model":"b"}}}),
                );
            } else {
                // A newly declared facet, not active on any of these days.
                fs::create_dir_all(root.join("facets/home")).unwrap();
                fs::write(root.join("facets/home/facet.json"), r#"{"title":"Home"}"#).unwrap();
            }
            for (index, day) in days.iter().enumerate() {
                let unit = unit_state(root, day, &talent, &apps);
                if index < days.len() - 7 {
                    assert_eq!(
                        unit.state,
                        CoverageState::Current,
                        "{change}: {day} keeps its output"
                    );
                    assert_eq!(unit.earlier_version, Some(AcceptedReuse::EarlierContract));
                    assert_eq!(unit.owed_by, None);
                } else {
                    assert_eq!(
                        unit.state,
                        CoverageState::Outstanding,
                        "{change}: {day} is re-owed"
                    );
                    assert_eq!(unit.owed_by.as_deref(), Some("contract_changed"));
                }
            }
        }
        // An older day whose own evidence changes is still re-derived.
        source(root, &days[0], "# Flow\nA different meeting.");
        let unit = unit_state(root, &days[0], &talent, &apps);
        assert_eq!(unit.state, CoverageState::Outstanding);
        assert_eq!(unit.owed_by.as_deref(), Some("evidence_changed"));
        let before: Vec<_> = days
            .iter()
            .map(|day| unit_state(root, day, &talent, &apps))
            .collect();
        let today = local_day(root, Timestamp::now());
        solstone_core_journal_config_write::insert_daily_input_since(
            root,
            "location",
            "location-words-1",
            &today,
        )
        .unwrap();
        for (day, previous) in days.iter().zip(before) {
            let unit = unit_state(root, day, &talent, &apps);
            assert_eq!(unit.state, previous.state, "{day}");
            assert_eq!(unit.earlier_version, previous.earlier_version, "{day}");
            assert_eq!(unit.owed_by, previous.owed_by, "{day}");
        }
    }

    /// 2.0.42's first start wrote the derived `location.md` into every past day holding
    /// phone location, and each such day's outputs read as owed by changed evidence.
    /// No daily packet reads the document, so neither its backfill nor a later rewrite
    /// re-owes any day; a day's own material still does. Activating shared location
    /// words re-owes only the closed days on or after the cutoff.
    #[test]
    fn a_location_backfill_reowes_no_day_and_the_days_own_material_still_does() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        utc_journal(root, serde_json::json!({}));
        let days = closed_days(root, 12);
        for day in &days {
            source(root, day, "# Flow\nMeeting.");
            accept(root, day, &talent, &apps);
        }
        let location = |day: &str, text: &str| {
            let chronicle = root.join("chronicle").join(day);
            fs::write(chronicle.join("location.md"), text).unwrap();
            fs::create_dir_all(chronicle.join("health")).unwrap();
            fs::write(chronicle.join("health/location.json"), "{\"version\":1}").unwrap();
        };
        // The upgrade's backfill, into days both older than and inside the window.
        for day in &days {
            location(
                day,
                "# location\n\n- readings near Golden, 14:00 to 14:09.\n",
            );
        }
        for day in &days {
            let unit = unit_state(root, day, &talent, &apps);
            assert_eq!(unit.state, CoverageState::Current, "{day} keeps its output");
            assert_eq!(unit.earlier_version, None, "{day} is an exact match");
            assert_eq!(unit.owed_by, None);
        }
        // Late phone location for an old day: its segment arrives and the document
        // is rebuilt. Neither is anything a daily packet reads.
        let segment = root
            .join("chronicle")
            .join(&days[0])
            .join("phone/140000_300");
        fs::create_dir_all(&segment).unwrap();
        fs::write(
            segment.join("location.jsonl"),
            "{\"type\":\"reading\",\"latitude\":39.75,\"longitude\":-105.22}\n",
        )
        .unwrap();
        location(
            &days[0],
            "# location\n\n- readings near Golden, 14:00 to 14:30.\n",
        );
        assert_eq!(
            unit_state(root, &days[0], &talent, &apps).state,
            CoverageState::Current
        );
        let today = solstone_core_time::parse_day(&local_day(root, Timestamp::now())).unwrap();
        let cutoff =
            solstone_core_time::day_key(today - jiff::Span::new().days(CONTRACT_REOWE_CLOSED_DAYS));
        solstone_core_journal_config_write::insert_daily_input_since(
            root,
            "location",
            "location-words-1",
            &cutoff,
        )
        .unwrap();
        for (index, day) in days.iter().enumerate() {
            let unit = unit_state(root, day, &talent, &apps);
            if index < days.len() - CONTRACT_REOWE_CLOSED_DAYS as usize {
                assert_eq!(unit.state, CoverageState::Current, "{day}");
                assert_eq!(unit.earlier_version, None, "{day}");
                assert_eq!(unit.owed_by, None, "{day}");
            } else {
                assert_eq!(unit.state, CoverageState::Outstanding, "{day}");
                assert_eq!(unit.owed_by.as_deref(), Some("contract_changed"), "{day}");
            }
        }
        // Late material the day's outputs are made from re-owes it, old or recent.
        for day in [&days[0], &days[days.len() - 1]] {
            source(root, day, "# Flow\nA different meeting.");
            let unit = unit_state(root, day, &talent, &apps);
            assert_eq!(unit.state, CoverageState::Outstanding, "{day}");
            assert_eq!(unit.owed_by.as_deref(), Some("evidence_changed"), "{day}");
        }
    }

    /// Operator approval, 2026-09-30: once its morning has passed a briefing is a record
    /// of what the owner was told, and nothing regenerates it on its own.
    #[test]
    fn a_briefing_is_frozen_once_its_morning_has_passed() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        fs::remove_file(suggest_path(&apps)).unwrap();
        fs::write(
            talent.join("morning_briefing.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":50,\"hook\":{\"pre\":\"morning_briefing\"}\n}\nBrief the morning.",
        )
        .unwrap();
        utc_journal(root, serde_json::json!({}));
        // D-3 and D-2 are past their morning whatever the hour; D-1's freezes
        // at noon, which the reuse predicate's own test pins.
        let days = closed_days(root, 3);
        for day in &days {
            source(root, day, "# Flow\nMeeting.");
            accept(root, day, &talent, &apps);
        }
        fs::write(
            talent.join("morning_briefing.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":50,\"hook\":{\"pre\":\"morning_briefing\"}\n}\nBrief the morning, differently.",
        )
        .unwrap();
        for day in &days {
            source(root, day, "# Flow\nMeeting, and new evidence.");
        }
        for day in &days[..2] {
            let unit = unit_state(root, day, &talent, &apps);
            assert_eq!(unit.state, CoverageState::Current, "{day} is frozen");
            assert_eq!(unit.earlier_version, Some(AcceptedReuse::FrozenBriefing));
        }
        let today = solstone_core_time::parse_day(&local_day(root, Timestamp::now())).unwrap();
        let cutoff =
            solstone_core_time::day_key(today - jiff::Span::new().days(CONTRACT_REOWE_CLOSED_DAYS));
        solstone_core_journal_config_write::insert_daily_input_since(
            root,
            "location",
            "location-words-1",
            &cutoff,
        )
        .unwrap();
        for day in &days[..2] {
            let unit = unit_state(root, day, &talent, &apps);
            assert_eq!(unit.state, CoverageState::Current, "{day} stays frozen");
            assert_eq!(unit.earlier_version, Some(AcceptedReuse::FrozenBriefing));
        }

        // A later attempt that failed or was cut short keeps the accepted
        // result: a past briefing is not unfrozen by a failed re-run.
        let briefing = |day: &str| DailyUnitIdentity::new(day, "morning_briefing", None);
        for status in [
            DailyUnitStatus::Failed,
            DailyUnitStatus::Unfinished,
            DailyUnitStatus::Capped,
        ] {
            let mut record = load_daily_unit_record(root, &briefing(&days[0]))
                .unwrap()
                .unwrap();
            record.status = status;
            save_daily_unit_record(root, &record).unwrap();
            let unit = unit_state(root, &days[0], &talent, &apps);
            assert_eq!(
                unit.state,
                CoverageState::Current,
                "{status:?} leaves it frozen"
            );
        }
        // A frozen briefing whose file is gone is not regenerated.
        let mut record = load_daily_unit_record(root, &briefing(&days[0]))
            .unwrap()
            .unwrap();
        record.status = DailyUnitStatus::Committed;
        let accepted = record.accepted.as_mut().unwrap();
        accepted.status = DailyUnitStatus::Committed;
        accepted.receipts = vec![
            serde_json::json!({"kind": "owner_action", "state": "committed", "action_id": "a", "token": "t"}),
            serde_json::json!({"kind": "required_artifact", "path": "chronicle/gone.json", "sha256": "0".repeat(64)}),
        ];
        save_daily_unit_record(root, &record).unwrap();
        let unit = unit_state(root, &days[0], &talent, &apps);
        assert_eq!(
            unit.state,
            CoverageState::Current,
            "a frozen briefing stays frozen whatever became of its file"
        );
        // A newer attempt that committed an owner write resumes instead.
        let mut record = load_daily_unit_record(root, &briefing(&days[0]))
            .unwrap()
            .unwrap();
        record.status = DailyUnitStatus::Failed;
        record.receipts = vec![
            serde_json::json!({"kind": "owner_action", "state": "committed", "action_id": "b", "token": "u"}),
        ];
        save_daily_unit_record(root, &record).unwrap();
        let unit = unit_state(root, &days[0], &talent, &apps);
        assert_eq!(unit.state, CoverageState::Outstanding);
        // A conflict with the owner is never kept.
        let mut record = load_daily_unit_record(root, &briefing(&days[1]))
            .unwrap()
            .unwrap();
        record.status = DailyUnitStatus::Conflicting;
        save_daily_unit_record(root, &record).unwrap();
        let unit = unit_state(root, &days[1], &talent, &apps);
        assert_eq!(unit.state, CoverageState::Outstanding);
        assert_eq!(unit.owed_by.as_deref(), Some("conflict"));
        // A sentinel reset unfreezes the briefing and marks it Outstanding.
        let mut record = load_daily_unit_record(root, &briefing(&days[0]))
            .unwrap()
            .unwrap();
        record.evidence_revision = "owner-reprocess".into();
        record.contract_digest = "owner-reprocess".into();
        record.status = DailyUnitStatus::Unfinished;
        record.receipts.clear();
        save_daily_unit_record(root, &record).unwrap();
        let unit = unit_state(root, &days[0], &talent, &apps);
        assert_eq!(
            unit.state,
            CoverageState::Outstanding,
            "owner-reprocess sentinel must unfreeze accepted reuse"
        );
        assert_eq!(unit.earlier_version, None);
    }

    #[test]
    fn daily_input_since_day_is_local_midnight_minus_seven() {
        let zone = solstone_core_time::zone("America/Denver").unwrap();
        let before_midnight: Timestamp = "2026-10-12T05:59:59Z".parse().unwrap();
        let at_midnight: Timestamp = "2026-10-12T06:00:00Z".parse().unwrap();
        assert_eq!(daily_input_since_day(before_midnight, &zone, 7), "20261004");
        assert_eq!(daily_input_since_day(at_midnight, &zone, 7), "20261005");
    }

    #[test]
    fn read_daily_coverage_on_a_journal_with_no_config_file_creates_none() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        source(root, "20260910", "# Flow\nMeeting.");
        let coverage = read_daily_coverage_with_roots(root, "20260910", &talent, &apps).unwrap();
        assert!(!coverage.units.is_empty());
        assert!(!root.join("config/journal.json").exists());
    }

    #[test]
    fn activation_reowes_exactly_seven_closed_days() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        utc_journal(root, serde_json::json!({}));
        let zone = solstone_core_time::zone("UTC").unwrap();
        let now: Timestamp = "2026-10-12T15:00:00Z".parse().unwrap();
        let wall = jiff::tz::Offset::UTC.to_datetime(now);
        let today = wall.date();
        let days: Vec<String> = (1..=120)
            .rev()
            .map(|back| solstone_core_time::day_key(today - jiff::Span::new().days(back)))
            .collect();
        for day in &days {
            source(root, day, "# Flow\nMeeting.");
            accept_named(root, day, SUGGEST, &talent, &apps);
        }
        fs::write(
            talent.join("morning_briefing.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":50,\"hook\":{\"pre\":\"morning_briefing\"}\n}\nBrief the morning.",
        )
        .unwrap();
        let briefing_day = solstone_core_time::day_key(today - jiff::Span::new().days(3));
        accept_named(root, &briefing_day, "morning_briefing", &talent, &apps);
        let cutoff = daily_input_since_day(now, &zone, 7);
        assert_eq!(
            cutoff,
            solstone_core_time::day_key(today - jiff::Span::new().days(CONTRACT_REOWE_CLOSED_DAYS))
        );
        assert_eq!(
            solstone_core_journal_config_write::insert_daily_input_since(
                root,
                "location",
                "location-words-1",
                &cutoff
            )
            .unwrap(),
            cutoff
        );
        let configs = daily_configs(root, &talent, &apps).unwrap();
        let suggestion = configs.iter().find(|config| config.key == SUGGEST).unwrap();
        let briefing = configs
            .iter()
            .find(|config| config.key == "morning_briefing")
            .unwrap();
        let evidence = |config: &solstone_core_talent_config::TalentConfig, day: &str| {
            let facet = (config.key == SUGGEST).then_some("work");
            crate::daily_evidence::compute_daily_evidence(
                root,
                day,
                &config.key,
                &config.metadata,
                &config.body,
                facet,
                None,
            )
            .unwrap()
        };
        let mut reowed = Vec::new();
        for day in &days {
            let record = load_daily_unit_record(root, &suggest(day))
                .unwrap()
                .unwrap();
            let current = evidence(suggestion, day);
            let reuse = accepted_reuse(root, &record, &current, wall);
            let date = solstone_core_time::parse_day(day).unwrap();
            if date >= solstone_core_time::parse_day(&cutoff).unwrap() {
                assert_eq!(reuse, None, "{day}");
                reowed.push(day.clone());
            } else {
                assert_eq!(reuse, Some(None), "{day}");
                assert_eq!(record.evidence_revision, current.revision, "{day}");
                assert_eq!(record.contract_digest, current.contract, "{day}");
                assert_ne!(reuse, Some(Some(AcceptedReuse::EarlierContract)));
            }
        }
        assert_eq!(reowed.len(), CONTRACT_REOWE_CLOSED_DAYS as usize);
        let briefing_record = load_daily_unit_record(
            root,
            &DailyUnitIdentity::new(&briefing_day, "morning_briefing", None),
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            accepted_reuse(
                root,
                &briefing_record,
                &evidence(briefing, &briefing_day),
                wall
            ),
            Some(Some(AcceptedReuse::FrozenBriefing))
        );
        let later = now + jiff::SignedDuration::from_hours(24 * 3);
        let later_cutoff = daily_input_since_day(later, &zone, 7);
        assert_ne!(later_cutoff, cutoff);
        assert_eq!(
            solstone_core_journal_config_write::insert_daily_input_since(
                root,
                "location",
                "location-words-1",
                &later_cutoff
            )
            .unwrap(),
            cutoff
        );
        let stored = solstone_core_journal_config::read_journal_config(root)
            .unwrap()
            .config
            .unwrap();
        assert_eq!(
            stored["daily_inputs"]["location"]["location-words-1"].as_str(),
            Some(cutoff.as_str())
        );
        source(root, &days[0], "# Flow\nA different meeting.");
        let oldest = load_daily_unit_record(root, &suggest(&days[0]))
            .unwrap()
            .unwrap();
        assert_eq!(
            accepted_reuse(root, &oldest, &evidence(suggestion, &days[0]), wall),
            None
        );
        let recent = days.last().unwrap();
        source(root, recent, "# Flow\nA different meeting.");
        let recent_record = load_daily_unit_record(root, &suggest(recent))
            .unwrap()
            .unwrap();
        assert_eq!(
            accepted_reuse(root, &recent_record, &evidence(suggestion, recent), wall),
            None
        );
        let open = solstone_core_time::day_key(today);
        source(root, &open, "# Flow\nMeeting.");
        accept_named(root, &open, SUGGEST, &talent, &apps);
        fs::write(
            suggest_path(&apps),
            suggest_talent("Propose durable facts, differently."),
        )
        .unwrap();
        let rewritten = daily_configs(root, &talent, &apps).unwrap();
        let suggestion = rewritten
            .iter()
            .find(|config| config.key == SUGGEST)
            .unwrap();
        for day in days.iter().skip(1).chain(std::iter::once(&open)) {
            let record = load_daily_unit_record(root, &suggest(day))
                .unwrap()
                .unwrap();
            let current = evidence(suggestion, day);
            let reuse = accepted_reuse(root, &record, &current, wall);
            let date = solstone_core_time::parse_day(day).unwrap();
            if date < today - jiff::Span::new().days(CONTRACT_REOWE_CLOSED_DAYS) {
                assert_eq!(reuse, Some(Some(AcceptedReuse::EarlierContract)), "{day}");
            } else {
                assert_eq!(reuse, None, "{day}");
            }
        }
    }

    #[test]
    fn daily_failure_capped_confidential_access_ended() {
        for count in 0..10 {
            assert!(!daily_failure_capped("confidential_access_ended", count));
        }
    }

    /// What the change that made Strava's tiles body data costs, measured. The
    /// journal: two facets, `work` and `home`, owner zone UTC. Ten shared days,
    /// at 2, 3, 4 and 8 to 14 days before today (three of them inside the last
    /// seven): each holds a capture segment classified `work`, and a Strava
    /// workout Sense read, whose `talents/facets.json` and Sense row chose `home`
    /// on the first five and `work` on the rest. Two Strava-only days, 20 and 21
    /// days back, and two capture-only days, 6 and 15 days back (6 is within
    /// D+1..D+7 of the shared day 8 days back). Before the change every unit of
    /// every day was accepted against evidence that counted the workout and the
    /// Sense row, and a tile with `home` made `home` active, as they did then;
    /// the journal is then put in its stored form and read again.
    #[test]
    fn the_strava_switch_reowes_two_units_per_shared_day_and_nothing_else() {
        let journal = tempfile::tempdir().unwrap();
        let root = journal.path();
        let (talent, apps) = package_roots().unwrap();
        fs::create_dir_all(root.join("config")).unwrap();
        fs::write(
            root.join("config/journal.json"),
            r#"{"identity":{"timezone":"UTC"}}"#,
        )
        .unwrap();
        for facet in ["work", "home"] {
            let dir = root.join("facets").join(facet);
            fs::create_dir_all(&dir).unwrap();
            fs::write(dir.join("facet.json"), format!(r#"{{"title":"{facet}"}}"#)).unwrap();
        }
        let today = solstone_core_time::parse_day(&local_day(root, Timestamp::now())).unwrap();
        let day = |back: i64| solstone_core_time::day_key(today - jiff::Span::new().days(back));
        let write = |rel: String, text: &str| {
            let path = root.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        };
        let capture = |d: &str| {
            write(
                format!("chronicle/{d}/default/090000_300/audio.jsonl"),
                r#"{"start":"00:00:01","text":"garden planning with the team"}"#,
            );
            write(
                format!("chronicle/{d}/default/090000_300/talents/facets.json"),
                r#"[{"facet":"work"}]"#,
            );
        };
        // `then` gives the tile and row as they were counted before the change:
        // a tile holding one more file, and a row naming a capture stream.
        let strava = |d: &str, facet: &str, then: bool| {
            let tile = format!("chronicle/{d}/import.strava/070000_300");
            write(
                format!("{tile}/workout.json"),
                r#"{"schema":"solstone.import.strava.tile.v1","activity_id":9,"tile":{"index":0,"count":1},"workout":{"name":"Riverside tempo","type":"Run","distance_m":10200.0}}"#,
            );
            write(format!("{tile}/talents/sense.json"), "{}");
            write(
                format!("{tile}/talents/facets.json"),
                &format!(r#"[{{"facet":"{facet}"}}]"#),
            );
            let marker = root.join(format!("{tile}/then.md"));
            if then {
                fs::write(&marker, "counted").unwrap();
            } else {
                let _ = fs::remove_file(&marker);
            }
            let stream = if then { "phone" } else { "import.strava" };
            write(
                format!("facets/{facet}/activities/{d}.jsonl"),
                &format!(
                    "{}\n",
                    serde_json::json!({"id":"exercise_070000_300","facet":facet,"activity":"exercise",
                        "segments":["070000_300"],"description":"A run along the river.","stream":stream})
                ),
            );
        };
        let shared = [2, 3, 4, 8, 9, 10, 11, 12, 13, 14];
        let facet_of = |index: usize| if index < 5 { "home" } else { "work" };
        let build = |then: bool| {
            for (index, back) in shared.iter().enumerate() {
                capture(&day(*back));
                strava(&day(*back), facet_of(index), then);
            }
            for back in [20, 21] {
                strava(&day(back), "home", then);
            }
            for back in [6, 15] {
                capture(&day(back));
            }
        };
        let all_days = shared
            .iter()
            .chain(&[20, 21, 6, 15])
            .map(|back| day(*back))
            .collect::<Vec<_>>();
        build(true);
        let mut before = 0;
        for d in &all_days {
            for unit in read_daily_coverage_with_roots(root, d, &talent, &apps)
                .unwrap()
                .units
            {
                accept_unit(root, &unit);
                before += 1;
            }
        }
        for d in &all_days {
            assert!(
                read_daily_coverage_with_roots(root, d, &talent, &apps)
                    .unwrap()
                    .state
                    .is_current(),
                "{d}"
            );
        }
        build(false);
        // Strava-only days leave daily work altogether.
        for back in [20, 21] {
            assert!(solstone_core_segment::day_holds_nothing_the_owner_did(
                root,
                &day(back)
            ));
        }
        let mut owed = std::collections::BTreeSet::new();
        let mut remaining = 0;
        for d in all_days
            .iter()
            .filter(|d| !solstone_core_segment::day_holds_nothing_the_owner_did(root, d))
        {
            for unit in read_daily_coverage_with_roots(root, d, &talent, &apps)
                .unwrap()
                .units
            {
                remaining += 1;
                if unit.state.is_owed() {
                    owed.insert((
                        unit.identity.day.clone(),
                        unit.identity.name.clone(),
                        unit.identity.facet.clone().unwrap_or_default(),
                    ));
                }
            }
        }
        let mut expected = shared
            .iter()
            .flat_map(|back| {
                [
                    ("entities:entity_observer", "work"),
                    ("entities:entity_suggest", "work"),
                    ("experiences_detect", ""),
                ]
                .map(|(name, facet)| (day(*back), name.to_owned(), facet.to_owned()))
            })
            .collect::<std::collections::BTreeSet<_>>();
        for (index, back) in shared.iter().enumerate() {
            if facet_of(index) == "work" {
                expected.insert((
                    day(*back),
                    "experiences_detect_facet".to_owned(),
                    "work".to_owned(),
                ));
            }
        }
        assert_eq!(owed, expected);
        // Each owed unit is one generate talent run: one model call.
        let configs = daily_configs(root, &talent, &apps).unwrap();
        for (_, name, _) in &owed {
            let config = configs.iter().find(|config| &config.key == name).unwrap();
            assert_eq!(
                config.metadata.get("type").and_then(Value::as_str),
                Some("generate"),
                "{name}"
            );
        }
        assert_eq!(owed.len(), 35);
        // `home`'s units on the days only the workout chose it are no longer
        // read at all: a body tile makes no facet active.
        assert!(remaining < before, "{remaining} < {before}");
        // Thought once again, every day is current, and stays so.
        for d in all_days
            .iter()
            .filter(|d| !solstone_core_segment::day_holds_nothing_the_owner_did(root, d))
        {
            for unit in read_daily_coverage_with_roots(root, d, &talent, &apps)
                .unwrap()
                .units
                .iter()
                .filter(|unit| unit.state.is_owed())
            {
                accept_unit(root, unit);
            }
            assert!(
                read_daily_coverage_with_roots(root, d, &talent, &apps)
                    .unwrap()
                    .state
                    .is_current(),
                "{d}"
            );
        }
    }

    #[test]
    fn morning_briefing_skips_historical_backfill_days_while_preserving_yesterday_and_existing() {
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        utc_journal(root, serde_json::json!({}));
        fs::write(
            talent.join("morning_briefing.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":50,\"hook\":{\"pre\":\"morning_briefing\"}\n}\nBrief the morning.",
        )
        .unwrap();

        let backfill_segment = |day: &str| {
            let seg = root.join(format!("chronicle/{day}/import.email/100000_0"));
            fs::create_dir_all(seg.join("talents")).unwrap();
            fs::write(seg.join("transcript.md"), "Email thread body.").unwrap();
            fs::write(seg.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
        };

        let days = closed_days(root, 4);
        let old_day = &days[0]; // D-4 (age 4 > 1)
        let yesterday = &days[3]; // D-1 (age 1)
        backfill_segment(old_day);
        backfill_segment(yesterday);

        // Historical backfill day (age > 1) never schedules automatic morning_briefing.
        let old_cov = read_daily_coverage_with_roots(root, old_day, &talent, &apps).unwrap();
        assert!(
            !old_cov
                .units
                .iter()
                .any(|u| u.identity.name == "morning_briefing"),
            "historical backfill day should omit morning_briefing: {:?}",
            old_cov.units
        );

        // Yesterday (age == 1) still schedules morning_briefing.
        let yest_cov = read_daily_coverage_with_roots(root, yesterday, &talent, &apps).unwrap();
        assert!(
            yest_cov
                .units
                .iter()
                .any(|u| u.identity.name == "morning_briefing")
        );

        // An existing on-disk morning_briefing.json on D-4 stays visible as frozen Current.
        let mb_path = root.join(format!("chronicle/{old_day}/talents/morning_briefing.json"));
        fs::create_dir_all(mb_path.parent().unwrap()).unwrap();
        fs::write(&mb_path, r#"{"summary":"Existing"}"#).unwrap();
        let frozen_cov = read_daily_coverage_with_roots(root, old_day, &talent, &apps).unwrap();
        let mb_unit = frozen_cov
            .units
            .iter()
            .find(|u| u.identity.name == "morning_briefing")
            .expect("existing briefing stays visible");
        assert_eq!(mb_unit.state, CoverageState::Current);
        assert_eq!(mb_unit.earlier_version, Some(AcceptedReuse::FrozenBriefing));

        // Explicit owner thaw re-opens it as Outstanding.
        crate::owner_ask::record(root, old_day, &[], true, 1).unwrap();
        let thawed_cov = read_daily_coverage_with_roots(root, old_day, &talent, &apps).unwrap();
        let thawed_unit = thawed_cov
            .units
            .iter()
            .find(|u| u.identity.name == "morning_briefing")
            .expect("thawed briefing applies");
        assert_eq!(thawed_unit.state, CoverageState::Outstanding);
    }

    #[test]
    fn daily_coverage_pass_matches_a_direct_read_of_a_past_day() {
        let temp = tempfile::TempDir::new().unwrap();
        let root = temp.path();
        let (talent, apps) = package_roots().unwrap();
        let days = closed_days(root, 2);
        let old_day = &days[0];

        let pass = DailyCoveragePass::load_with_roots(root, &talent, &apps).unwrap();
        let pass_old = pass.read_day(root, old_day).unwrap();
        let direct_old = read_daily_coverage_with_roots(root, old_day, &talent, &apps).unwrap();
        assert_eq!(pass_old.state, direct_old.state);
        assert_eq!(pass_old.units, direct_old.units);
    }

    /// A past day whose briefing was written before results were recorded: the
    /// file is all there is. The fixture's one talent is the briefing.
    fn day_with_only_a_briefing_file() -> (tempfile::TempDir, PathBuf, PathBuf, String) {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let (talent, apps) = (root.join("payload/talent"), root.join("payload/apps"));
        fs::create_dir_all(&talent).unwrap();
        fs::create_dir_all(&apps).unwrap();
        fs::write(
            talent.join("morning_briefing.md"),
            "{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"schedule\":\"daily\",\"priority\":10,\"output\":\"json\",\"hook\":{\"pre\":\"morning_briefing\"}\n}\nprompt",
        )
        .unwrap();
        utc_journal(root, serde_json::json!({}));
        let day = closed_days(root, 3).remove(0);
        source(root, &day, "# Flow\nMeeting.");
        fs::write(
            root.join("chronicle")
                .join(&day)
                .join("talents/morning_briefing.json"),
            r#"{"summary":"old"}"#,
        )
        .unwrap();
        (dir, talent, apps, day)
    }

    #[test]
    fn a_past_briefing_known_only_by_its_file_is_kept_when_a_later_run_left_nothing() {
        let (dir, talent, apps, day) = day_with_only_a_briefing_file();
        let root = dir.path();
        let now = unit_state(root, &day, &talent, &apps);
        assert_eq!(now.earlier_version, Some(AcceptedReuse::FrozenBriefing));
        let kept = |record: &DailyUnitRecord| {
            save_daily_unit_record(root, record).unwrap();
            let unit = unit_state(root, &day, &talent, &apps);
            assert_eq!(
                unit.state == CoverageState::Current,
                unit.earlier_version == Some(AcceptedReuse::FrozenBriefing),
                "{unit:?}"
            );
            unit.state == CoverageState::Current
        };
        let mut record = DailyUnitRecord::new(
            now.identity.clone(),
            &now.evidence_revision,
            &now.contract_digest,
        );
        record.status = DailyUnitStatus::Unfinished;
        assert!(kept(&record));
        record.status = DailyUnitStatus::Failed;
        record.reason_code = Some("provider_unavailable".into());
        record.failure_count = 1;
        assert!(kept(&record));

        for (left, status, evidence, receipt) in [
            ("a conflict", DailyUnitStatus::Conflicting, None, None),
            ("a capped unit", DailyUnitStatus::Capped, None, None),
            (
                "a write that may have landed",
                DailyUnitStatus::Failed,
                None,
                Some("started"),
            ),
            (
                "a write not accepted yet",
                DailyUnitStatus::Failed,
                None,
                Some("committed"),
            ),
            (
                "an owner's rebuild",
                DailyUnitStatus::Unfinished,
                Some(solstone_core_journal_io::OWNER_REPROCESS_SENTINEL),
                None,
            ),
        ] {
            let mut other = record.clone();
            other.status = status;
            if let Some(evidence) = evidence {
                other.evidence_revision = evidence.into();
                other.contract_digest = evidence.into();
            }
            other.receipts = receipt
                .map(|state| {
                    serde_json::json!({"kind": "owner_action", "state": state, "action_id": "a", "token": "t"})
                })
                .into_iter()
                .collect();
            assert!(!kept(&other), "{left}");
        }

        let mut recovering = record.clone();
        recovering.status = DailyUnitStatus::Unfinished;
        recovering.reason_code = Some("daily_publication_recovery".into());
        assert!(!kept(&recovering), "a write being recovered");

        // One with an accepted result is judged by it, so a later run that
        // failed over the same day is still to finish.
        let mut finished = accept_unit(root, &now);
        finished.status = DailyUnitStatus::Failed;
        assert!(!kept(&finished));

        // The owner's own request for the day still has to run.
        assert!(kept(&record));
        crate::work_intent::register(root, &day, false).unwrap();
        assert!(!kept(&record));
    }

    #[test]
    fn only_an_entity_review_is_put_off_for_a_day() {
        let dir = tempfile::tempdir().unwrap();
        for (name, ended) in [
            ("entities:entities_review", true),
            ("entities:entity_suggest", false),
        ] {
            let identity = DailyUnitIdentity::new("20260101", name, Some("work".into()));
            let mut record = DailyUnitRecord::new(identity, "evidence", "contract");
            record.status = DailyUnitStatus::Conflicting;
            record.reason_code = Some("daily_owner_conflict".into());
            record.owner_conflict_kind = Some("merge_proposals_changed".into());
            record.attempt_day = Some("20260101".into());
            assert_eq!(
                review_deferral_ended(&record, "20260102", dir.path()),
                ended,
                "{name}"
            );
        }
    }

    #[test]
    fn a_briefing_file_is_kept_from_noon_the_next_day() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let talents = root.join("chronicle/20260101/talents");
        fs::create_dir_all(&talents).unwrap();
        let identity = DailyUnitIdentity::new("20260101", "morning_briefing", None);
        let at = |hour, minute| {
            unrecorded_briefing_kept(
                root,
                &identity,
                None,
                jiff::civil::date(2026, 1, 2).at(hour, minute, 0, 0),
            )
            .unwrap()
        };
        assert!(!at(12, 0), "there is no briefing");
        fs::write(talents.join("morning_briefing.json"), "{}").unwrap();
        assert!(!at(11, 59));
        assert!(at(12, 0));
        crate::owner_ask::record(root, "20260101", &[], true, 1).unwrap();
        assert!(!at(12, 0), "the owner asked for it again");
    }

    /// When the folder can't be looked into, there may be a briefing in it.
    #[cfg(unix)]
    #[test]
    fn a_briefing_that_cannot_be_looked_for_is_neither_current_nor_owed() {
        let (dir, talent, apps, day) = day_with_only_a_briefing_file();
        let root = dir.path();
        let today = local_day(root, Timestamp::now());
        // Long past the last closed week, and held only by an import.
        let imported = "20200101";
        let segment = root.join("chronicle/20200101/import.email/120000_60");
        fs::create_dir_all(&segment).unwrap();
        fs::write(segment.join("transcript.md"), "Email thread body.").unwrap();
        assert!(!morning_briefing_applies_at(root, imported, &today));
        for day in [day.as_str(), imported] {
            let talents = root.join("chronicle").join(day).join("talents");
            let _ = fs::remove_dir_all(&talents);
            fs::write(&talents, "not a folder").unwrap();
            assert!(morning_briefing_applies_at(root, day, &today), "{day}");
            let coverage = DailyCoveragePass::load_with_roots(root, &talent, &apps)
                .unwrap()
                .read_day_for_discovery(root, day)
                .unwrap();
            let [unit] = coverage.units.as_slice() else {
                panic!("{day}: {:?}", coverage.units);
            };
            assert_eq!(unit.identity.name, "morning_briefing");
            assert_eq!(unit.state, CoverageState::Unreadable, "{day}: {unit:?}");
            // The ordinary reader refuses the day, so nothing takes it for done.
            read_daily_coverage_with_roots(root, day, &talent, &apps).unwrap_err();
        }
    }

    #[test]
    fn a_day_captured_only_through_a_synced_source_is_owed_its_briefing_while_recent() {
        let dir = tempfile::tempdir().unwrap();
        let journal = dir.path();
        utc_journal(journal, serde_json::json!({}));
        fs::create_dir_all(journal.join("streams")).unwrap();
        // The stream began on 2026-06-01; from then on every screenshot
        // arrived the day it was taken.
        fs::write(journal.join("streams/phone_shots.json"), r#"{"name":"phone_shots","kind":"observer","host":null,"platform":null,"created_at":1780315200,"last_day":null,"last_segment":null,"seq":1,"source":"screenshots","cid":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#).unwrap();
        for day in [
            "20260530", "20260601", "20260602", "20260603", "20260608", "20260609",
        ] {
            let seg = journal.join(format!("chronicle/{day}/phone_shots/101500_1"));
            fs::create_dir_all(&seg).unwrap();
            fs::write(seg.join("screenshot_screen.png"), "png").unwrap();
        }
        let today = "20260610";
        assert!(morning_briefing_applies_at(journal, "20260609", today));
        assert!(morning_briefing_applies_at(journal, "20260608", today));
        assert!(morning_briefing_applies_at(journal, "20260603", today));
        // Past the last closed week no day is newly owed anything, so a
        // change of rule never turns older days into work.
        assert!(!morning_briefing_applies_at(journal, "20260602", today));
        // A screenshot from before the stream began is history it brought in.
        assert!(!morning_briefing_applies_at(
            journal, "20260530", "20260602"
        ));
    }

    #[test]
    fn historical_backfill_skips_experience_and_entity_dailies_on_backfill_only_and_closed_mixed_days()
     {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let (talent, apps) = package_roots().unwrap();
        utc_journal(root, serde_json::json!({}));
        for facet in ["work", "personal"] {
            fs::create_dir_all(root.join(format!("facets/{facet}"))).unwrap();
            fs::write(
                root.join(format!("facets/{facet}/facet.json")),
                serde_json::json!({"name": facet}).to_string(),
            )
            .unwrap();
        }
        let days = closed_days(root, 14);
        let old_backfill_day = &days[0];
        let old_mixed_day = &days[1];
        let old_review_follower = &days[3]; // 2 days after old_mixed_day, still age > 7
        let recent_backfill_day = &days[days.len() - 2];

        // 1. Gap 4a: backfill-only day older than 7 days skips ALL daily talents
        // (entities:* + experiences_detect* + morning_briefing), while recent <=7d owes them.
        for day in [old_backfill_day, recent_backfill_day] {
            let seg = root.join(format!("chronicle/{day}/import.email/100000_300"));
            fs::create_dir_all(seg.join("talents")).unwrap();
            fs::write(
                seg.join("conversation_transcript.jsonl"),
                "{\"source\":\"email\"}\n{\"start\":\"00:00:00\",\"text\":\"Hello\"}\n",
            )
            .unwrap();
            fs::write(seg.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
        }
        let old_cov =
            read_daily_coverage_with_roots(root, old_backfill_day, &talent, &apps).unwrap();
        assert_eq!(
            old_cov.state,
            CoverageState::Current,
            "age>7 backfill-only day must owe zero daily units: {:?}",
            old_cov.units
        );
        for name in [
            "experiences_detect_facet",
            "experiences_detect",
            "entities:entity_suggest",
            "entities:entity_observer",
            "entities:entities_review",
        ] {
            let unit = old_cov
                .units
                .iter()
                .find(|u| u.identity.name == name)
                .unwrap_or_else(|| panic!("expected unit {name}"));
            assert_eq!(unit.state, CoverageState::Current, "{name}");
            assert_eq!(unit.evidence_revision, "historical_backfill", "{name}");
        }
        let recent_cov =
            read_daily_coverage_with_roots(root, recent_backfill_day, &talent, &apps).unwrap();
        assert_eq!(
            recent_cov.state,
            CoverageState::Outstanding,
            "age<=7 recent day still owes daily work"
        );

        // 2. Gap 4b: already-closed live days (>7d) keep their accepted daily units when
        // historical import.email arrives on the day or in entities_review's 7-day lookback,
        // and a brand-new facet brought only by historical email does not become newly owed.
        let accept_all_units = |day: &str| {
            let cov = read_daily_coverage_with_roots(root, day, &talent, &apps).unwrap();
            for unit in cov.units {
                let mut record = DailyUnitRecord::new(
                    unit.identity,
                    &unit.evidence_revision,
                    &unit.contract_digest,
                );
                record.status = DailyUnitStatus::CommittedNoOutput;
                record.accepted = Some(AcceptedDailyResult {
                    evidence_revision: unit.evidence_revision,
                    contract_digest: unit.contract_digest,
                    status: DailyUnitStatus::CommittedNoOutput,
                    packet_digest: Some("a".repeat(64)),
                    generated_result: Some(serde_json::json!({"response":"[]","output":"[]"})),
                    receipts: Vec::new(),
                    committed_at_ms: 1,
                });
                save_daily_unit_record(root, &record).unwrap();
            }
        };
        for day in [old_mixed_day, old_review_follower] {
            let live = root.join(format!("chronicle/{day}/default/090000_300"));
            fs::create_dir_all(live.join("talents")).unwrap();
            fs::write(
                live.join("audio.jsonl"),
                "{\"start\":\"00:00:00\",\"text\":\"Live standup discussion.\"}\n",
            )
            .unwrap();
            fs::write(live.join("talents/facets.json"), r#"[{"facet":"work"}]"#).unwrap();
            accept_all_units(day);
        }

        // Now historical import.email lands on old_mixed_day, changing chronicle, work activities,
        // work entity detections (which old_review_follower's -7..-1 review hashes!), and
        // activating a brand-new facet ("personal") strictly via historical email.
        let email_seg = root.join(format!("chronicle/{old_mixed_day}/import.email/140000_300"));
        fs::create_dir_all(email_seg.join("talents")).unwrap();
        fs::write(
            email_seg.join("conversation_transcript.jsonl"),
            "{\"source\":\"email\"}\n{\"start\":\"00:00:00\",\"text\":\"Historical email.\"}\n",
        )
        .unwrap();
        fs::write(
            email_seg.join("talents/facets.json"),
            r#"[{"facet":"work"},{"facet":"personal"}]"#,
        )
        .unwrap();
        fs::create_dir_all(root.join("facets/work/activities")).unwrap();
        fs::write(
            root.join(format!("facets/work/activities/{old_mixed_day}.jsonl")),
            "{\"id\":\"e1\",\"stream\":\"import.email\",\"title\":\"Email\"}\n",
        )
        .unwrap();
        fs::create_dir_all(root.join("facets/work/entities")).unwrap();
        fs::write(
            root.join(format!("facets/work/entities/{old_mixed_day}.jsonl")),
            "{\"name\":\"Casey\",\"type\":\"Person\",\"segments\":[\"import.email/140000_300\"]}\n",
        )
        .unwrap();

        let mixed_after =
            read_daily_coverage_with_roots(root, old_mixed_day, &talent, &apps).unwrap();
        assert_eq!(
            mixed_after.state,
            CoverageState::Current,
            "mixed closed day >7d must stay Current after historical email lands: {:?}",
            mixed_after.units
        );
        for name in [
            "experiences_detect",
            "experiences_detect_facet",
            "entities:entity_suggest",
            "entities:entity_observer",
        ] {
            let work_unit = mixed_after
                .units
                .iter()
                .find(|u| {
                    u.identity.name == name
                        && (u.identity.facet.is_none()
                            || u.identity.facet.as_deref() == Some("work"))
                })
                .unwrap_or_else(|| panic!("expected work unit {name}"));
            assert_eq!(work_unit.state, CoverageState::Current, "{name}");
            assert_eq!(
                work_unit.earlier_version,
                Some(AcceptedReuse::HistoricalBackfill),
                "{name}"
            );
        }
        let personal_suggest = mixed_after
            .units
            .iter()
            .find(|u| {
                u.identity.name == "entities:entity_suggest"
                    && u.identity.facet.as_deref() == Some("personal")
            })
            .expect("personal unit");
        assert_eq!(personal_suggest.state, CoverageState::Current);
        assert_eq!(personal_suggest.evidence_revision, "historical_backfill");

        // Follower day whose entities_review reads -7..=-1 also stays Current.
        let follower_after =
            read_daily_coverage_with_roots(root, old_review_follower, &talent, &apps).unwrap();
        assert_eq!(
            follower_after.state,
            CoverageState::Current,
            "follower day entities_review must stay Current after email lands in -7..-1: {:?}",
            follower_after.units
        );
        let follower_review = follower_after
            .units
            .iter()
            .find(|u| u.identity.name == "entities:entities_review")
            .expect("follower review unit");
        assert_eq!(
            follower_review.earlier_version,
            Some(AcceptedReuse::HistoricalBackfill)
        );

        // Explicit owner thaw (e.g. Trash delete or correction) still re-opens the day.
        crate::owner_ask::record(root, old_mixed_day, &[], true, 1).unwrap();
        let thawed = read_daily_coverage_with_roots(root, old_mixed_day, &talent, &apps).unwrap();
        assert_eq!(
            thawed.state,
            CoverageState::Outstanding,
            "owner thaw must still re-open a mixed closed day"
        );
    }

    #[test]
    fn daily_coverage_pass_matches_direct_reads_across_consecutive_days() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let (talent, apps) = package_roots().unwrap();
        let put = |rel: &str, body: &str| {
            let path = root.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, body).unwrap();
        };
        for (day, text) in [
            ("20260908", "first day transcript"),
            ("20260909", "second day transcript"),
            ("20260910", "third day transcript"),
        ] {
            put(
                &format!("chronicle/{day}/phone.audio/090000_60/audio_transcript.md"),
                text,
            );
            put(
                &format!("facets/work/activities/{day}.jsonl"),
                &format!(r#"{{"id":"a-{day}","source":"observed","summary":"note"}}"#),
            );
            put(
                &format!("facets/work/entities/{day}.jsonl"),
                &format!(r#"{{"name":"Entity-{day}"}}"#),
            );
        }
        put("facets/work/facet.json", r#"{"name":"work"}"#);

        let pass = DailyCoveragePass::load_with_roots(root, &talent, &apps).unwrap();
        for day in ["20260908", "20260909", "20260910"] {
            let via_pass = pass.read_day(root, day).unwrap();
            let direct = read_daily_coverage_with_roots(root, day, &talent, &apps).unwrap();
            assert_eq!(via_pass.state, direct.state, "{day}");
            assert_eq!(via_pass.units, direct.units, "{day}");
        }
    }

    /// The run saves its receipt from a read of its own and discovery checks it
    /// through a pass. `work-home` comes before `work` by path and after it by
    /// folder name, so a receipt stands only if both read one order.
    #[test]
    fn a_receipt_over_every_facet_stands_until_an_activity_changes() {
        const DETECT: &str = "experiences_detect";
        let (dir, talent, apps) = fixture();
        let root = dir.path();
        utc_journal(root, serde_json::json!({}));
        fs::write(
            talent.join("experiences_detect.md"),
            format!(
                "{{\n\"type\":\"generate\",\"max_output_tokens\":1024,\"output\":\"json\",\"schedule\":\"daily\",\"priority\":65,\"hook\":{{\"pre\":\"{DETECT}\",\"post\":\"{DETECT}\"}}\n}}\nArbitrate."
            ),
        )
        .unwrap();
        let day = &closed_days(root, 2)[1];
        source(root, day, "# Flow\nMeeting.");
        let activity = |facet: &str, title: &str| {
            let dir = root.join("facets").join(facet);
            fs::create_dir_all(dir.join("activities")).unwrap();
            fs::write(dir.join("facet.json"), format!(r#"{{"title":"{facet}"}}"#)).unwrap();
            fs::write(
                dir.join("activities").join(format!("{day}.jsonl")),
                serde_json::json!({"id":"meeting","source":"user","title":title}).to_string(),
            )
            .unwrap();
        };
        activity("work", "Planning");
        activity("work-home", "Chores");

        let configs = daily_configs(root, &talent, &apps).unwrap();
        let config = configs.iter().find(|config| config.key == DETECT).unwrap();
        let finish = || {
            let evidence = compute_daily_evidence(
                root,
                day,
                &config.key,
                &config.metadata,
                &config.body,
                None,
                None,
            )
            .unwrap();
            let record = accept_named(root, day, DETECT, &talent, &apps);
            assert_eq!(record.evidence_revision, evidence.revision);
            assert_eq!(record.contract_digest, evidence.contract);
        };
        let pass = DailyCoveragePass::load_with_roots(root, &talent, &apps).unwrap();
        let unit = |name: &str| {
            pass.read_day(root, day)
                .unwrap()
                .units
                .into_iter()
                .find(|unit| unit.identity.name == name)
                .unwrap()
        };
        let owed = |reason: &str| {
            let unit = unit(DETECT);
            assert_eq!(unit.state, CoverageState::Outstanding, "{reason}");
            assert_eq!(unit.owed_by.as_deref(), Some(reason));
        };
        let stands = || {
            let unit = unit(DETECT);
            assert_eq!(unit.state, CoverageState::Current, "{:?}", unit.owed_by);
            assert_eq!(unit.earlier_version, None);
        };

        owed("never_made");
        finish();
        stands();
        // The day still tells a finished unit from one never made.
        assert_eq!(unit(SUGGEST).state, CoverageState::Outstanding);
        activity("work", "Planning, moved");
        owed("evidence_changed");
        finish();
        stands();
        activity("work-home", "Chores, moved");
        owed("evidence_changed");
        finish();
        stands();
    }
}
