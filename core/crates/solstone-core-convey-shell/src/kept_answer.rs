// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! The last answer to a question that is slow to work out, kept in memory for
//! whoever asks next.
//!
//! One run at a time works a question out, however many ask it. A caller says
//! how new its answer must be, and gets the kept one, joins the run under way
//! or starts the next. A run belongs to no request: one whose page has gone
//! still finishes, for the next. A run that fails, or whose answer isn't worth
//! keeping, leaves what was kept as it was. A whole-journal restore drops
//! everything worked out before it. Only so many questions are kept, and the
//! one asked longest ago goes first.
//!
//! Whether a kept answer may still be shown is the caller's to say: this only
//! keeps it, and says when the run behind it began.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Instant;

use solstone_core_convey_http::owner_read::{OwnerReadRole, spawn_blocking_work};
use tokio::sync::watch;

/// One answer, and when the run that worked it out began: it knows of nothing
/// that changed after that.
pub(crate) struct Answer<V> {
    pub(crate) value: V,
    pub(crate) began: Instant,
    /// The whole-journal restore generation it was asked for in.
    pub(crate) generation: u64,
}

/// What a run worked out. One that came to nothing, or panicked, has failed.
pub(crate) struct Worked<V> {
    pub(crate) value: V,
    /// Whether it takes the kept answer's place. One that isn't kept still
    /// answers everyone waiting for the run.
    pub(crate) keep: bool,
}

/// What a caller finds.
pub(crate) enum Found<V> {
    Kept(Arc<Answer<V>>),
    Run(Run<V>),
}

/// A run under way, or just ended.
pub(crate) struct Run<V> {
    pub(crate) began: Instant,
    generation: u64,
    id: u64,
    end: watch::Receiver<Option<End<V>>>,
}

enum End<V> {
    Answer(Arc<Answer<V>>),
    Failed,
}

impl<V> Clone for Run<V> {
    fn clone(&self) -> Self {
        Self {
            began: self.began,
            generation: self.generation,
            id: self.id,
            end: self.end.clone(),
        }
    }
}

impl<V> Run<V> {
    /// Waits for the run to end: its answer, or `None` when it failed.
    pub(crate) async fn ended(mut self) -> Option<Arc<Answer<V>>> {
        match self.end.wait_for(Option::is_some).await.ok()?.as_ref()? {
            End::Answer(answer) => Some(Arc::clone(answer)),
            End::Failed => None,
        }
    }
}

struct Slot<V> {
    kept: Option<Arc<Answer<V>>>,
    run: Option<Run<V>>,
    /// The order the questions were last asked in.
    asked: u64,
}

struct Slots<K, V> {
    by_question: HashMap<K, Slot<V>>,
    asks: u64,
}

pub(crate) struct KeptAnswers<K, V> {
    role: OwnerReadRole,
    limit: usize,
    slots: Mutex<Slots<K, V>>,
}

