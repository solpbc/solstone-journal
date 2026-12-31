// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Import admission can read gigabytes. Keep one reader and a small,
//! nonblocking mailbox. The queue alone can accept an execution.
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread::JoinHandle;

use serde_json::{Map, json};
use solstone_core_callosum::CallosumSocketServer;
use solstone_core_system::queue::{SubmitOutcome, TaskQueue};
use solstone_core_system::request::ExecutionRequest;
use solstone_core_system::schedule::{ScheduleEngine, ScheduleEntry, read_enabled_schedule_entry};

use super::bus::emit;

type Job = Box<dyn FnOnce() + Send>;
const LIMIT: usize = 8;

struct Reader {
    jobs: mpsc::SyncSender<Job>,
    worker: JoinHandle<()>,
}

#[derive(Default)]
pub(super) struct Imports {
    pub stopped: Arc<AtomicBool>,
    reader: Mutex<Option<Reader>>,
    retiring: Option<JoinHandle<()>>,
    // A reference stays reserved through delivery of the result. A second
    // schedule mark cannot overtake its outstanding admission.
    pending: Mutex<BTreeMap<String, Option<String>>>,
    results: Arc<Mutex<Vec<(String, bool)>>>,
}

impl Imports {
    pub fn active(&self, name: &str) -> bool {
        self.pending
            .lock()
            .unwrap()
            .values()
            .any(|item| item.as_deref() == Some(name))
    }

    pub fn collect(&self, mut scheduler: Option<&mut ScheduleEngine>) {
        let completed = std::mem::take(&mut *self.results.lock().unwrap());
        let mut pending = self.pending.lock().unwrap();
        for (reference, accepted) in completed {
            if let Some(Some(name)) = pending.remove(&reference)
                && accepted
                && let Some(engine) = scheduler.as_deref_mut()
            {
                engine.accepted_deferred(&name);
            }
        }
    }

    pub fn submit(
        &self,
        queue: &TaskQueue,
        server: &Arc<CallosumSocketServer>,
        journal: &Path,
        request: ExecutionRequest,
        entry: Option<ScheduleEntry>,
    ) {
        let (reference, name) = match &request {
            ExecutionRequest::Bus(task) => (task.reference.clone(), None),
            ExecutionRequest::Scheduled(task) => {
                (task.reference.clone(), task.scheduler_name.clone())
            }
        };
        let mut pending = self.pending.lock().unwrap();
        if pending.contains_key(&reference) || queue.contains_reference(&reference) {
            return;
        }
        let fail = || {
            if name.is_none() {
                refuse(server, &reference);
            }
        };
        if pending.len() >= LIMIT || self.stopped.load(Ordering::Acquire) {
            return fail();
        }
        let mut reader = self.reader.lock().unwrap();
        if reader.is_none() {
            let (jobs, receive) = mpsc::sync_channel::<Job>(LIMIT);
            let worker = std::thread::Builder::new()
                .name("import-admission".into())
                .spawn(move || {
                    for job in receive {
                        job();
                    }
                });
            let Ok(worker) = worker else {
                return fail();
            };
            *reader = Some(Reader { jobs, worker });
        }
        let submit = queue.defer_submission(request);
        let results = self.results.clone();
        let stop = self.stopped.clone();
        let events = server.clone();
        let key = reference.clone();
        let schedule = name.clone();
        let path = journal.join("config/schedules.json");
        let job = Box::new(move || {
            let current = || {
                !stop.load(Ordering::Acquire)
                    && match (&schedule, &entry) {
                        (Some(name), Some(entry)) => read_enabled_schedule_entry(&path, name)
                            .is_ok_and(|(loaded, _)| loaded.as_ref() == Some(entry)),
                        _ => true,
                    }
            };
            let accepted =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| submit(&current)))
                    .is_ok_and(|result| result != SubmitOutcome::Rejected);
            if let Some(name) = schedule {
                if accepted {
                    emit(
                        &events,
                        "supervisor",
                        "scheduled",
                        Map::from_iter([
                            ("scheduler_name".into(), json!(name)),
                            ("ref".into(), json!(key)),
                        ]),
                    );
                }
            } else if !accepted {
                refuse(&events, &key);
            }
            results.lock().unwrap().push((key, accepted));
        });
        if reader.as_ref().unwrap().jobs.try_send(job).is_err() {
            return fail();
        }
        pending.insert(reference, name);
    }

    pub fn stop(&mut self) {
        self.stopped.store(true, Ordering::Release);
        if let Some(reader) = self.reader.get_mut().unwrap().take() {
            drop(reader.jobs);
            self.retiring = Some(reader.worker);
        }
    }

    pub fn finished(&self) -> bool {
        self.retiring.as_ref().is_none_or(JoinHandle::is_finished)
    }
}

impl Drop for Imports {
    fn drop(&mut self) {
        self.stop();
        super::shutdown::finish_workers_until(
            std::time::Instant::now() + std::time::Duration::from_millis(500),
            || self.finished(),
        );
    }
}

fn refuse(server: &CallosumSocketServer, reference: &str) {
    log::warn!("supervisor: import admission refused");
    emit(
        server,
        "supervisor",
        "stopped",
        Map::from_iter([
            ("ref".into(), json!(reference)),
            ("service".into(), json!("importer")),
            ("exit_code".into(), json!(-1)),
        ]),
    );
}
