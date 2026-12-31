// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! How work discovery works the owner's asks to think a corrected day again.
//!
//! Each pass seeds the asked activities before it reads activity work, holds
//! the day's daily work while that work is unfinished, lets the frozen
//! briefing regenerate while the ask thaws it, and then re-makes the week's
//! page. Every step is read from what is already on disk compared with the
//! ask's time, so each one stops on its own once the newer output exists.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;

use jiff::Span;
use jiff::civil::{Date, Weekday};
use solstone_core_home::weekly::{WeekJudgment, WeekPageUnreadable, judge_page};
use solstone_core_journal_config::work_priority::{WorkBand, WorkPriority};
use solstone_core_system::daily_coverage::{self, CoverageState};
use solstone_core_system::owner_ask::{self, AskedExperience, OwnerAsk, WEEK_BUILT, WeekStep};
use solstone_core_system::partition::canonical_journal_command;
use solstone_core_system::queue::DiscoveredTask;
use solstone_core_system::request::{BusTaskRequest, TaskArgv};
use solstone_core_system::work_intent::OwnerIntent;
use solstone_core_system::work_inventory::{OwnerAskProgress, PendingOwnerAsk};
use solstone_core_system::work_policy::WorkPolicy;
use solstone_core_time::{covering_week_starts, day_key};

use crate::activity::Seeded;
use crate::activity_work::ActivityRetry;

/// Why an asked activity that was handed to its work was dropped: the work
/// was set aside or paused rather than finished.
pub(crate) const ACTIVITY_SET_ASIDE: &str = "activity_set_aside";
/// How many times one ask counts an attempt to re-make its week's page.
pub(crate) const WEEK_ATTEMPTS: u32 = 3;
/// At most one attempt is counted in this long while the page stays owed.
pub(crate) const WEEK_ATTEMPT_SPACING_MS: i64 = 3_600_000;

#[cfg(test)]
thread_local! {
    /// Lets a test plan a journal as though no ask could be read at all.
    pub(crate) static READER_DISABLED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn read_asks(journal: &Path) -> Result<BTreeMap<String, OwnerAsk>, String> {
    #[cfg(test)]
    if READER_DISABLED.with(std::cell::Cell::get) {
        return Ok(BTreeMap::new());
    }
    owner_ask::read(journal)
}

/// Whether spend on a day's own band is permitted now, the band a relabel's
/// correction spends on whatever place it takes.
fn spend_permitted(journal: &Path, day: &str, now_ms: i64, policy: WorkPolicy) -> bool {
    let today = jiff::Timestamp::from_millisecond(now_ms)
        .unwrap_or_else(|_| jiff::Timestamp::now())
        .to_zoned_datetime(solstone_core_journal_config::owner_zone(journal))
        .date();
    let command = ["journal", "think", "--day", day].map(str::to_owned);
    policy.permits(solstone_core_system::priority::classify(&command, today).band)
}

/// What an ask on one day does to that day's work in this pass.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct DayAsk {
    /// Some ask being worked names this day.
    pub(crate) asked: bool,
    /// The day's daily work waits for its asked activities.
    pub(crate) holds: bool,
    /// The newest such ask's creation time.
    pub(crate) asked_at_ms: Option<i64>,
    /// Every ask on the day is the journal's own correction after a relabel.
    pub(crate) correction_only: bool,
}

impl DayAsk {
    /// The band of the day's work, and the band spend on it is permitted on:
    /// work the owner is waiting on takes band 2, unless its own band is
    /// higher. A day only corrections ask keeps its own band.
    pub(crate) fn band(self, band: WorkBand) -> WorkBand {
        if self.asked && !self.correction_only && band > WorkBand::Waiting {
            WorkBand::Waiting
        } else {
            band
        }
    }

    /// Where an activity task on the day sorts. On a day the owner asked, it
    /// takes [`Self::band`]. On a day only corrections ask, it takes the
    /// bottom of band 2, unless its own band is higher: its source time is
    /// the day alone, which sorts below every dated band 2 task, newest day
    /// first, and above bands 3 to 6. This orders work only; spend on it is
    /// still permitted on [`Self::band`].
    pub(crate) fn priority(self, priority: WorkPriority, day: &str) -> WorkPriority {
        if !self.correction_only || priority.band <= WorkBand::Waiting {
            return WorkPriority {
                band: self.band(priority.band),
                ..priority
            };
        }
        WorkPriority {
            band: WorkBand::Waiting,
            source_time: day.parse().unwrap_or(0),
        }
    }
}

