// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) 2026 sol pbc

use std::ffi::OsStr;
use std::path::Path;

use solstone_core_format::content::LIBRARY_PHOTO_RESULT;
use solstone_core_journal_io::copy_excludes::{copy_excluded, copy_file_excluded};
use solstone_core_journal_io::is_day_key;
use solstone_core_journal_io::operational_log::{
    OplogFormat, OplogNameClassification, classify_oplog_name,
};

/// Portable export preserves journal data, settings, and credentials.
/// Only identified runtime, rebuildable, and temporary state is omitted.
/// Backup membership remains governed by the shared copy policy.
const PRUNED_ROOTS: &[&str] = &["indexer", "cache", ".cache"];

const EXTRA_PREFIXES: &[&str] = &[
    "imports/archive-merge-work",
    "awareness/activity_state",
    "awareness/activity_settle",
    // This computer's running tasks. Each record is deleted when its task ends.
    "health/task-queue/in-flight",
    "apps/support/portal",
    ".agents/skills/journal",
    ".agents/skills/solstone",
    ".claude/skills/journal",
    ".claude/skills/solstone",
];

const OMITTED_REGULAR_FILES: &[&str] = &[
    "stats-refresh-work.json",
    "stats-refresh-work.json.lock",
    "stats.json.lock",
    "backup-activity.lock",
    "awareness/discovery_clusters.json",
    "awareness/activity_state.json",
    "awareness/speaker_candidates.json.lock",
    "awareness/speaker_candidates_backfill.json.lock",
    "solstone/apps/map/places.json.lock",
    "solstone/apps/body/hidden-days.json.lock",
    "imports/.lock",
    "imports/folder-attempts.lock",
    "imports/.strava.lock",
    "imports/.oura.lock",
    "imports/.apple_health.lock",
    "imports/.garmin.lock",
    "imports/.granola.lock",
    "imports/plaud.json.lock",
    "imports/oura.json.lock",
    "streams/.registry.lock",
    "health/heartbeat.log",
    "health/steward.log",
    "health/service.log",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DenyAction {
    Include,
    Skip,
    TreePrune,
}

pub(crate) fn deny_top_level(name: &str) -> DenyAction {
    let original_name = name;
    #[cfg(windows)]
    let name = name.to_ascii_lowercase();
    #[cfg(windows)]
    let name = name.as_str();
    if PRUNED_ROOTS.contains(&name) {
        DenyAction::TreePrune
    } else if solstone_core_journal::is_trash_root_name(std::ffi::OsStr::new(original_name))
        || is_server_staging_root(name)
        || portable_copy_excluded(original_name)
    {
        DenyAction::Skip
    } else {
        DenyAction::Include
    }
}

/// A raw library segment has its own coordinate. While the private input
/// exists, even a partially installed original must stay out of the copy.
pub(crate) fn library_photo_segment(member: &str) -> bool {
    let mut parts = member.split('/');
    matches!((parts.next(), parts.next(), parts.next(), parts.next(), parts.next()),
        (Some("chronicle"), Some(day), Some("photos"), Some(_), None) if is_day_key(day))
}

/// Where the library photo in a folder stands.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LibraryPhoto {
    /// Not a library photo, or its private input is gone. Nothing special here.
    Settled,
    /// Not approved yet. Only what [`copied_while_photo_waits`] names is copied.
    Waiting,
    /// Approved, with the private input still there. Its public files were
    /// written before its result, so a listing made earlier can miss some.
    Kept,
}

/// Decide where a folder's photo stands. Each question is asked only when the
/// answer turns on it. `result` is what the photo's result file says, if it's there.
pub(crate) fn library_photo<E>(
    folder: &str,
    has_input: impl FnOnce() -> bool,
    result: impl FnOnce() -> Result<Option<Vec<u8>>, E>,
) -> Result<LibraryPhoto, E> {
    if !library_photo_segment(folder) || !has_input() {
        return Ok(LibraryPhoto::Settled);
    }
    let kept = result()?.is_some_and(|bytes| {
        serde_json::from_slice::<serde_json::Value>(&bytes).is_ok_and(|v| v["status"] == "kept")
    });
    Ok(if kept {
        LibraryPhoto::Kept
    } else {
        LibraryPhoto::Waiting
    })
}

