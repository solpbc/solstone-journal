// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! How long a restic command waits for another job's lock on the backup.

use std::time::Duration;

/// Long enough to outlast most scheduled clean-ups, which start on the same
/// daily tick as media offload and have the repository to themselves.
const REPOSITORY_LOCK_WAIT: Duration = Duration::from_secs(30 * 60);
/// What a wait leaves of the command's own time, so a lock is reported as a lock
/// and a command that gets its turn can still finish.
const KEPT_FOR_THE_COMMAND: Duration = Duration::from_secs(5 * 60);

/// How long a command that may run for `limit` waits. Always less than `limit`,
/// so take both from one reading of the time that's left.
pub fn repository_lock_wait(limit: Duration) -> Duration {
    limit
        .saturating_sub(KEPT_FOR_THE_COMMAND)
        .max(limit / 2)
        .min(REPOSITORY_LOCK_WAIT)
}

/// The arguments that make a command that may run for `limit` wait.
pub fn retry_lock(limit: Duration) -> [String; 2] {
    let wait = repository_lock_wait(limit).as_secs();
    let wait = if wait.is_multiple_of(60) {
        format!("{}m", wait / 60)
    } else {
        format!("{wait}s")
    };
    ["--retry-lock".to_owned(), wait]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_command_waits_half_an_hour_and_always_less_than_it_may_run() {
        const MINUTE: u64 = 60;
        for (limit, wait) in [
            (48 * 60 * MINUTE, "30m"),
            (60 * MINUTE, "30m"),
            (35 * MINUTE, "30m"),
            (30 * MINUTE, "25m"),
            (10 * MINUTE, "5m"),
            (3 * MINUTE, "90s"),
            (3, "1s"),
            (0, "0m"),
        ] {
            assert_eq!(
                retry_lock(Duration::from_secs(limit)),
                ["--retry-lock", wait],
                "{limit}"
            );
        }
        for limit in 1..=3 * 60 * MINUTE {
            let limit = Duration::from_secs(limit);
            assert!(repository_lock_wait(limit) < limit, "{limit:?}");
        }
    }
}