/// The owner's asks as one discovery pass sees them.
#[derive(Default)]
pub(crate) struct AskPass {
    pub(crate) line_due_ms: Option<i64>,
    asks: BTreeMap<String, OwnerAsk>,
    /// Asks on a day an owner intent holds, with what they wait on.
    waiting: BTreeMap<String, &'static str>,
    days: BTreeMap<String, DayAsk>,
    unreadable: Option<String>,
    errors: Vec<String>,
    /// Asks this pass finished, kept for its report.
    ended: Vec<OwnerAsk>,
    /// What each ask still waits on after this pass.
    waiting_on: BTreeMap<String, &'static str>,
}

fn intent_hold(intent: Option<&OwnerIntent>) -> Option<&'static str> {
    let intent = intent?;
    if intent.owner_stopped {
        Some("owner_stopped")
    } else if intent.from_scratch {
        Some("from_scratch")
    } else {
        None
    }
}

/// A think context for one asked day, reading talents from the host's
/// resources when it supplies them.
fn context(
    journal: &Path,
    day: &str,
    now_ms: i64,
    roots: Option<(&Path, &Path)>,
) -> Result<crate::context::ThinkContext, String> {
    let day_dir = journal.join("chronicle").join(day);
    let clock = Arc::new(move || now_ms);
    match roots {
        Some((talent, apps)) => crate::context::ThinkContext::new_with_roots(
            journal,
            day.to_owned(),
            day_dir,
            now_ms,
            clock,
            talent.to_path_buf(),
            apps.to_path_buf(),
        ),
        None => crate::context::ThinkContext::new_with_event_clock(
            journal,
            day.to_owned(),
            day_dir,
            now_ms,
            clock,
        ),
    }
}

impl AskPass {
    /// Read the asks and seed every activity still to seed, before the pass
    /// reads activity work. An unreadable store works no ask.
    pub(crate) fn seed(
        journal: &Path,
        intents: &BTreeMap<String, OwnerIntent>,
        roots: Option<(&Path, &Path)>,
        policy: WorkPolicy,
        now_ms: i64,
        checkpoint: &dyn Fn() -> Result<(), String>,
    ) -> Result<Self, String> {
        let mut pass = Self::default();
        let asks = match read_asks(journal) {
            Ok(asks) => asks,
            Err(error) => {
                pass.unreadable = Some(error);
                return Ok(pass);
            }
        };
        // Independent IDs keep a correction made during a run pending. Only
        // unseeded answers on the same recording extend its quiet period.
        let mut windows = BTreeMap::new();
        for ask in asks.values().filter(|ask| !ask.to_seed.is_empty()) {
            if let Some(recording) = &ask.line_recording {
                let at = ask.created_at_ms;
                let (first, last) = windows.entry((&ask.day, recording)).or_insert((at, at));
                *first = (*first).min(at);
                *last = (*last).max(at);
            }
        }
        let mut contexts = BTreeMap::new();
        for (id, ask) in &asks {
            if let Some(hold) = intent_hold(intents.get(&ask.day)) {
                pass.waiting.insert(id.clone(), hold);
                continue;
            }
            if !ask.to_seed.is_empty()
                && let Some(recording) = &ask.line_recording
                && let Some(&(first, last)) = windows.get(&(&ask.day, recording))
            {
                let due = last
                    .saturating_add(15_000)
                    .min(first.saturating_add(90_000));
                if due > now_ms {
                    // Keep the daily hold while these activities wait.
                    pass.line_due_ms = Some(pass.line_due_ms.unwrap_or(due).min(due));
                    continue;
                }
            }
            for name in &ask.to_seed {
                checkpoint()?;
                if !contexts.contains_key(&ask.day) {
                    match context(journal, &ask.day, now_ms, roots) {
                        Ok(context) => {
                            contexts.insert(ask.day.clone(), context);
                        }
                        Err(error) => {
                            pass.errors.push(format!("{}: {error}", ask.day));
                            break;
                        }
                    }
                }
                let context = &contexts[&ask.day];
                // A relabel runs only what it changed, on spend the day's own
                // band is permitted; anything else would hold the day unrun.
                let seeded = if ask.cause.as_deref() == Some(owner_ask::RELABEL_CAUSE)
                    && !(spend_permitted(journal, &ask.day, now_ms, policy)
                        && crate::activity::relabel_changed(context, &name.activity, &name.facet))
                {
                    Ok(Seeded::Retired)
                } else {
                    crate::activity::seed_refresh(context, &name.activity, &name.facet)
                };
                let dropped = match seeded {
                    Ok(Seeded::Busy) => continue,
                    Ok(Seeded::Recorded | Seeded::Retired) => None,
                    Ok(Seeded::Dropped(reason)) => Some(reason),
                    Err(error) => {
                        pass.errors.push(format!("{}: {error}", ask.day));
                        continue;
                    }
                };
                // Move only this name, against the ask as it is now, so a
                // name or ask added since the read is never lost.
                if let Err(error) = owner_ask::update(journal, id, |current| {
                    let mut next = current.clone();
                    if !next.to_seed.remove(name) {
                        return None;
                    }
                    match dropped {
                        None => {
                            next.seeded.insert(name.clone());
                        }
                        Some(reason) => {
                            *next.dropped.entry(reason.to_owned()).or_default() += 1;
                        }
                    }
                    Some(Some(next))
                }) {
                    pass.errors.push(format!("{}: {error}", ask.day));
                }
            }
        }
        match read_asks(journal) {
            Ok(asks) => pass.asks = asks,
            Err(error) => {
                pass.unreadable = Some(error);
                pass.waiting.clear();
            }
        }
        Ok(pass)
    }