/// Whether a file directly in a waiting photo's folder is copied: the photo's
/// result, or a recording that shares the folder. Decided by name alone, so a
/// private file can come and go without being looked at. Only a regular file counts.
pub(crate) fn copied_while_photo_waits(name: &Path) -> bool {
    name == Path::new(LIBRARY_PHOTO_RESULT)
        || solstone_core_processing_record::media::independent_recording(name)
}

/// The face inputs and Glow face samples kept beside a segment's media: private
/// derived evidence, never portable export data. An encrypted backup keeps them.
fn is_segment_face_data(member: &str) -> bool {
    #[cfg(windows)]
    let member = member.to_ascii_lowercase();
    let mut parts = member.split('/');
    // A segment sits in a stream, or directly under its day.
    parts.next() == Some("chronicle")
        && parts.next().is_some_and(is_day_key)
        && parts
            .skip(1)
            .any(|name| name.starts_with(".faces-v1-") || name.ends_with(".gfaces"))
}

pub(crate) fn deny_member(member: &str, regular_file: bool) -> bool {
    let original_member = member;
    // The trash is never part of a copy of the journal. Omitted silently: a
    // pruned root would be named to the owner.
    let first = member.split('/').next().unwrap_or(member);
    if solstone_core_journal::is_trash_root_name(std::ffi::OsStr::new(first)) {
        return true;
    }
    if is_server_staging_root(first) || is_running_talent_log(member) {
        return true;
    }
    if is_segment_face_data(member) {
        return true;
    }
    if portable_copy_excluded(member) || (regular_file && copy_file_excluded(member)) {
        return true;
    }
    #[cfg(windows)]
    if windows_runtime_state(member) {
        return true;
    }
    #[cfg(windows)]
    let member = member.to_ascii_lowercase();
    #[cfg(windows)]
    let member = member.as_str();
    if PRUNED_ROOTS
        .iter()
        .chain(EXTRA_PREFIXES.iter())
        .any(|prefix| {
            member == *prefix
                || member
                    .strip_prefix(prefix)
                    .is_some_and(|tail| tail.starts_with('/'))
        })
    {
        return true;
    }
    if !regular_file {
        return false;
    }
    if OMITTED_REGULAR_FILES.contains(&member) {
        return true;
    }
    if is_root_supervisor_log(member) {
        return true;
    }
    if is_generated_leaf(member) {
        return true;
    }
    if is_identified_runtime_lock(member) {
        return true;
    }
    if is_canonical_oplog_log(original_member) {
        return true;
    }
    false
}

/// A server being adopted is unpacked, decrypted, at the journal root under this
/// name before it moves to `pds`. One cut short leaves its folder behind.
fn is_server_staging_root(name: &str) -> bool {
    let prefix = ".pds-restore-";
    name.get(..prefix.len()).is_some_and(|head| {
        if cfg!(windows) {
            head.eq_ignore_ascii_case(prefix)
        } else {
            head == prefix
        }
    })
}

/// The log of a thinking run that hasn't ended: `talents/<name>/<id>_active.jsonl`.
/// Its run renames it to `<id>.jsonl` when it ends, and that one is exported.
fn is_running_talent_log(member: &str) -> bool {
    let parts = member.split('/').collect::<Vec<_>>();
    let [root, _, leaf] = parts.as_slice() else {
        return false;
    };
    let suffix = "_active.jsonl";
    if cfg!(windows) {
        root.eq_ignore_ascii_case("talents") && leaf.to_ascii_lowercase().ends_with(suffix)
    } else {
        *root == "talents" && leaf.ends_with(suffix)
    }
}

