// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Whether the owner's browser ever asked for the journal page this window
//! opened. Windows reports that it handed the link over, not that a page came
//! of it: a browser can open a tab and never ask for anything. The journal
//! knows whether the link was used, so the window asks the journal.

/// What the journal says about one link it made.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LinkState {
    /// Not used yet, and still good.
    Waiting,
    /// Its life ended and no browser asked for it.
    Unused,
    /// A browser asked for it, in time or late.
    Asked,
    /// The journal doesn't know this link, or doesn't have this answer.
    Unknown,
    /// The journal didn't answer.
    NoAnswer,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Verdict {
    KeepWatching,
    Opened,
    NeverOpened,
    /// Nothing can be said about this page, so nothing is.
    CannotTell,
}

/// `links` are the ones opened since a page last came up, oldest first. Any of
/// them reaching the journal means the owner has a page.
pub fn verdict(links: &[LinkState]) -> Verdict {
    if links.contains(&LinkState::Asked) {
        return Verdict::Opened;
    }
    if links.contains(&LinkState::NoAnswer) {
        return Verdict::KeepWatching;
    }
    match links.last() {
        Some(LinkState::Unused) => Verdict::NeverOpened,
        Some(LinkState::Waiting) => Verdict::KeepWatching,
        _ => Verdict::CannotTell,
    }
}

#[cfg(windows)]
pub use watcher::PageWatch;

#[cfg(windows)]
mod watcher {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    use super::{LinkState, Verdict, verdict};
    use crate::setup_flow::Event;

    const EVERY: Duration = Duration::from_millis(1500);
    /// Once the owner has been told, only a late page is left to notice, and
    /// that can come whenever they go back to the blank tab.
    const EVERY_ONCE_TOLD: Duration = Duration::from_secs(5);
    const EVERY_LATER: Duration = Duration::from_secs(60);
    const LATER: Duration = Duration::from_secs(60 * 60);
    /// More presses than this in one stretch leave the oldest unwatched.
    const MAX_LINKS: usize = 8;

    #[derive(Clone, Default)]
    pub struct PageWatch {
        newest: Arc<AtomicU64>,
        links: Arc<Mutex<Vec<String>>>,
    }

    impl PageWatch {
        fn links(&self) -> std::sync::MutexGuard<'_, Vec<String>> {
            self.links.lock().unwrap_or_else(|e| e.into_inner())
        }

        /// The session's own count: a watch it has left behind ends.
        pub fn follow(&self, watch: u64) {
            self.newest.store(watch, Ordering::SeqCst);
        }

        /// Watch `link`, and the earlier ones that never came up, until a
        /// browser asks for one or the session leaves this watch behind.
        pub fn start(&self, watch: u64, link: String, tell: impl Fn(Event) + Send + 'static) {
            let links = {
                let mut links = self.links();
                links.push(link);
                let extra = links.len().saturating_sub(MAX_LINKS);
                links.drain(..extra);
                links.clone()
            };
            let this = self.clone();
            std::thread::spawn(move || {
                let started = Instant::now();
                let mut told = false;
                loop {
                    let later = started.elapsed() >= LATER;
                    std::thread::sleep(match (told, later) {
                        (false, false) => EVERY,
                        (true, false) => EVERY_ONCE_TOLD,
                        (true, true) => EVERY_LATER,
                        // An hour without an answer, and nothing to take back.
                        (false, true) => return,
                    });
                    if this.newest.load(Ordering::SeqCst) != watch {
                        return;
                    }
                    let states: Vec<LinkState> = links
                        .iter()
                        .map(|link| crate::convey::link_state(link))
                        .collect();
                    match verdict(&states) {
                        Verdict::KeepWatching => {}
                        Verdict::Opened | Verdict::CannotTell => {
                            this.links().retain(|link| !links.contains(link));
                            if told {
                                tell(Event::JournalPageWatched {
                                    watch,
                                    never_opened: false,
                                });
                            }
                            return;
                        }
                        Verdict::NeverOpened if told => {}
                        Verdict::NeverOpened => {
                            told = true;
                            log::warn!("no browser asked for the journal page this window opened");
                            tell(Event::JournalPageWatched {
                                watch,
                                never_opened: true,
                            });
                        }
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::LinkState::{Asked, NoAnswer, Unknown, Unused, Waiting};
    use super::{Verdict, verdict};

    #[test]
    fn a_page_is_called_unopened_only_when_no_link_was_ever_used() {
        for (links, expected) in [
            (vec![Waiting], Verdict::KeepWatching),
            (vec![Unused], Verdict::NeverOpened),
            (vec![Asked], Verdict::Opened),
            // The second press waits its own turn.
            (vec![Unused, Waiting], Verdict::KeepWatching),
            (vec![Unused, Unused], Verdict::NeverOpened),
            // A slow first tab counts, whatever the second one does.
            (vec![Asked, Waiting], Verdict::Opened),
            (vec![Asked, Unused], Verdict::Opened),
            (vec![Unused, Asked], Verdict::Opened),
            // A journal that restarted, is older, or doesn't answer.
            (vec![Unknown], Verdict::CannotTell),
            (vec![Unused, Unknown], Verdict::CannotTell),
            (vec![Unknown, Unused], Verdict::NeverOpened),
            (vec![NoAnswer], Verdict::KeepWatching),
            (vec![NoAnswer, Unused], Verdict::KeepWatching),
            (vec![NoAnswer, Asked], Verdict::Opened),
            (vec![], Verdict::CannotTell),
        ] {
            assert_eq!(verdict(&links), expected, "{links:?}");
        }
    }
}