    /// Settle which days the asks hold, from the pass-start snapshot of
    /// activity work. An asked activity whose work was set aside, failed past
    /// its retries or paused, is no longer being run for the ask: it moves to
    /// the ask's dropped activities, so nothing reads it as still updating.
    pub(crate) fn hold(&mut self, journal: &Path, unfinished: &BTreeSet<ActivityRetry>) {
        let mut set_aside = Vec::new();
        for (id, ask) in &self.asks {
            if self.waiting.contains_key(id) {
                continue;
            }
            for name in &ask.seeded {
                let identity = ActivityRetry {
                    day: ask.day.clone(),
                    facet: name.facet.clone(),
                    activity: name.activity.clone(),
                };
                if !unfinished.contains(&identity)
                    && crate::activity_work::has_persisted_disposition(
                        journal,
                        &identity.day,
                        &identity.facet,
                        &identity.activity,
                    )
                    .unwrap_or(false)
                {
                    set_aside.push((id.clone(), name.clone()));
                }
            }
        }
        for (id, name) in set_aside {
            self.apply(journal, &id, |current| {
                let mut next = current.clone();
                if !next.seeded.remove(&name) {
                    return None;
                }
                *next
                    .dropped
                    .entry(ACTIVITY_SET_ASIDE.to_owned())
                    .or_default() += 1;
                Some(Some(next))
            });
        }
        for (id, ask) in &self.asks {
            if self.waiting.contains_key(id) {
                continue;
            }
            let day = self.days.entry(ask.day.clone()).or_default();
            let correction = ask.cause.as_deref() == Some(owner_ask::RELABEL_CAUSE);
            day.correction_only = correction && (day.correction_only || !day.asked);
            day.asked = true;
            // Only the owner's own ask waives the day's retry wait.
            if !correction {
                day.asked_at_ms = Some(day.asked_at_ms.unwrap_or(i64::MIN).max(ask.created_at_ms));
            }
            day.holds |= !ask.to_seed.is_empty()
                || ask.seeded.iter().any(|name| {
                    unfinished.contains(&ActivityRetry {
                        day: ask.day.clone(),
                        facet: name.facet.clone(),
                        activity: name.activity.clone(),
                    })
                });
        }
    }

    /// Days an ask names, so the pass inspects them.
    pub(crate) fn days(&self) -> impl Iterator<Item = &String> {
        self.days.keys()
    }

    pub(crate) fn day(&self, day: &str) -> DayAsk {
        self.days.get(day).copied().unwrap_or_default()
    }

    /// The store could not be read; nothing was worked.
    pub(crate) fn unreadable(&self) -> Option<String> {
        self.unreadable
            .as_ref()
            .map(|error| format!("owner asks: {error}"))
    }

