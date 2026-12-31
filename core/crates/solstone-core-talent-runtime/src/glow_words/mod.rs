// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Private daily Glow words talent.
//!
//! Tends the owner's personal Glow words ledger once per closed local day using
//! deterministic high-signal context gathering, an adaptive half-life decay
//! model, and a single structured Generate call whose inputs, outputs, and
//! run state remain strictly private under `config/glow/`.

pub mod context;
pub mod decay;
pub mod store;
#[cfg(test)]
mod tests;

use std::path::Path;

use jiff::{Span, Timestamp};
use serde_json::Value;
use solstone_core_generate::{
    ContentPart, GenerateExecutor, GenerateRequest, GenerateResponse, OneShotClient,
};
use solstone_core_generate_wire::PRIVATE_GLOW_WORDS_CONTEXT;
use solstone_core_time::day_key;

use self::context::{OwnerContext, gather_day_context, load_entity_catalog, privacy_unreadable};
use self::decay::{ModelDelta, WordsLedger, apply_post_hook};
use self::store::{
    IN_FLIGHT_LEASE_MS, LedgerRead, OUTCOME_CORRUPT_LEDGER_DEFERRED, OUTCOME_EXECUTOR_ERROR,
    OUTCOME_INVALID_OUTPUT, OUTCOME_OK, OUTCOME_QUIET, OUTCOME_RECOVERED_PROJECTION,
    OUTCOME_REFUSED, WordsState, clear_in_flight_locked, hold_private_state_lock,
    is_retend_eligible, plan_days_to_tend, publish_day_locked, publish_projection_only,
    read_ledger, read_state, record_corrupt_ledger_deferred_locked, record_failure_backoff_locked,
    record_quiet_empty_locked, resolve_state_with_ledger, words_dir, write_state,
};

pub const PROMPT_TEMPLATE: &str = include_str!("prompt.md");
pub const OUTPUT_SCHEMA_JSON: &str = include_str!("glow_words.schema.json");

