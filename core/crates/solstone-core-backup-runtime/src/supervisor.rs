// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

//! Asks the supervisor to start one of the backup's jobs.

use std::path::Path;
use std::time::Duration;

use serde_json::json;
use solstone_core_callosum::CallosumOneShotSender;

const SEND_TIMEOUT: Duration = Duration::from_secs(2);

/// False when it couldn't be asked.
pub fn request(root: &Path, command: &str) -> bool {
    let cmd =
        solstone_core_system::partition::canonical_journal_command(["maintenance", "run", command]);
    let line = json!({"tract":"supervisor","event":"request","cmd":cmd});
    CallosumOneShotSender::new(root.join("health/callosum.sock"), SEND_TIMEOUT)
        .send_line(&format!("{line}\n"))
        .is_ok()
}