    /// After every day is inspected: end thaws whose briefing no longer owes
    /// a run, judge each ended week's page, remove finished asks, and return
    /// the week page runs still owed.
    pub(crate) fn finish(
        &mut self,
        journal: &Path,
        roots: Option<(&Path, &Path)>,
        today: Date,
        policy: WorkPolicy,
        now_ms: i64,
        checkpoint: &dyn Fn() -> Result<(), String>,
    ) -> Result<Vec<DiscoveredTask>, String> {
        let mut briefings = BTreeMap::<String, Briefing>::new();
        let ids = self
            .asks
            .keys()
            .filter(|id| !self.waiting.contains_key(*id))
            .cloned()
            .collect::<Vec<_>>();
        for id in &ids {
            checkpoint()?;
            let ask = self.asks[id].clone();
            let held = self.day(&ask.day).holds;
            if !briefings.contains_key(&ask.day) {
                let briefing = briefing(journal, &ask.day, roots).unwrap_or_else(|error| {
                    self.errors.push(format!("{}: {error}", ask.day));
                    Briefing::unknown()
                });
                briefings.insert(ask.day.clone(), briefing);
            }
            let briefing = &briefings[&ask.day];
            // A delete's ask keeps a capped briefing pending: the old one stays
            // out of search until a run on new evidence makes one.
            let capped_trash = ask.from_trash() && briefing.capped;
            if ask.thaw && !ask.thaw_done && !held && !briefing.owed && !capped_trash {
                let capped = briefing.capped;
                let read_at = ask.created_at_ms;
                let ended = self.apply(journal, id, |current| {
                    // A later change merged into the ask reopened it: not this.
                    (current.thaw && !current.thaw_done && current.created_at_ms == read_at).then(
                        || {
                            let mut next = current.clone();
                            next.thaw_done = true;
                            next.thaw_capped = capped;
                            Some(next)
                        },
                    )
                });
                if ended && ask.from_trash() {
                    requeue(
                        journal,
                        &format!("chronicle/{}/talents/morning_briefing.json", ask.day),
                    );
                }
            }
        }
        let mut tasks = Vec::new();
        for id in &ids {
            checkpoint()?;
            let Some(ask) = self.asks.get(id).cloned() else {
                continue;
            };
            if ask.experiences.is_empty() {
                continue;
            }
            let mut completed_exps = Vec::new();
            for exp_ask in &ask.experiences {
                let owed = match experience_owed(journal, exp_ask, ask.created_at_ms) {
                    Ok(owed) => owed,
                    Err(error) => {
                        self.errors.push(error);
                        continue;
                    }
                };
                if !owed {
                    completed_exps.push(exp_ask.clone());
                } else if policy.permits(WorkBand::Waiting) {
                    let mut priority = solstone_core_system::priority::classify(
                        &canonical_journal_command([
                            "think",
                            "--day",
                            &exp_ask.anchor_day,
                            "--facet",
                            &exp_ask.facet,
                            "--experience",
                            &exp_ask.experience_id,
                        ]),
                        today,
                    );
                    priority.band = WorkBand::Waiting;
                    tasks.push(experience_task(exp_ask, priority));
                }
            }
            if !completed_exps.is_empty() {
                self.apply(journal, id, |current| {
                    if current.created_at_ms != ask.created_at_ms {
                        return None;
                    }
                    let mut next = current.clone();
                    let mut changed = false;
                    for done in &completed_exps {
                        changed |= next.experiences.remove(done);
                    }
                    changed.then_some(Some(next))
                });
            }
        }
        let mut weeks = BTreeMap::<Date, Vec<String>>::new();
        for id in &ids {
            let ask = &self.asks[id];
            if ask.week.ended.is_none() {
                for start in covering_week_starts(parse_day(&ask.day)?) {
                    weeks.entry(start).or_default().push(id.clone());
                }
            }
        }
        // Judge each original once, but commit all of a day's decisions
        // together. A later delete may have reopened the ask in the meantime.
        let mut changes = BTreeMap::<String, OwnerAsk>::new();
        let mut waiting = BTreeSet::new();
        let mut offers = BTreeMap::new();
        let mut first = None;
        for (date, members) in weeks {
            checkpoint()?;
            let start = day_key(date);
            let end = date
                .checked_add(Span::new().days(6))
                .map_err(|error| error.to_string())?;
            if end >= today {
                if date.weekday()
                    == *first.get_or_insert_with(|| {
                        solstone_core_journal_config::owner_week_start(journal)
                    })
                {
                    for id in members {
                        self.waiting_on.insert(id.clone(), "week_not_ended");
                        waiting.insert(id);
                    }
                }
                continue;
            }
            let settled = |ask: &OwnerAsk| {
                !self.days.get(&ask.day).is_some_and(|day| day.holds)
                    && (!ask.thaw || ask.thaw_done)
                    && !briefings[&ask.day].owed
            };
            let all_settled = members.iter().all(|id| settled(&self.asks[id]));
            let reference = members
                .iter()
                .map(|id| {
                    let ask = &self.asks[id];
                    ask.created_at_ms
                        .max(briefings[&ask.day].committed_at_ms.unwrap_or(i64::MIN))
                })
                .max()
                .expect("a week has an ask");
            let trash = members.iter().any(|id| self.asks[id].from_trash());
            let page = week_page(journal, &start, reference, trash);
            for id in members {
                let ask = &self.asks[&id];
                let next = changes.entry(id.clone()).or_insert_with(|| ask.clone());
                // Only a real shared page needs to wait for other days.
                if !settled(ask) || (!all_settled && !matches!(page, Page::Absent)) {
                    if let Some(step) = next.week_pages.get_mut(&start) {
                        step.blocked = Some("briefing".into());
                    }
                    waiting.insert(id);
                    continue;
                }
                if matches!(page, Page::Absent) {
                    next.week_pages.remove(&start);
                    continue;
                }
                // Before pages had separate counters, only Sunday could have run.
                let step = next.week_pages.entry(start.clone()).or_insert_with(|| {
                    if date.weekday() == Weekday::Sunday {
                        ask.week.clone()
                    } else {
                        WeekStep::default()
                    }
                });
                step.blocked = None;
                match page {
                    Page::Ended(reason) => step.ended = Some(reason.into()),
                    Page::Absent => unreachable!(),
                    Page::Blocked => {
                        step.ended = None;
                        step.blocked = Some("page_unreadable".into());
                        self.waiting_on.insert(id.clone(), "page_unreadable");
                        waiting.insert(id);
                    }
                    Page::Owed | Page::Interrupted => {
                        let keep_trying = ask.from_trash() || matches!(page, Page::Interrupted);
                        if offer_page(step, keep_trying, policy, now_ms) {
                            offers.insert(start.clone(), day_key(end));
                        }
                    }
                }
            }
        }
        for (id, mut next) in changes {
            let read = self.asks[&id].clone();
            if !waiting.contains(&id) && next.week_pages.values().all(|step| step.ended.is_some()) {
                let reason = next
                    .week_pages
                    .values()
                    .filter_map(|step| step.ended.as_deref())
                    .find(|reason| *reason != WEEK_BUILT)
                    .unwrap_or(if next.week_pages.is_empty() {
                        "page_absent"
                    } else {
                        WEEK_BUILT
                    });
                next.week.ended = Some(reason.to_owned());
            }
            if next == read {
                continue;
            }
            let applied = self.apply(journal, &id, |current| {
                (current == &read).then_some(Some(next))
            });
            if applied && read.from_trash() {
                for (start, step) in &self.asks[&id].week_pages {
                    if step.ended.as_deref() == Some(WEEK_BUILT)
                        && read.week_pages.get(start) != Some(step)
                    {
                        requeue(journal, &format!("reflections/weekly/{start}.md"));
                    }
                }
            }
        }
        for (start, end) in offers {
            let mut priority = solstone_core_system::priority::classify(
                &canonical_journal_command(["think", "--day", &end, "--weekly"]),
                today,
            );
            priority.band = WorkBand::Waiting;
            tasks.push(week_task(&start, &end, priority));
        }
        for id in &ids {
            let Some(ask) = self.asks.get(id).cloned() else {
                continue;
            };
            // An ask whose activities still run is kept: it places their work.
            if ask.finished() && (ask.seeded.is_empty() || !self.day(&ask.day).holds) {
                if self.apply(journal, id, |current| (*current == ask).then_some(None)) {
                    self.ended.push(ask);
                }
                continue;
            }
            let waiting_on = if self.day(&ask.day).holds {
                "activities"
            } else if !ask.experiences.is_empty() {
                "experiences"
            } else if (ask.thaw && !ask.thaw_done) || briefings[&ask.day].owed {
                "briefing"
            } else {
                self.waiting_on.get(id).copied().unwrap_or("week")
            };
            self.waiting_on.insert(id.clone(), waiting_on);
        }
        Ok(tasks)
    }