const TEMPERATURE: f64 = 0.2;
const MAX_OUTPUT_TOKENS: u64 = 2048;
const GENERATE_TIMEOUT_S: f64 = 90.0;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RefreshOutcome {
    UpToDate,
    BackoffActive,
    RecoveredProjection {
        day: String,
    },
    Tended {
        days: Vec<String>,
        model_calls: usize,
    },
    QuietNoData,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PostDiscoveryAction {
    None,
    QuietTick,
    NeedsInference,
}

#[must_use]
pub fn render_prompt(owner_name: &str) -> String {
    let trimmed = owner_name.trim();
    let display = if trimmed.is_empty() { "Owner" } else { trimmed };
    PROMPT_TEMPLATE.replace("{owner_name}", display)
}

#[must_use]
pub fn output_schema() -> Value {
    serde_json::from_str(OUTPUT_SCHEMA_JSON).expect("bundled glow_words.schema.json is valid JSON")
}

#[must_use]
pub fn local_yesterday(journal: &Path, now: Timestamp) -> Option<String> {
    let zone = solstone_core_journal_config::owner_zone(journal);
    let today = now.to_zoned_datetime(zone).date();
    today.checked_sub(Span::new().days(1)).ok().map(day_key)
}

pub struct CancellableOneShotExecutor<F> {
    client: OneShotClient,
    cancelled: F,
}

impl<F> GenerateExecutor for CancellableOneShotExecutor<F>
where
    F: Fn() -> bool + Send + Sync,
{
    fn execute(
        &self,
        request: &GenerateRequest,
    ) -> Result<GenerateResponse, solstone_core_generate::ClientError> {
        self.client.execute_cancellable(request, &self.cancelled)
    }
}

pub fn default_executor(journal: &Path) -> Result<OneShotClient, String> {
    let journal_utf8 = journal
        .to_str()
        .ok_or_else(|| "glow words: journal path is not UTF-8".to_owned())?;
    OneShotClient::sibling()
        .map(|client| client.with_env("SOLSTONE_JOURNAL", journal_utf8))
        .map_err(|_| "glow words: generate client unavailable".to_owned())
}

pub fn default_cancellable_executor<F>(
    journal: &Path,
    cancelled: F,
) -> Result<CancellableOneShotExecutor<F>, String>
where
    F: Fn() -> bool + Send + Sync,
{
    Ok(CancellableOneShotExecutor {
        client: default_executor(journal)?,
        cancelled,
    })
}

fn parse_model_delta(text: &str) -> Option<ModelDelta> {
    let trimmed = text.trim();
    let candidate = if let Some(rest) = trimmed.strip_prefix("```") {
        let after_header = rest
            .split_once('\n')
            .map_or(rest, |(_, body)| body)
            .trim_end();
        after_header
            .strip_suffix("```")
            .unwrap_or(after_header)
            .trim()
    } else {
        trimmed
    };
    serde_json::from_str::<ModelDelta>(candidate).ok()
}

fn build_request(owner_name: &str, full_context: String) -> GenerateRequest {
    GenerateRequest {
        id: None,
        context: PRIVATE_GLOW_WORDS_CONTEXT.to_owned(),
        contents: vec![ContentPart::Text { text: full_context }],
        overflow_text: None,
        system_instruction: Some(render_prompt(owner_name)),
        temperature: TEMPERATURE,
        max_output_tokens: MAX_OUTPUT_TOKENS,
        timeout_s: Some(GENERATE_TIMEOUT_S),
        json_output: true,
        json_schema: Some(output_schema()),
        attempt_index: 0,
        exclusive_admission: false,
        transport_retries: None,
    }
}

/// Fast lockless pre-check used after a work-discovery pass to decide whether
/// `yesterday` needs nothing, an inline quiet decay/recovery tick (0 model
/// calls), or a background inference pass.
#[must_use]
pub fn plan_post_discovery_action(
    journal: &Path,
    now: Timestamp,
    yesterday_awaits_daily: bool,
) -> PostDiscoveryAction {
    let Some(yesterday) = local_yesterday(journal, now) else {
        return PostDiscoveryAction::None;
    };
    let ledger_read = read_ledger(journal);
    let state = resolve_state_with_ledger(read_state(journal), &ledger_read);

    if let LedgerRead::Valid(ref ledger) = ledger_read
        && ledger.last_tended_day.as_deref() > state.last_tended_day.as_deref()
    {
        return if privacy_unreadable(journal) {
            PostDiscoveryAction::None
        } else {
            PostDiscoveryAction::QuietTick
        };
    }
    if !is_retend_eligible(&state, &yesterday, false)
        && state.last_tended_day.as_deref() >= Some(yesterday.as_str())
    {
        return PostDiscoveryAction::None;
    }
    if state.last_attempted_day.as_deref() == Some(yesterday.as_str())
        && state.last_outcome.as_deref() == Some(OUTCOME_CORRUPT_LEDGER_DEFERRED)
    {
        return PostDiscoveryAction::None;
    }
    if state
        .next_retry_after_ms
        .is_some_and(|until| now.as_millisecond() < until)
    {
        return PostDiscoveryAction::None;
    }
    if state
        .in_flight_until_ms
        .is_some_and(|until| now.as_millisecond() < until)
    {
        return PostDiscoveryAction::None;
    }
    if yesterday_awaits_daily || privacy_unreadable(journal) {
        return PostDiscoveryAction::None;
    }

    let days = plan_days_to_tend(journal, &yesterday, &state, false);
    if days.is_empty() {
        return PostDiscoveryAction::None;
    }

    let working_ledger = match ledger_read {
        LedgerRead::Valid(ledger) => ledger,
        LedgerRead::Absent | LedgerRead::Corrupt => WordsLedger::default(),
    };
    if days.len() == 1 {
        let owner = OwnerContext::load(journal);
        let catalog = load_entity_catalog(journal, &owner);
        let ctx = gather_day_context(journal, &days[0], &working_ledger, &catalog, &owner);
        if !ctx.has_today_content {
            return PostDiscoveryAction::QuietTick;
        }
    }
    PostDiscoveryAction::NeedsInference
}

/// Execute only a quiet decay or crash-projection recovery tick for `yesterday`
/// without constructing or invoking a model executor.
///
/// When `yesterday_awaits_daily` is `true`, recovers any stale projection left
/// by an earlier crash without prematurely tending or decaying `yesterday`.
pub fn run_quiet_tick(
    journal: &Path,
    now: Timestamp,
    yesterday_awaits_daily: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<RefreshOutcome, String> {
    let Some(yesterday) = local_yesterday(journal, now) else {
        return Ok(RefreshOutcome::UpToDate);
    };
    let no_model =
        |_: &GenerateRequest| -> Result<GenerateResponse, solstone_core_generate::ClientError> {
            Err(solstone_core_generate::ClientError::Resolve(
                "quiet tick does not invoke model".to_owned(),
            ))
        };
    refresh_day_internal(
        journal,
        &yesterday,
        now,
        &no_model,
        checkpoint,
        false,
        true,
        yesterday_awaits_daily,
    )
}

/// Tend Glow words after `daily_lifecycle` completes `completed_day`.
///
/// Immune to historical backfills and open-day runs: only acts when
/// `completed_day == local_yesterday(journal, now)`.
pub fn refresh_after_daily_with_executor(
    journal: &Path,
    completed_day: &str,
    now: Timestamp,
    executor: &dyn GenerateExecutor,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<RefreshOutcome, String> {
    let Some(yesterday) = local_yesterday(journal, now) else {
        return Ok(RefreshOutcome::UpToDate);
    };
    if completed_day != yesterday {
        return Ok(RefreshOutcome::UpToDate);
    }
    refresh_day_internal(
        journal,
        completed_day,
        now,
        executor,
        checkpoint,
        true,
        false,
        false,
    )
}

/// Tend Glow words up through closed `target_day` using `executor`.
pub fn refresh_for_day_with_executor(
    journal: &Path,
    target_day: &str,
    now: Timestamp,
    executor: &dyn GenerateExecutor,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<RefreshOutcome, String> {
    refresh_day_internal(
        journal, target_day, now, executor, checkpoint, false, false, false,
    )
}

struct InitialPlan {
    days_to_tend: Vec<String>,
    working_ledger: WordsLedger,
    ledger_was_corrupt: bool,
    has_existing_words_dir: bool,
    recovered_day: Option<String>,
    owned_lease_ms: Option<i64>,
    early_outcome: Option<RefreshOutcome>,
}

fn prepare_plan_locked(
    journal: &Path,
    target_day: &str,
    now_ms: i64,
    allow_quiet_retend: bool,
    target_awaits_daily: bool,
    checkpoint: &dyn Fn() -> Result<(), String>,
) -> Result<InitialPlan, String> {
    let _lock = hold_private_state_lock(journal, checkpoint)?;

    let ledger_read = read_ledger(journal);
    let mut state = resolve_state_with_ledger(read_state(journal), &ledger_read);
    let has_existing_words_dir = words_dir(journal)
        .try_exists()
        .map_err(|_| "glow words: failed to inspect words directory".to_owned())?;

    let mut recovered_day = None;
    if let LedgerRead::Valid(ref ledger) = ledger_read
        && let Some(ref ledger_day) = ledger.last_tended_day
        && state.last_tended_day.as_deref() < Some(ledger_day.as_str())
    {
        publish_projection_only(journal, ledger)?;
        state = WordsState {
            version: 1,
            last_tended_day: Some(ledger_day.clone()),
            last_attempted_day: Some(ledger_day.clone()),
            last_outcome: Some(OUTCOME_RECOVERED_PROJECTION.to_owned()),
            consecutive_failures: 0,
            next_retry_after_ms: None,
            in_flight_until_ms: None,
            pending_retend_day: None,
        };
        write_state(journal, &state)?;
        recovered_day = Some(ledger_day.clone());
    }

    let retend_eligible = is_retend_eligible(&state, target_day, allow_quiet_retend);

    if target_awaits_daily
        || (!retend_eligible && state.last_tended_day.as_deref() >= Some(target_day))
    {
        let early = if let Some(day) = recovered_day.clone() {
            RefreshOutcome::RecoveredProjection { day }
        } else {
            RefreshOutcome::UpToDate
        };
        return Ok(InitialPlan {
            days_to_tend: Vec::new(),
            working_ledger: WordsLedger::default(),
            ledger_was_corrupt: false,
            has_existing_words_dir,
            recovered_day,
            owned_lease_ms: None,
            early_outcome: Some(early),
        });
    }

    if state
        .next_retry_after_ms
        .is_some_and(|until| now_ms < until)
        || state.in_flight_until_ms.is_some_and(|until| now_ms < until)
    {
        return Ok(InitialPlan {
            days_to_tend: Vec::new(),
            working_ledger: WordsLedger::default(),
            ledger_was_corrupt: false,
            has_existing_words_dir,
            recovered_day,
            owned_lease_ms: None,
            early_outcome: Some(RefreshOutcome::BackoffActive),
        });
    }

    let days_to_tend = plan_days_to_tend(journal, target_day, &state, allow_quiet_retend);
    let mut owned_lease_ms = None;
    if !days_to_tend.is_empty() {
        let lease = now_ms.saturating_add(IN_FLIGHT_LEASE_MS);
        state.in_flight_until_ms = Some(lease);
        if retend_eligible {
            state.pending_retend_day = Some(target_day.to_owned());
        }
        write_state(journal, &state)?;
        owned_lease_ms = Some(lease);
    }
    let (working_ledger, ledger_was_corrupt) = match ledger_read {
        LedgerRead::Valid(ledger) => (ledger, false),
        LedgerRead::Absent => (WordsLedger::default(), false),
        LedgerRead::Corrupt => (WordsLedger::default(), true),
    };

    Ok(InitialPlan {
        days_to_tend,
        working_ledger,
        ledger_was_corrupt,
        has_existing_words_dir,
        recovered_day,
        owned_lease_ms,
        early_outcome: None,
    })
}

#[allow(clippy::too_many_arguments)]
fn refresh_day_internal(
    journal: &Path,
    target_day: &str,
    now: Timestamp,
    executor: &dyn GenerateExecutor,
    checkpoint: &dyn Fn() -> Result<(), String>,
    allow_quiet_retend: bool,
    quiet_only: bool,
    target_awaits_daily: bool,
) -> Result<RefreshOutcome, String> {
    checkpoint().map_err(|_| "glow words: cancelled".to_owned())?;
    let started = std::time::Instant::now();
    let now_ms = now.as_millisecond();
    let current_now_ms =
        || now_ms.saturating_add(i64::try_from(started.elapsed().as_millis()).unwrap_or(i64::MAX));

    // Until all that says what is private can be read, nothing is learned or
    // written, and the day waits.
    let owner = OwnerContext::load(journal);
    let catalog = load_entity_catalog(journal, &owner);
    if catalog.unreadable {
        return Ok(RefreshOutcome::UpToDate);
    }

    // Phase A: brief lock to inspect state, recover projections, and plan days.
    let plan = prepare_plan_locked(
        journal,
        target_day,
        now_ms,
        allow_quiet_retend,
        target_awaits_daily,
        checkpoint,
    )?;
    if let Some(early) = plan.early_outcome {
        return Ok(early);
    }
    if plan.days_to_tend.is_empty() {
        return Ok(match plan.recovered_day {
            Some(day) => RefreshOutcome::RecoveredProjection { day },
            None => RefreshOutcome::UpToDate,
        });
    }

    // Phase B: NO lock held across context gathering and model inference.
    let mut working_ledger = plan.working_ledger;
    let mut ledger_was_corrupt = plan.ledger_was_corrupt;
    let mut has_existing_words_dir = plan.has_existing_words_dir;
    let mut owned_lease_ms = plan.owned_lease_ms;
    let mut tended_days = Vec::new();
    let mut model_calls = 0usize;

    let total_days = plan.days_to_tend.len();
    for (idx, day) in plan.days_to_tend.iter().enumerate() {
        let next_lease =
            (idx + 1 < total_days).then(|| current_now_ms().saturating_add(IN_FLIGHT_LEASE_MS));
        if checkpoint().is_err() {
            return Err("glow words: cancelled".to_owned());
        }
        let ctx = gather_day_context(journal, day, &working_ledger, &catalog, &owner);
        let catalog = catalog.on_day(&ctx.private);

        if !ctx.has_today_content {
            if ledger_was_corrupt && has_existing_words_dir {
                // Keep scanning later days in a multi-day catch-up window so a
                // subsequent non-quiet day can still recover the corrupt ledger.
                continue;
            }
            if working_ledger.entries.is_empty() && working_ledger.last_tended_day.is_none() {
                if !record_quiet_empty_locked(journal, day, next_lease, checkpoint)? {
                    return Ok(if tended_days.is_empty() {
                        RefreshOutcome::UpToDate
                    } else {
                        RefreshOutcome::Tended {
                            days: tended_days,
                            model_calls,
                        }
                    });
                }
                owned_lease_ms = next_lease;
                continue;
            }
            let (next_ledger, _) = apply_post_hook(
                &working_ledger,
                day,
                None,
                &catalog,
                &owner,
                &ctx.today_text,
                &ctx.day_ambig,
            );
            if checkpoint().is_err() {
                return Err("glow words: cancelled".to_owned());
            }
            let publish_lease =
                (idx + 1 < total_days).then(|| current_now_ms().saturating_add(IN_FLIGHT_LEASE_MS));
            if !publish_day_locked(
                journal,
                day,
                &next_ledger,
                OUTCOME_QUIET,
                publish_lease,
                checkpoint,
            )? {
                return Ok(if tended_days.is_empty() {
                    RefreshOutcome::UpToDate
                } else {
                    RefreshOutcome::Tended {
                        days: tended_days,
                        model_calls,
                    }
                });
            }
            owned_lease_ms = publish_lease;
            working_ledger = next_ledger;
            has_existing_words_dir = true;
            tended_days.push(day.clone());
            continue;
        }

        if quiet_only {
            let _ = clear_in_flight_locked(journal, owned_lease_ms, checkpoint);
            return Ok(if !tended_days.is_empty() {
                RefreshOutcome::Tended {
                    days: tended_days,
                    model_calls,
                }
            } else if let Some(day) = plan.recovered_day {
                RefreshOutcome::RecoveredProjection { day }
            } else {
                RefreshOutcome::UpToDate
            });
        }

        let request = build_request(&owner.display_name, ctx.full_context);
        let exec_result = executor.execute(&request);
        if checkpoint().is_err() {
            return Err("glow words: cancelled".to_owned());
        }
        let response = match exec_result {
            Ok(resp) => resp,
            Err(_) => {
                let _ = record_failure_backoff_locked(
                    journal,
                    day,
                    current_now_ms(),
                    OUTCOME_EXECUTOR_ERROR,
                    owned_lease_ms,
                    checkpoint,
                );
                return Err("glow words: generate execution failed".to_owned());
            }
        };

        let generated_text = match response {
            GenerateResponse::Generated(generated) => generated.text,
            GenerateResponse::Refused(_) => {
                let _ = record_failure_backoff_locked(
                    journal,
                    day,
                    current_now_ms(),
                    OUTCOME_REFUSED,
                    owned_lease_ms,
                    checkpoint,
                );
                return Err("glow words: generate refused".to_owned());
            }
            GenerateResponse::Cancelled => {
                let _ = clear_in_flight_locked(journal, owned_lease_ms, checkpoint);
                return Err("glow words: cancelled".to_owned());
            }
        };

        let Some(delta) = parse_model_delta(&generated_text) else {
            let _ = record_failure_backoff_locked(
                journal,
                day,
                current_now_ms(),
                OUTCOME_INVALID_OUTPUT,
                owned_lease_ms,
                checkpoint,
            );
            return Err("glow words: invalid model output".to_owned());
        };

        let (next_ledger, _) = apply_post_hook(
            &working_ledger,
            day,
            Some(&delta),
            &catalog,
            &owner,
            &ctx.today_text,
            &ctx.day_ambig,
        );
        if checkpoint().is_err() {
            return Err("glow words: cancelled".to_owned());
        }
        // Phase C: brief lock to publish this day incrementally. If another
        // runner already published this day, stop rather than advancing day 2
        // on top of a discarded ledger; the winning runner owns the lease.
        let publish_lease =
            (idx + 1 < total_days).then(|| current_now_ms().saturating_add(IN_FLIGHT_LEASE_MS));
        if !publish_day_locked(
            journal,
            day,
            &next_ledger,
            OUTCOME_OK,
            publish_lease,
            checkpoint,
        )? {
            return Ok(if tended_days.is_empty() {
                RefreshOutcome::UpToDate
            } else {
                RefreshOutcome::Tended {
                    days: tended_days,
                    model_calls,
                }
            });
        }
        owned_lease_ms = publish_lease;
        working_ledger = next_ledger;
        ledger_was_corrupt = false;
        has_existing_words_dir = true;
        model_calls += 1;
        tended_days.push(day.clone());
    }

    if tended_days.is_empty() {
        if ledger_was_corrupt && has_existing_words_dir {
            record_corrupt_ledger_deferred_locked(journal, target_day, owned_lease_ms, checkpoint)?;
        } else {
            let _ = clear_in_flight_locked(journal, owned_lease_ms, checkpoint);
        }
        Ok(RefreshOutcome::QuietNoData)
    } else {
        Ok(RefreshOutcome::Tended {
            days: tended_days,
            model_calls,
        })
    }
}