/// Known legacy Solstone-managed symlinks left in older journals (top-level
/// agent instruction aliases, pre-rename skill links, legacy `.log` aliases,
/// and legacy chat bookmark links). Omitted silently only when the entry is a
/// symlink so regular owner files at the same paths stay in the archive.
pub(crate) fn deny_legacy_symlink(member: &str) -> bool {
    #[cfg(windows)]
    let owned = member.to_ascii_lowercase();
    #[cfg(windows)]
    let member = owned.as_str();
    let exact = if cfg!(windows) {
        matches!(
            member,
            "claude.md" | "gemini.md" | ".agents/skills/sol" | ".claude/skills/sol"
        )
    } else {
        matches!(
            member,
            "CLAUDE.md" | "GEMINI.md" | ".agents/skills/sol" | ".claude/skills/sol"
        )
    };
    if exact {
        return true;
    }
    let parts: Vec<&str> = member.split('/').collect();
    match parts.as_slice() {
        ["health" | "talents" | "agents", leaf] if is_nonempty_log_leaf(leaf) => true,
        ["chronicle", day, "health", leaf] if is_day_key(day) && is_nonempty_log_leaf(leaf) => true,
        ["apps", "chat", "bookmarks", leaf] if !leaf.is_empty() => true,
        _ => false,
    }
}

fn is_nonempty_log_leaf(leaf: &str) -> bool {
    leaf.ends_with(".log") && leaf.len() > ".log".len()
}

/// Identified writer-owned runtime `.lock` sidecars outside `health/`, `config/`,
/// `link/`, `backup/`, and `mcp-endpoint/`.
///
/// Arbitrary owner files whose names happen to end in `.lock` (such as
/// `notes/contract.lock` or `imports/<id>/original.lock`) remain included.
fn is_identified_runtime_lock(member: &str) -> bool {
    let parts: Vec<&str> = member.split('/').collect();
    match parts.as_slice() {
        // Per-stream metadata lock sidecars: `streams/<name>.json.lock`.
        ["streams", leaf] if leaf.ends_with(".json.lock") && leaf.len() > ".json.lock".len() => {
            true
        }
        // Per-import runtime locks directly inside an import folder.
        ["imports", id, leaf]
            if !id.is_empty()
                && matches!(
                    *leaf,
                    ".lock" | ".lock.lock" | "thinking.lock" | "import.json.lock"
                ) =>
        {
            true
        }
        // Per-entity voiceprint writer lock sidecar.
        ["entities", id, "voiceprints.npz.lock"] if !id.is_empty() => true,
        // Per-facet activity folder lock.
        ["facets", id, "activities", ".lock"] if !id.is_empty() => true,
        // Per-day location reconciliation & accuracy worker locks under `chronicle/<day>/health/`.
        ["chronicle", day, "health", ".location-publication.lock"] if is_day_key(day) => true,
        ["chronicle", day, "health", "accuracy", leaf]
            if is_day_key(day)
                && matches!(
                    *leaf,
                    ".worker.lock"
                        | ".worker.lock.lock"
                        | ".publication.lock"
                        | ".publication.lock.lock"
                ) =>
        {
            true
        }
        _ => false,
    }
}

// These shared backup exclusions protect installation credentials. A full
// owner export retains them, while their runtime candidates and removal pivots
// remain throwaway state. All other shared rules apply without modification.
fn is_sign_in_credential_member(member: &str) -> bool {
    member
        .strip_prefix("config/")
        .and_then(|rest| rest.split('/').next())
        .is_some_and(|first| first.contains("-sign-in.json"))
}

fn portable_copy_excluded(member: &str) -> bool {
    if is_sign_in_credential_member(member) {
        return member.split('/').any(|part| {
            part.starts_with(".removing_")
                || part.starts_with(".tmp")
                || part.ends_with(".tmp")
                || part.ends_with(".lock")
        });
    }
    if member == "backup/hosted/binding.json" {
        return false;
    }
    copy_excluded(member)
}