    /// Change one ask against what it now holds; keep this pass's copy in step.
    fn apply(
        &mut self,
        journal: &Path,
        id: &str,
        change: impl FnOnce(&OwnerAsk) -> Option<Option<OwnerAsk>>,
    ) -> bool {
        let mut result = None;
        let applied = owner_ask::update(journal, id, |current| {
            let next = change(current);
            result = next.clone();
            next
        });
        match applied {
            Ok(true) => {
                match result.flatten() {
                    Some(next) => self.asks.insert(id.to_owned(), next),
                    None => self.asks.remove(id),
                };
                true
            }
            Ok(false) => false,
            Err(error) => {
                self.errors.push(format!("owner ask {id}: {error}"));
                false
            }
        }
    }

    /// Errors this pass met while working asks.
    pub(crate) fn errors(&self) -> &[String] {
        &self.errors
    }

    /// The report health shows.
    pub(crate) fn progress(&self) -> Option<OwnerAskProgress> {
        if self.asks.is_empty() && self.ended.is_empty() && self.unreadable.is_none() {
            return None;
        }
        let mut progress = OwnerAskProgress {
            unreadable: self.unreadable.is_some(),
            ..OwnerAskProgress::default()
        };
        for (id, ask) in &self.asks {
            progress.pending.push(PendingOwnerAsk {
                id: id.clone(),
                day: ask.day.clone(),
                waiting_on: self
                    .waiting
                    .get(id)
                    .or_else(|| self.waiting_on.get(id))
                    .copied()
                    .unwrap_or(if ask.to_seed.is_empty() {
                        "briefing"
                    } else {
                        "activities"
                    })
                    .to_owned(),
            });
        }
        for ask in self.asks.values().chain(&self.ended) {
            for (reason, count) in &ask.dropped {
                *progress.dropped.entry(reason.clone()).or_default() += count;
            }
            let steps = ask
                .week_pages
                .values()
                .chain(ask.week_pages.is_empty().then_some(&ask.week));
            for reason in steps
                .filter_map(|step| step.ended.as_ref())
                .filter(|r| *r != WEEK_BUILT)
            {
                *progress.week_unfinished.entry(reason.clone()).or_default() += 1;
            }
            progress.thaw_capped += u64::from(ask.thaw_capped);
        }
        Some(progress)
    }
}

