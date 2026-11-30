// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Darwin direct-parent exit observation backed by `kqueue(2)`.

use nix::errno::Errno;
use nix::sys::event::{EvFlags, EventFilter, FilterFlag, KEvent, Kqueue};
use thiserror::Error;

use crate::process::ProcessInstance;

/// A registered `EVFILT_PROC` exit watch for one birth-admitted parent PID.
pub struct DarwinParentExitWatcher {
    queue: Kqueue,
    parent_pid: u32,
}

/// Failure to register or wait on Darwin's kernel parent-exit source.
#[derive(Debug, Error)]
pub enum DarwinParentWatchError {
    #[error("could not create Darwin parent-exit kqueue: {0}")]
    CreateKqueue(Errno),
    #[error("could not register Darwin parent-exit filter: {0}")]
    RegisterExitFilter(Errno),
    #[error("could not wait for Darwin parent-exit filter: {0}")]
    Wait(Errno),
}

impl DarwinParentExitWatcher {
    /// Register the exit filter before the caller's final parent recheck.
    pub fn register(parent: ProcessInstance) -> Result<Self, DarwinParentWatchError> {
        let queue = Kqueue::new().map_err(DarwinParentWatchError::CreateKqueue)?;
        let registration = KEvent::new(
            parent.pid as usize,
            EventFilter::EVFILT_PROC,
            EvFlags::EV_ADD | EvFlags::EV_ENABLE | EvFlags::EV_CLEAR | EvFlags::EV_RECEIPT,
            FilterFlag::NOTE_EXIT,
            0,
            0,
        );
        let mut receipts = [empty_event()];
        let count = queue
            .kevent(&[registration], &mut receipts, None)
            .map_err(DarwinParentWatchError::RegisterExitFilter)?;
        if count != 1 || receipts[0].data() != 0 {
            return Err(DarwinParentWatchError::RegisterExitFilter(Errno::from_raw(
                receipts[0].data() as i32,
            )));
        }
        Ok(Self {
            queue,
            parent_pid: parent.pid,
        })
    }

    /// Block until the kernel reports this exact watched parent exited.
    ///
    /// A signal handled on this thread interrupts the wait while the parent
    /// lives on. A service that has spawned a child handles `SIGCHLD`, and the
    /// kernel may run that handler here, so the wait resumes instead of
    /// reporting the parent lost.
    pub fn wait_for_exit(&self) -> Result<(), DarwinParentWatchError> {
        let mut events = [empty_event()];
        let count = loop {
            match self.queue.kevent(&[], &mut events, None) {
                Err(Errno::EINTR) => continue,
                result => break result.map_err(DarwinParentWatchError::Wait)?,
            }
        };
        let event = events[0];
        if count != 1
            || event.ident() != self.parent_pid as usize
            || event.filter().map_err(DarwinParentWatchError::Wait)? != EventFilter::EVFILT_PROC
            || !event.fflags().contains(FilterFlag::NOTE_EXIT)
        {
            return Err(DarwinParentWatchError::Wait(Errno::EINVAL));
        }
        if event.flags().contains(EvFlags::EV_ERROR) {
            return Err(DarwinParentWatchError::Wait(Errno::from_raw(
                event.data() as i32
            )));
        }
        Ok(())
    }
}

fn empty_event() -> KEvent {
    KEvent::new(
        0,
        EventFilter::EVFILT_PROC,
        EvFlags::empty(),
        FilterFlag::empty(),
        0,
        0,
    )
}

#[cfg(all(test, feature = "full-tests"))]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use nix::sys::pthread::{pthread_kill, pthread_self};
    use nix::sys::signal::Signal;
    use tokio::signal::unix::{SignalKind, signal};

    use super::DarwinParentExitWatcher;
    use crate::process::{InspectResult, ProcessInstanceSource, SystemProcessInstanceSource};

    #[test]
    fn a_child_exit_signal_on_the_watching_thread_is_not_read_as_the_parent_exiting() {
        // Hold a SIGCHLD handler the way a service does once it has spawned a child.
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("runtime");
        let _child_signals = {
            let _context = runtime.enter();
            signal(SignalKind::child()).expect("SIGCHLD handler")
        };
        let mut parent = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .expect("stand-in parent");
        let InspectResult::Present { instance, .. } =
            SystemProcessInstanceSource.inspect(parent.id())
        else {
            panic!("stand-in parent is not visible");
        };
        let watcher = DarwinParentExitWatcher::register(instance).expect("register");
        let (thread_sender, thread_receiver) = mpsc::channel();
        let (result_sender, result_receiver) = mpsc::channel();
        let watch = std::thread::spawn(move || {
            thread_sender.send(pthread_self()).expect("thread id");
            let _ = result_sender.send(watcher.wait_for_exit());
        });
        let watching = thread_receiver.recv().expect("watching thread");

        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(10));
            if let Ok(early) = result_receiver.try_recv() {
                panic!("the watch ended while the parent was still running: {early:?}");
            }
            pthread_kill(watching, Signal::SIGCHLD).expect("signal the watching thread");
        }
        std::thread::sleep(Duration::from_millis(50));
        if let Ok(early) = result_receiver.try_recv() {
            panic!("the watch ended while the parent was still running: {early:?}");
        }

        parent.kill().expect("end the stand-in parent");
        parent.wait().expect("reap the stand-in parent");
        assert!(matches!(
            result_receiver.recv_timeout(Duration::from_secs(5)),
            Ok(Ok(()))
        ));
        watch.join().expect("watching thread");
    }
}