#[cfg(windows)]
fn windows_runtime_state(member: &str) -> bool {
    let Some((root, tail)) = member.split_once('/') else {
        return false;
    };
    let root = root.to_ascii_lowercase();
    if matches!(root.as_str(), "mcp-endpoint" | "tiles") {
        // Every pattern under mcp-endpoint/ and tiles/ is ASCII lowercase and application-owned.
        return copy_excluded(&format!("{root}/{}", tail.to_ascii_lowercase()));
    }
    // Recognize runtime namespaces without changing shared leaf patterns.
    ["config", "link", "backup"].contains(&root.as_str())
        && portable_copy_excluded(&format!("{root}/{tail}"))
}

fn is_root_supervisor_log(member: &str) -> bool {
    if member == "supervisor.log" {
        return true;
    }
    if let Some(tail) = member.strip_prefix("supervisor.") {
        return !tail.is_empty() && tail.bytes().all(|byte| byte.is_ascii_digit());
    }
    false
}

fn is_generated_leaf(member: &str) -> bool {
    if matches!(
        member,
        "task_log.txt"
            | "stats.json"
            | "stats-dashboard.json"
            | "stats-health.json"
            | "stats-evidence.json"
    ) {
        return true;
    }
    let parts: Vec<&str> = member.split('/').collect();
    if parts.len() == 3
        && parts[0] == "chronicle"
        && is_day_key(parts[1])
        && (parts[2] == "task_log.txt" || parts[2] == "stats.json")
    {
        return true;
    }
    false
}