/// Count retries per original. Deletion and interrupted publication
/// must remain recoverable even after the last ordinary attempt.
fn offer_page(step: &mut WeekStep, keep_trying: bool, policy: WorkPolicy, now_ms: i64) -> bool {
    if !keep_trying && step.ended.as_deref() == Some("attempts_exhausted") {
        return false;
    }
    step.ended = None;
    if !policy.permits(WorkBand::Waiting) {
        return false;
    }
    if step
        .counted_at_ms
        .is_some_and(|at| now_ms.saturating_sub(at) < week_spacing(step, keep_trying))
    {
        return true;
    }
    if !keep_trying && step.attempts >= WEEK_ATTEMPTS {
        step.ended = Some("attempts_exhausted".into());
        return false;
    }
    step.attempts = step.attempts.saturating_add(1);
    step.counted_at_ms = Some(now_ms);
    true
}

/// How long after one counted week page attempt the next may count: an hour,
/// doubling up to a day for work that cannot be abandoned.
fn week_spacing(step: &solstone_core_system::owner_ask::WeekStep, keep_trying: bool) -> i64 {
    if !keep_trying {
        return WEEK_ATTEMPT_SPACING_MS;
    }
    let doublings = step.attempts.saturating_sub(1).min(5);
    (WEEK_ATTEMPT_SPACING_MS << doublings).min(24 * WEEK_ATTEMPT_SPACING_MS)
}

/// Queue a file a delete's ask kept out of search, now that it no longer does:
/// a file indexed while hidden is otherwise not read again until it changes.
fn requeue(journal: &Path, rel: &str) {
    let path = journal.join(rel);
    if path.exists()
        && let Err(error) = solstone_core_indexer_store::todo::enqueue_path(journal, &path)
    {
        log::warn!("owner ask: search update for {rel} could not be queued: {error}");
    }
}

fn parse_day(day: &str) -> Result<Date, String> {
    solstone_core_time::parse_day(day).ok_or_else(|| format!("{day} is not a YYYYMMDD day"))
}

/// What a day's morning briefing says about an ask on that day.
struct Briefing {
    owed: bool,
    /// Its latest attempt reached its failure cap on the current evidence.
    capped: bool,
    committed_at_ms: Option<i64>,
}

impl Briefing {
    fn unknown() -> Self {
        Self {
            owed: true,
            capped: false,
            committed_at_ms: None,
        }
    }
}

fn briefing(journal: &Path, day: &str, roots: Option<(&Path, &Path)>) -> Result<Briefing, String> {
    let coverage = match roots {
        Some((talent, apps)) => {
            daily_coverage::read_daily_coverage_with_roots(journal, day, talent, apps)?
        }
        None => daily_coverage::read_daily_coverage(journal, day)?,
    };
    let Some(unit) = coverage
        .units
        .iter()
        .find(|unit| unit.identity.name == "morning_briefing" && unit.identity.facet.is_none())
    else {
        return Ok(Briefing {
            owed: false,
            capped: false,
            committed_at_ms: None,
        });
    };
    let record = solstone_core_journal_io::load_daily_unit_record(journal, &unit.identity)
        .map_err(|error| error.to_string())?;
    Ok(Briefing {
        owed: unit.state.is_owed(),
        capped: unit.state == CoverageState::CurrentDegraded
            && record.as_ref().is_some_and(|record| {
                record.status == solstone_core_journal_io::DailyUnitStatus::Capped
                    && record.evidence_revision == unit.evidence_revision
            }),
        committed_at_ms: record
            .and_then(|record| record.accepted)
            .map(|accepted| accepted.committed_at_ms),
    })
}