impl<K, V> KeptAnswers<K, V>
where
    K: Clone + Eq + Hash + Send + 'static,
    V: Send + Sync + 'static,
{
    /// Keeps the answers to at most `limit` questions, worked out on the
    /// blocking pool as `role`'s work.
    pub(crate) fn new(role: OwnerReadRole, limit: usize) -> Arc<Self> {
        Arc::new(Self {
            role,
            limit,
            slots: Mutex::new(Slots {
                by_question: HashMap::new(),
                asks: 0,
            }),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Slots<K, V>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The kept answer to `question`, however old.
    #[cfg(test)]
    pub(crate) fn kept(&self, question: &K, generation: u64) -> Option<Arc<Answer<V>>> {
        let mut slots = self.lock();
        slots.asks += 1;
        let asked = slots.asks;
        let slot = slots.by_question.get_mut(question)?;
        slot.asked = asked;
        slot.kept
            .clone()
            .filter(|kept| kept.generation == generation)
    }

    /// The kept answer to `question` when it is new enough, else the run under
    /// way, else a run of `work` started now. New enough is a run that began
    /// at or after `since`; `None` takes any. `generation` is the journal's
    /// whole-journal restore generation now.
    ///
    /// The run handed back may have begun before `since` too. It has to end
    /// before the next can begin, so a caller that needs a newer one waits for
    /// it and asks again: [`Self::since`].
    pub(crate) fn look(
        self: &Arc<Self>,
        question: &K,
        generation: u64,
        since: Option<Instant>,
        now: Instant,
        work: impl FnOnce() -> Option<Worked<V>> + Send + 'static,
    ) -> Found<V> {
        let mut slots = self.lock();
        slots.asks += 1;
        let id = slots.asks;
        let slot = slots
            .by_question
            .entry(question.clone())
            .or_insert_with(|| Slot {
                kept: None,
                run: None,
                asked: id,
            });
        slot.asked = id;
        slot.kept.take_if(|kept| kept.generation != generation);
        if let Some(kept) = &slot.kept
            && since.is_none_or(|since| kept.began >= since)
        {
            return Found::Kept(Arc::clone(kept));
        }
        // A run of the journal from before a restore is nobody's to join: the
        // next takes its place, and its end changes nothing.
        if let Some(run) = &slot.run
            && run.generation == generation
        {
            return Found::Run(run.clone());
        }
        let (ended, end) = watch::channel(None);
        let run = Run {
            began: now,
            generation,
            id,
            end,
        };
        slot.run = Some(run.clone());
        self.drop_oldest(&mut slots);
        drop(slots);
        let finish = Finish {
            answers: Arc::clone(self),
            question: question.clone(),
            run: run.clone(),
            ended,
            worked: None,
        };
        spawn_blocking_work(self.role, move || finish.with(work()));
        Found::Run(run)
    }

    /// The run under way for `question`, if there is one.
    #[cfg(test)]
    pub(crate) fn running(&self, question: &K, generation: u64) -> Option<Run<V>> {
        let run = self.lock().by_question.get(question)?.run.clone()?;
        (run.generation == generation).then_some(run)
    }

    /// An answer whose run began at or after `since`, waiting for one when
    /// none is kept. `None` when the run that was to work it out failed.
    pub(crate) async fn since(
        self: &Arc<Self>,
        question: &K,
        generation: u64,
        since: Instant,
        now: impl Fn() -> Instant,
        work: impl Fn() -> Option<Worked<V>> + Clone + Send + 'static,
    ) -> Option<Arc<Answer<V>>> {
        loop {
            match self.look(question, generation, Some(since), now(), work.clone()) {
                Found::Kept(answer) => return Some(answer),
                Found::Run(run) if run.began >= since => return run.ended().await,
                Found::Run(run) => {
                    run.ended().await;
                }
            }
        }
    }

    fn drop_oldest(&self, slots: &mut Slots<K, V>) {
        while slots.by_question.len() > self.limit {
            let Some(oldest) = slots
                .by_question
                .iter()
                .filter(|(_, slot)| slot.run.is_none())
                .min_by_key(|(_, slot)| slot.asked)
                .map(|(question, _)| question.clone())
            else {
                return;
            };
            slots.by_question.remove(&oldest);
        }
    }
}

/// Ends a run however it ends, a panic included.
struct Finish<K, V>
where
    K: Clone + Eq + Hash + Send + 'static,
    V: Send + Sync + 'static,
{
    answers: Arc<KeptAnswers<K, V>>,
    question: K,
    run: Run<V>,
    ended: watch::Sender<Option<End<V>>>,
    worked: Option<Worked<V>>,
}

impl<K, V> Finish<K, V>
where
    K: Clone + Eq + Hash + Send + 'static,
    V: Send + Sync + 'static,
{
    fn with(mut self, worked: Option<Worked<V>>) {
        self.worked = worked;
    }
}

impl<K, V> Drop for Finish<K, V>
where
    K: Clone + Eq + Hash + Send + 'static,
    V: Send + Sync + 'static,
{
    fn drop(&mut self) {
        let (end, keep) = match self.worked.take() {
            Some(worked) => {
                let answer = Arc::new(Answer {
                    value: worked.value,
                    began: self.run.began,
                    generation: self.run.generation,
                });
                (
                    End::Answer(Arc::clone(&answer)),
                    worked.keep.then_some(answer),
                )
            }
            None => (End::Failed, None),
        };
        let mut slots = self.answers.lock();
        if let Some(slot) = slots.by_question.get_mut(&self.question)
            && slot.run.as_ref().is_some_and(|run| run.id == self.run.id)
        {
            slot.run = None;
            slot.kept = keep.or_else(|| slot.kept.take());
        }
        self.answers.drop_oldest(&mut slots);
        // Whoever waits asks again only once the slot says what this run did.
        drop(slots);
        self.ended.send_replace(Some(end));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;

    type Kept = Arc<KeptAnswers<&'static str, usize>>;

    fn kept(limit: usize) -> Kept {
        KeptAnswers::new(OwnerReadRole::YearView, limit)
    }

    fn keep(value: usize) -> impl Fn() -> Option<Worked<usize>> + Clone + Send + 'static {
        move || Some(Worked { value, keep: true })
    }

    async fn ask(
        answers: &Kept,
        question: &'static str,
        since: Option<Instant>,
        now: Instant,
        work: impl FnOnce() -> Option<Worked<usize>> + Send + 'static,
    ) -> Option<usize> {
        match answers.look(&question, 0, since, now, work) {
            Found::Kept(answer) => Some(answer.value),
            Found::Run(run) => run.ended().await.map(|answer| answer.value),
        }
    }

    #[tokio::test]
    async fn everyone_who_asks_during_a_run_gets_that_run() {
        let answers = kept(1);
        let start = Instant::now();
        let runs = Arc::new(AtomicUsize::new(0));
        let (go, gate) = mpsc::channel::<()>();
        let counted = Arc::clone(&runs);
        let first = answers.look(&"a", 0, None, start, move || {
            counted.fetch_add(1, Ordering::SeqCst);
            gate.recv().unwrap();
            Some(Worked {
                value: 7,
                keep: true,
            })
        });
        let others: Vec<_> = (0..4)
            .map(|_| answers.look(&"a", 0, None, start, || panic!("a second run")))
            .collect();
        go.send(()).unwrap();
        for found in std::iter::once(first).chain(others) {
            let Found::Run(run) = found else {
                panic!("nothing was kept yet")
            };
            assert_eq!(run.ended().await.unwrap().value, 7);
        }
        assert_eq!(runs.load(Ordering::SeqCst), 1);
        assert!(answers.running(&"a", 0).is_none());
        assert_eq!(answers.kept(&"a", 0).unwrap().value, 7);
    }

    #[tokio::test]
    async fn an_answer_serves_whoever_accepts_one_that_old() {
        let answers = kept(1);
        let start = Instant::now();
        let later = start + Duration::from_secs(10);
        assert_eq!(ask(&answers, "a", None, start, keep(1)).await, Some(1));
        assert_eq!(ask(&answers, "a", None, later, keep(2)).await, Some(1));
        let since = Some(start);
        assert_eq!(ask(&answers, "a", since, later, keep(2)).await, Some(1));
        let since = Some(start + Duration::from_secs(1));
        assert_eq!(ask(&answers, "a", since, later, keep(2)).await, Some(2));
        assert_eq!(answers.kept(&"a", 0).unwrap().began, later);
    }

    #[tokio::test]
    async fn a_run_from_before_is_waited_out_and_not_taken_for_a_newer_one() {
        let answers = kept(1);
        let start = Instant::now();
        let (go, gate) = mpsc::channel::<()>();
        let _ = answers.look(&"a", 0, None, start, move || {
            gate.recv().unwrap();
            Some(Worked {
                value: 1,
                keep: true,
            })
        });
        let since = start + Duration::from_secs(1);
        let asks = answers.since(&"a", 0, since, move || since, keep(2));
        tokio::pin!(asks);
        assert!(
            tokio::time::timeout(Duration::ZERO, &mut asks)
                .await
                .is_err()
        );
        go.send(()).unwrap();
        assert_eq!(asks.await.unwrap().value, 2);
    }

    #[tokio::test]
    async fn a_failed_or_partial_run_leaves_what_was_kept() {
        let answers = kept(1);
        let start = Instant::now();
        let later = start + Duration::from_secs(1);
        assert_eq!(ask(&answers, "a", None, start, keep(1)).await, Some(1));
        for failing in [|| panic!("on purpose"), || None] {
            let failed = ask(&answers, "a", Some(later), later, failing).await;
            assert_eq!(failed, None);
        }
        assert_eq!(answers.kept(&"a", 0).unwrap().value, 1);
        let partial = || {
            Some(Worked {
                value: 2,
                keep: false,
            })
        };
        // Whoever waits for it still gets it.
        let answered = ask(&answers, "a", Some(later), later, partial).await;
        assert_eq!(answered, Some(2));
        assert_eq!(answers.kept(&"a", 0).unwrap().value, 1);
        assert!(answers.running(&"a", 0).is_none());
    }

    #[tokio::test]
    async fn a_restore_drops_what_was_kept_and_what_was_under_way() {
        let answers = kept(1);
        let start = Instant::now();
        assert_eq!(ask(&answers, "a", None, start, keep(1)).await, Some(1));
        let (go, gate) = mpsc::channel::<()>();
        let later = start + Duration::from_secs(1);
        let Found::Run(before) = answers.look(&"a", 0, Some(later), later, move || {
            gate.recv().unwrap();
            Some(Worked {
                value: 2,
                keep: true,
            })
        }) else {
            panic!("nothing new enough was kept")
        };
        assert!(answers.kept(&"a", 1).is_none());
        assert!(answers.running(&"a", 1).is_none());
        let Found::Run(after) = answers.look(&"a", 1, None, later, keep(3)) else {
            panic!("the answer from before the restore was served")
        };
        assert_eq!(after.ended().await.unwrap().value, 3);
        // The one from before ends late, and changes nothing.
        go.send(()).unwrap();
        assert_eq!(before.ended().await.unwrap().value, 2);
        assert_eq!(answers.kept(&"a", 1).unwrap().value, 3);
    }

    #[tokio::test]
    async fn the_question_asked_longest_ago_makes_room() {
        let answers = kept(2);
        let start = Instant::now();
        for (question, value) in [("a", 1), ("b", 2)] {
            ask(&answers, question, None, start, keep(value)).await;
        }
        assert!(answers.kept(&"a", 0).is_some());
        ask(&answers, "c", None, start, keep(3)).await;
        assert!(answers.kept(&"b", 0).is_none());
        assert!(answers.kept(&"a", 0).is_some());
        assert!(answers.kept(&"c", 0).is_some());
        assert_eq!(answers.lock().by_question.len(), 2);
    }
}