fn is_canonical_oplog_log(member: &str) -> bool {
    let parts: Vec<&str> = member.split('/').collect();
    if parts.len() == 4
        && is_day_key(parts[1])
        && if cfg!(windows) {
            parts[0].eq_ignore_ascii_case("chronicle") && parts[2].eq_ignore_ascii_case("health")
        } else {
            parts[0] == "chronicle" && parts[2] == "health"
        }
    {
        let leaf = parts[3];
        if let OplogNameClassification::Candidate(Ok(name)) = classify_oplog_name(OsStr::new(leaf))
        {
            return name.format() == OplogFormat::Log;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;

    use solstone_core_journal_io::copy_excludes::{copy_excluded, copy_file_excluded};
    use solstone_core_journal_io::operational_log::{
        OplogFormat, OplogNameClassification, classify_oplog_name,
    };

    use super::{DenyAction, deny_legacy_symlink, deny_member, deny_top_level};

    const LOG_LEAF: &str = "oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.log";
    const JSONL_LEAF: &str = "oplog--cortex~1ee11af4ed5d63caf142a30a96ba124b--20260901T164233.381904Z--8f03cabead7e441d83f6c92b2d89a021--daily-think~7df259e6285645a5f9ea769caa484e07.jsonl";
    const MALFORMED_LEAF: &str = "oplog--not-a-name.log";

    #[test]
    fn private_face_evidence_is_not_exported() {
        for leaf in [
            ".faces-v1-abc.jsonl",
            ".faces-v1-abc.npy",
            ".faces-v1-abc-1-0.jpg",
        ] {
            assert!(deny_member(
                &format!("chronicle/20261101/desktop/090000_300/{leaf}"),
                true
            ));
        }
        assert!(deny_member(
            "chronicle/20261101/desktop/090000_300/.faces-v1-abc-crops",
            false
        ));
        assert!(!deny_member(
            "chronicle/20261101/desktop/090000_300/photo.jpg",
            true
        ));
    }

    #[test]
    fn face_data_stays_out_of_exports_in_every_segment_and_in_backups() {
        let segments = [
            "chronicle/20261101/desktop/090000_300",
            "chronicle/20261101/090000_300",
        ];
        for segment in segments {
            for leaf in [
                ".faces-v1-abc.jsonl",
                ".faces-v1-abc.npy",
                "glow-0.gfaces",
                "glow-12.gfaces",
            ] {
                let member = format!("{segment}/{leaf}");
                assert!(deny_member(&member, true), "{member}");
                assert!(!copy_excluded(&member), "{member}");
                assert!(!copy_file_excluded(&member), "{member}");
            }
            assert!(deny_member(
                &format!("{segment}/.faces-v1-abc-crops"),
                false
            ));
            for leaf in ["glow-0.gframe", "glow-0.gtext", "glow.json", "faces.jsonl"] {
                let member = format!("{segment}/{leaf}");
                assert!(!deny_member(&member, true), "{member}");
            }
        }
        for member in [
            "Chronicle/20261101/Desktop/090000_300/.Faces-V1-abc.npy",
            "chronicle/20261101/090000_300/.FACES-v1-abc.jsonl",
            "chronicle/20261101/phone/090000_300/Glow-0.GFACES",
            "CHRONICLE/20261101/090000_300/glow-0.GFaces",
        ] {
            assert_eq!(deny_member(member, true), cfg!(windows), "{member}");
        }
    }

    #[test]
    fn the_trash_is_never_exported_and_never_named() {
        assert_eq!(deny_top_level(".trash"), DenyAction::Skip);
        assert!(deny_member(".trash", false));
        assert!(deny_member(
            ".trash/20261108T000000000Z-00000000/item.json",
            true
        ));
        assert!(!deny_member("chronicle/20261108/.trash", false));
    }

    #[test]
    fn a_server_being_adopted_is_never_exported_and_never_named() {
        assert_eq!(deny_top_level(".pds-restore-a1b2"), DenyAction::Skip);
        assert!(deny_member(".pds-restore-a1b2", false));
        assert!(deny_member(".pds-restore-a1b2/live/signing.key", true));
        // Only the journal root holds one.
        assert!(!deny_member("imports/item/.pds-restore-a1b2", false));
        assert!(!deny_member(
            "imports/item/.pds-restore-a1b2/note.txt",
            true
        ));
        assert_eq!(deny_top_level("pds-restore-notes"), DenyAction::Include);
    }

    #[test]
    fn only_a_running_talent_log_is_left_out() {
        for known_regular in [true, false] {
            assert!(deny_member(
                "talents/planning/1767268800000_active.jsonl",
                known_regular
            ));
        }
        for kept in [
            "talents/planning/1767268800000.jsonl",
            "talents/20261222.jsonl",
            "chronicle/20261222/talents/planning/1_active.jsonl",
            "notes/talents/planning/1_active.jsonl",
        ] {
            assert!(!deny_member(kept, true), "{kept}");
        }
    }

    #[test]
    fn portable_tree_prunes_are_root_relative() {
        assert!(matches!(
            classify_oplog_name(OsStr::new(LOG_LEAF)),
            OplogNameClassification::Candidate(Ok(name)) if name.format() == OplogFormat::Log
        ));
        assert!(matches!(
            classify_oplog_name(OsStr::new(JSONL_LEAF)),
            OplogNameClassification::Candidate(Ok(name)) if name.format() == OplogFormat::Jsonl
        ));
        assert!(matches!(
            classify_oplog_name(OsStr::new(MALFORMED_LEAF)),
            OplogNameClassification::Candidate(Err(_))
        ));

        for root in [
            "config",
            "tokens",
            "awareness",
            "apps",
            "backup",
            "solstone",
            "link",
            "mcp-endpoint",
            "peers",
        ] {
            assert_eq!(deny_top_level(root), DenyAction::Include, "{root}");
        }
        for root in ["indexer", "cache", ".cache"] {
            assert_eq!(deny_top_level(root), DenyAction::TreePrune, "{root}");
        }
        assert_eq!(deny_top_level("indexer"), DenyAction::TreePrune);

        let canonical_log_path = format!("chronicle/20260101/health/{LOG_LEAF}");
        let denied = [
            "mcp-endpoint/byo/cutover.sock",
            "mcp-endpoint/byo/ingress.sock",
            "mcp-endpoint/local-door-state.json",
            "mcp-endpoint/lan-door-state.json",
            "mcp-endpoint/byo-door-state.json",
            "mcp-endpoint/owner-state.json",
            "mcp-endpoint/owner-state.display.json",
            "mcp-endpoint/sme-account-replace.json",
            "mcp-endpoint/.create.lock",
            "mcp-endpoint/.door-state-publication.lock",
            "mcp-endpoint/correction-suggestions/suggestions.lock.lock",
            "mcp-endpoint/oauth.json.tmp",
            "mcp-endpoint/.tmp_direct",
            "mcp-endpoint/tls/.tmp_candidate",
            "mcp-endpoint/nested/.removing_old/key",
            "config/chatgpt-sign-in.json.tmp",
            "config/chatgpt-sign-in.json.lock",
            "config/plaud-sign-in.json.tmp",
            "config/plaud-sign-in.json.lock",
            "awareness/discovery_clusters.json",
            "awareness/activity_state.json",
            "health/heartbeat.log",
            "health/steward.log",
            "health/service.log",
            "imports/archive-merge-work/extract/x",
            ".agents/skills/journal",
            "apps/support/portal/index.html",
            "supervisor.log",
            "supervisor.1",
            "supervisor.12",
            "task_log.txt",
            "stats.json",
            "stats-dashboard.json",
            "stats-health.json",
            "stats-evidence.json",
            "chronicle/20260101/task_log.txt",
            "chronicle/20260101/stats.json",
            &canonical_log_path,
        ];
        for path in denied {
            assert!(deny_member(path, true), "{path}");
        }

        let canonical_jsonl_path = format!("chronicle/20260101/health/{JSONL_LEAF}");
        let malformed_log_path = format!("chronicle/20260101/health/{MALFORMED_LEAF}");
        let nested_log_path = format!("chronicle/20260101/health/nested/{LOG_LEAF}");
        let kept = [
            "config/journal.json",
            "config/push-vapid.json",
            "config/push-registry.json",
            "backup/hosted/binding.json",
            "peers/remote/client.key",
            "mcp-endpoint/pop.ed25519.pk8",
            "mcp-endpoint/tls/account-production.pk8",
            "mcp-endpoint/sme-account-replaced.json",
            "mcp-endpoint/sme-account-replaced-seen.json",
            "link/client.json",
            "link/service-ca.key",
            "link",
            "config/chatgpt-sign-in.json",
            "config/chatgpt-sign-in.json.unreadable-1",
            "config/plaud-sign-in.json",
            "config/plaud-sign-in.json.renewal",
            "config/plaud-sign-in.json.unreadable-1",
            "imports/batch/config/journal.json",
            "imports/item/config/journal.json",
            "imports/item/peers/original.txt",
            "health/retention.log",
            "health/pruning-runs/x.jsonl",
            "entities/cache/entity.json",
            "link/client-descriptions.json",
            "supervisor.log.1",
            "supervisor.1a",
            "chronicle/20260101/supervisor.log",
            "chronicle/not-a-day/task_log.txt",
            "imports/item/stats.json",
            "chronicle/20260101/health/heartbeat.log",
            &canonical_jsonl_path,
            &malformed_log_path,
            &nested_log_path,
        ];
        for path in kept {
            assert!(!deny_member(path, true), "{path}");
        }

        assert!(deny_member("mcp-endpoint/local-door-state.json", false));
        assert!(deny_member("mcp-endpoint/byo/ingress.sock", false));
        assert!(deny_member("backup/hosted/binding.json.lock", true));
        assert!(deny_member("backup/hosted/pass-rotation.lock", true));
        assert!(deny_member("backup/hosted/binding.json.tmp", true));
        assert!(deny_member("backup/hosted/.tmp_1", true));
        assert!(deny_member("backup/hosted/.removing_1/binding.json", true));
        #[cfg(windows)]
        {
            assert!(!deny_member("Backup/hosted/binding.json", true));
            assert!(deny_member("Backup/hosted/binding.json.lock", true));
        }
        assert!(!deny_member("awareness/discovery_clusters.json", false));
        assert!(!deny_member("stats.json", false));
        assert!(!deny_member("link", false));
        assert!(!deny_member("link/client-descriptions.json", false));
        assert!(!deny_member("supervisor.log", false));
        assert!(!deny_member(&canonical_log_path, false));
    }

    #[test]
    fn identified_runtime_locks_are_omitted_while_owner_dot_lock_files_survive() {
        let omitted_locks = [
            "backup-activity.lock",
            "health/trash-erasure-epoch.json",
            "imports/.lock",
            "imports/folder-attempts.lock",
            "imports/.strava.lock",
            "imports/.oura.lock",
            "imports/.apple_health.lock",
            "imports/.garmin.lock",
            "imports/.granola.lock",
            "imports/plaud.json.lock",
            "imports/oura.json.lock",
            "imports/20261126_120000/.lock",
            "imports/20261126_120000/.lock.lock",
            "imports/20261126_120000/thinking.lock",
            "imports/20261126_120000/import.json.lock",
            "solstone/apps/map/places.json.lock",
            "solstone/apps/body/hidden-days.json.lock",
            "awareness/speaker_candidates.json.lock",
            "awareness/speaker_candidates_backfill.json.lock",
            "streams/.registry.lock",
            "streams/mic.json.lock",
            "entities/alice/voiceprints.npz.lock",
            "facets/work/activities/.lock",
            "chronicle/20261126/health/.location-publication.lock",
            "chronicle/20261126/health/accuracy/.worker.lock",
            "chronicle/20261126/health/accuracy/.publication.lock",
        ];
        for path in omitted_locks {
            assert!(
                deny_member(path, true),
                "expected omitted runtime lock: {path}"
            );
        }

        let owner_locks = [
            "notes/contract.lock",
            "imports/20261126_120000/original.lock",
            "imports/20261126_120000/nested/.lock",
            "chronicle/20260101/source/120000_60/audio.jsonl.lock",
            "solstone/apps/owner/custom.lock",
            "streams/notes.lock",
            "entities/alice/notes.lock",
            "facets/work/custom.lock",
        ];
        for path in owner_locks {
            assert!(
                !deny_member(path, true),
                "expected owner .lock kept: {path}"
            );
        }
        // Never treat a directory with a runtime-lock name as a regular-file lock.
        assert!(!deny_member("imports/.strava.lock", false));
        assert!(!deny_member("solstone/apps/map/places.json.lock", false));
    }

    #[test]
    fn legacy_symlinks_are_silently_omitted_without_omitting_regular_files() {
        let legacy = [
            "CLAUDE.md",
            "GEMINI.md",
            ".agents/skills/sol",
            ".claude/skills/sol",
            "health/retention.log",
            "health/cron.log",
            "chronicle/20260101/health/sense.log",
            "talents/daily.log",
            "agents/helper.log",
            "apps/chat/bookmarks/pin-1",
        ];
        for path in legacy {
            assert!(
                deny_legacy_symlink(path),
                "expected legacy symlink match: {path}"
            );
        }
        // Regular files at the same paths stay exported unless another regular-file rule omits them.
        for path in [
            "CLAUDE.md",
            "GEMINI.md",
            "health/retention.log",
            "chronicle/20260101/health/sense.log",
            "talents/daily.log",
            "agents/helper.log",
            "apps/chat/bookmarks/pin-1",
        ] {
            assert!(
                !deny_member(path, true),
                "regular owner file must stay exported: {path}"
            );
        }
        let non_legacy = [
            "chronicle/20260101/link",
            ".agents/skills/other",
            ".claude/skills/other",
            "notes/CLAUDE.md",
            "health/.log",
            "health/nested/cron.log",
            "chronicle/not-a-day/health/sense.log",
            "apps/chat/bookmarks/nested/pin-1",
            "shortcut",
        ];
        for path in non_legacy {
            assert!(
                !deny_legacy_symlink(path),
                "non-legacy symlink must be surfaced, not silently hidden: {path}"
            );
        }
    }

    #[test]
    fn tiles_durable_entries_are_exported_and_staging_locks_temps_are_denied() {
        for denied in [
            "tiles/staging/staging.lock",
            "tiles/staging/tu_000000000000000000000001/meta.json",
            "tiles/registry.json.lock",
            "tiles/blobs/.tmp_1_2.tmp",
            "tiles/stores/tl_000000000000000000000001.json.tmp",
        ] {
            assert!(deny_member(denied, true), "should deny {denied}");
        }
        for kept in [
            "tiles/registry.json",
            "tiles/manifests/bafyreiei43iqqdbyvllk4uwt72k3lippamhgodlnlxuyapttkouvx4umq4.cbor",
            "tiles/blobs/bafkreie2grvv6epokcwlxyj3dexqf2hkhuwxop2pg4p7koagzmg3frn4xi",
            "tiles/stores/tl_000000000000000000000001.json",
        ] {
            assert!(!deny_member(kept, true), "should keep {kept}");
        }
    }

    #[test]
    fn in_flight_task_records_are_denied_and_neighbours_are_kept() {
        for (path, regular_file) in [
            ("health/task-queue/in-flight", false),
            ("health/task-queue/in-flight/p-1--b-unknown", false),
            ("health/task-queue/in-flight/p-1--b-unknown/61.json", true),
        ] {
            assert!(deny_member(path, regular_file), "should deny {path}");
        }
        assert!(!deny_member("health/task-queue", false));
        for path in [
            "health/task-queue/holds.jsonl",
            "health/task-queue/in-flight.json",
            "health/task-queue/in-flight-notes/61.json",
            "notes/health/task-queue/in-flight/61.json",
        ] {
            assert!(!deny_member(path, true), "should keep {path}");
        }
        assert_eq!(
            deny_member("Health/Task-Queue/In-Flight/p-1--b-unknown/61.json", true),
            cfg!(windows)
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_mixed_case_tiles_runtime_paths_are_denied() {
        for path in [
            "Tiles/STAGING/tu_000000000000000000000001/meta.json",
            "TILES/registry.json.LOCK",
            "Tiles/Blobs/.TMP_1_2.TMP",
        ] {
            assert!(deny_member(path, true), "{path}");
        }
        assert!(!deny_member("Tiles/registry.json", true));
    }

    #[cfg(windows)]
    #[test]
    fn windows_mixed_case_mcp_endpoint_runtime_paths_are_denied() {
        for path in [
            "mcp-endpoint/LOCAL-DOOR-STATE.JSON",
            "MCP-Endpoint/BYO/INGRESS.SOCK",
            "MCP-Endpoint/Owner-State.json",
            "mcp-endpoint/OWNER-STATE.DISPLAY.JSON",
            "mcp-endpoint/SME-ACCOUNT-REPLACE.JSON",
            "mcp-endpoint/.CREATE.LOCK",
            "mcp-endpoint/OAUTH.JSON.TMP",
            "mcp-endpoint/TLS/.TMP_CANDIDATE",
        ] {
            assert!(deny_member(path, true), "{path}");
        }
        for path in [
            "MCP-Endpoint/Pop.Ed25519.PK8",
            "MCP-Endpoint/SME-ACCOUNT-REPLACED.JSON",
        ] {
            assert!(!deny_member(path, true), "{path}");
        }
    }
}