enum Page {
    Absent,
    Owed,
    Interrupted,
    Blocked,
    Ended(&'static str),
}

/// The files can look current before the writer clears its marker.
/// Only a trusted original or the writer's own partial Markdown can resume.
fn interrupted_page(
    journal: &Path,
    start: &str,
    saved: &Result<WeekJudgment, WeekPageUnreadable>,
) -> Option<Page> {
    use solstone_core_talent_runtime::weekly_reflection::can_resume_week;

    if matches!(saved, Ok(WeekJudgment::Absent))
        || !solstone_core_journal_io::week_publication_pending(journal, start)
    {
        return None;
    }
    Some(if can_resume_week(journal, start) {
        Page::Interrupted
    } else {
        Page::Blocked
    })
}

pub(crate) fn repairable(journal: &Path, start: &str) -> bool {
    let saved = judge_page(journal, start);
    match interrupted_page(journal, start, &saved) {
        Some(page) => matches!(page, Page::Interrupted),
        None => matches!(saved, Ok(WeekJudgment::Page(_))),
    }
}

/// Whether the page starting at this exact date still needs a repair.
/// Unreadable originals stay hidden for a deletion until they can be checked.
fn week_page(journal: &Path, start: &str, reference: i64, trash: bool) -> Page {
    let saved = judge_page(journal, start);
    if let Some(page) = interrupted_page(journal, start, &saved) {
        return page;
    }
    match saved {
        Ok(WeekJudgment::Absent) => Page::Absent,
        Err(_)
        | Ok(WeekJudgment::CantShow | WeekJudgment::Untrusted | WeekJudgment::CouldntCheck)
            if trash =>
        {
            Page::Blocked
        }
        Err(_) => Page::Ended("page_unreadable"),
        Ok(WeekJudgment::CantShow) => Page::Ended("page_unshowable"),
        Ok(WeekJudgment::Untrusted) => Page::Ended("page_untrusted"),
        Ok(WeekJudgment::CouldntCheck) => Page::Ended("page_malformed"),
        Ok(WeekJudgment::Page(page)) => {
            if page.generated_at_ms.is_some_and(|built| built >= reference) {
                Page::Ended(WEEK_BUILT)
            } else {
                Page::Owed
            }
        }
    }
}

fn week_reference(start: &str) -> String {
    format!("supervisor-owner-week-{start}")
}

/// Follow up on each queued repair independently of the day's other work.
pub(crate) fn asked_days(journal: &Path, automatic: bool) -> BTreeMap<String, BTreeSet<String>> {
    let mut days = BTreeMap::<String, BTreeSet<String>>::new();
    for ask in read_asks(journal)
        .unwrap_or_default()
        .into_values()
        .filter(|ask| !automatic || ask.cause.as_deref() != Some(owner_ask::DETECT_CAUSE))
    {
        days.entry(ask.day.clone()).or_default().extend(
            ask.week_pages
                .keys()
                .filter(|key| ask.week_requested(key))
                .map(|key| week_reference(key)),
        );
    }
    days
}

fn experience_owed(journal: &Path, exp: &AskedExperience, asked_at: i64) -> Result<bool, String> {
    solstone_core_facets::experience_needs_composition(
        journal,
        &exp.facet,
        &exp.anchor_day,
        &exp.experience_id,
        asked_at,
    )
    .map_err(|error| error.to_string())
}

pub(crate) fn experience_still_owed(journal: &Path, exp: &AskedExperience) -> Result<bool, String> {
    let intents = solstone_core_system::work_intent::read(journal)?;
    let newest = read_asks(journal)?
        .values()
        .filter(|ask| ask.experiences.contains(exp) && intent_hold(intents.get(&ask.day)).is_none())
        .map(|ask| ask.created_at_ms)
        .max();
    match newest {
        Some(asked_at) => experience_owed(journal, exp, asked_at),
        None => Ok(false),
    }
}

fn experience_task(exp: &AskedExperience, priority: WorkPriority) -> DiscoveredTask {
    DiscoveredTask {
        day_request: None,
        request: BusTaskRequest {
            cmd: TaskArgv::from_wire(canonical_journal_command([
                "think",
                "--day",
                &exp.anchor_day,
                "--facet",
                &exp.facet,
                "--experience",
                &exp.experience_id,
            ]))
            .expect("experience compose command"),
            reference: format!(
                "supervisor-owner-exp-{}-{}-{}",
                exp.anchor_day, exp.facet, exp.experience_id
            ),
            day: Some(exp.anchor_day.clone()),
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: Some(priority),
            daily_catchup_provenance: None,
        },
    }
}

fn week_task(start: &str, end: &str, priority: WorkPriority) -> DiscoveredTask {
    DiscoveredTask {
        day_request: None,
        request: BusTaskRequest {
            cmd: TaskArgv::from_wire(canonical_journal_command([
                "think",
                "--day",
                end,
                "--weekly",
                "--repair-week",
                start,
            ]))
            .expect("weekly command"),
            reference: week_reference(start),
            day: Some(end.to_owned()),
            scheduler_name: None,
            queue_if_active_cmd_differs: false,
            priority: Some(priority),
            daily_catchup_provenance: None,
        },
    }
}

/// A queued repair names the original interval's last civil day.
pub(crate) fn week_still_owed(journal: &Path, end: &str, requested: &str) -> Result<bool, String> {
    let start = parse_day(end)?
        .checked_sub(Span::new().days(6))
        .map_err(|error| error.to_string())?;
    let key = day_key(start);
    if key != requested || !owner_ask::week_pending(journal, &key)? {
        return Ok(false);
    }
    Ok(repairable(journal, &key))
}

#[cfg(test)]
mod week_spacing_tests {
    use solstone_core_system::owner_ask::WeekStep;

    use super::{WEEK_ATTEMPT_SPACING_MS, week_spacing};

    #[test]
    fn a_deletes_week_page_backs_off_to_a_day_and_a_corrections_stays_hourly() {
        let step = |attempts| WeekStep {
            attempts,
            ..WeekStep::default()
        };
        assert_eq!(week_spacing(&step(5), false), WEEK_ATTEMPT_SPACING_MS);
        assert_eq!(week_spacing(&step(1), true), WEEK_ATTEMPT_SPACING_MS);
        assert_eq!(week_spacing(&step(2), true), 2 * WEEK_ATTEMPT_SPACING_MS);
        assert_eq!(week_spacing(&step(4), true), 8 * WEEK_ATTEMPT_SPACING_MS);
        assert_eq!(week_spacing(&step(40), true), 24 * WEEK_ATTEMPT_SPACING_MS);
    }
}

#[cfg(test)]
mod correction_band_tests {
    use solstone_core_journal_config::work_priority::{WorkBand, WorkPriority};

    use super::DayAsk;

    fn at(band: WorkBand, source_time: u64) -> WorkPriority {
        WorkPriority { band, source_time }
    }

    #[test]
    fn a_correction_sorts_below_dated_band_two_and_above_band_three_newest_day_first() {
        let correction = DayAsk {
            asked: true,
            correction_only: true,
            ..DayAsk::default()
        };
        let owner = DayAsk {
            asked: true,
            ..DayAsk::default()
        };
        // Yesterday's live segment work, and an older day the owner asked for.
        let yesterday = at(WorkBand::Waiting, 20261204090000);
        let asked = owner.priority(at(WorkBand::Remake, 20261001120000), "20261001");
        assert_eq!(asked, at(WorkBand::Waiting, 20261001120000));
        // A recent day's backlog.
        let recent = at(WorkBand::Recent, 20261203090000);
        let newer = correction.priority(at(WorkBand::Remake, 20261102120000), "20261102");
        let older = correction.priority(at(WorkBand::Completing, 20260901120000), "20260901");
        assert_eq!(newer, at(WorkBand::Waiting, 20261102));
        let mut order = [recent, older, newer, asked, yesterday];
        order.sort_by_key(|priority| priority.sort_key());
        assert_eq!(order, [yesterday, asked, newer, older, recent]);
        // Work already in band 1 or 2 keeps its place.
        let live = at(WorkBand::Now, 20261205090000);
        assert_eq!(correction.priority(live, "20261205"), live);
        // A correction keeps the day's own band for spend and daily work.
        assert_eq!(correction.band(WorkBand::Remake), WorkBand::Remake);
        assert_eq!(owner.band(WorkBand::Remake), WorkBand::Waiting);
    }
}
